use crate::{document_type_matches_location, parse_frontmatter, slugify, validate_document};
use serde_json::{json, Value};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Component, Path, PathBuf};

pub const MAX_NOTE_BYTES: u64 = 64 * 1024;
pub const MAX_SCAN_FILES: usize = 500;
pub const MAX_SCAN_BYTES: u64 = 8 * 1024 * 1024;
pub const MAX_RECENT_CAPTURE_BYTES: u64 = 2 * 1024 * 1024;
pub const MAX_LIST_RESULTS: usize = 50;

fn canonical_root(root: &Path) -> Result<PathBuf, String> {
    root.canonicalize()
        .map_err(|error| format!("cannot resolve active instance root: {error}"))
}

fn valid_slug(value: &str, label: &str) -> Result<(), String> {
    if value.is_empty() || value.len() > 128 || slugify(value) != value {
        return Err(format!(
            "{label} must be a lowercase ASCII kebab-case identifier"
        ));
    }
    Ok(())
}

fn validate_relative_input(value: &str) -> Result<PathBuf, String> {
    if value.is_empty()
        || value.chars().count() > 1024
        || value.contains('\0')
        || value.contains('\\')
        || value.contains(':')
        || value.contains('%')
        || value.starts_with('/')
        || value.starts_with("//")
    {
        return Err("path must be a plain instance-relative Markdown path; absolute paths, traversal encodings, backslashes, drive prefixes and alternate data streams are rejected".to_string());
    }
    if value
        .split('/')
        .any(|component| component.is_empty() || component == "." || component == "..")
    {
        return Err(
            "path must not contain empty, current-directory or parent-directory segments"
                .to_string(),
        );
    }
    let path = Path::new(value);
    if path
        .components()
        .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err("path must not contain root, current-directory, parent-directory or platform-prefix components".to_string());
    }
    if path.extension().and_then(|extension| extension.to_str()) != Some("md") {
        return Err("only managed Markdown .md files can be read".to_string());
    }
    Ok(path.to_path_buf())
}

fn valid_note_filename(file: &str) -> bool {
    file.strip_suffix(".md")
        .is_some_and(|stem| !stem.is_empty() && slugify(stem) == stem)
}

fn is_managed_note_path(relative: &Path) -> bool {
    let parts: Vec<&str> = relative
        .components()
        .filter_map(|component| match component {
            Component::Normal(value) => value.to_str(),
            _ => None,
        })
        .collect();
    if parts
        .iter()
        .any(|part| matches!(*part, ".engcrate" | ".git" | ".obsidian"))
    {
        return false;
    }
    match parts.as_slice() {
        ["inbox", file] => valid_note_filename(file),
        ["projects", project, "state.md"] => valid_slug(project, "project").is_ok(),
        ["projects", project, "decisions", file] => {
            valid_slug(project, "project").is_ok() && valid_note_filename(file)
        }
        ["projects", project, "notes", file] => {
            valid_slug(project, "project").is_ok() && valid_note_filename(file)
        }
        ["reference", file] => valid_note_filename(file),
        ["reference", "maps", file] => valid_note_filename(file),
        ["archive", rest @ ..] => {
            !rest.is_empty() && rest.last().is_some_and(|file| valid_note_filename(file))
        }
        _ => false,
    }
}

fn reject_symlinked_parent_directories(root: &Path, relative: &Path) -> Result<(), String> {
    let canonical_root = canonical_root(root)?;
    let components: Vec<_> = relative.components().collect();
    let mut current = canonical_root;

    for component in components.iter().take(components.len().saturating_sub(1)) {
        let name = match component {
            Component::Normal(name) => name,
            _ => {
                return Err(
                    "managed note path contains a non-normal directory component".to_string(),
                )
            }
        };
        current.push(name);
        let metadata = fs::symlink_metadata(&current).map_err(|error| {
            format!(
                "{}: cannot inspect managed directory: {error}",
                current.display()
            )
        })?;
        if metadata.file_type().is_symlink() {
            return Err(format!(
                "{}: managed structural directories must be real directories, not symlinks",
                current.display()
            ));
        }
        if !metadata.is_dir() {
            return Err(format!(
                "{}: managed path component is not a directory",
                current.display()
            ));
        }
    }
    Ok(())
}

fn resolve_managed_note(root: &Path, input: &str) -> Result<(PathBuf, String), String> {
    let relative = validate_relative_input(input)?;
    reject_symlinked_parent_directories(root, &relative)?;
    if !is_managed_note_path(&relative) {
        return Err(
            "path does not identify a note in an approved managed content directory".to_string(),
        );
    }
    let canonical_root = canonical_root(root)?;
    let candidate = canonical_root.join(&relative);
    let canonical = candidate.canonicalize().map_err(|error| {
        format!(
            "{}: note does not exist or cannot be resolved: {error}",
            relative.display()
        )
    })?;
    if !canonical.starts_with(&canonical_root) {
        return Err("note path resolves outside the active instance through a symlink".to_string());
    }
    let canonical_relative = canonical
        .strip_prefix(&canonical_root)
        .map_err(|_| "resolved note is outside the active instance".to_string())?;
    if !is_managed_note_path(canonical_relative) {
        return Err("resolved symlink target is not a managed Markdown note".to_string());
    }
    let metadata = fs::metadata(&canonical)
        .map_err(|error| format!("cannot inspect resolved note: {error}"))?;
    if !metadata.is_file() {
        return Err("resolved note is not a regular file".to_string());
    }
    let display = canonical_relative.to_string_lossy().replace('\\', "/");
    Ok((canonical, display))
}

fn read_bounded(path: &Path, maximum: u64) -> Result<String, String> {
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC | libc::O_NONBLOCK);
    }
    let mut file = options
        .open(path)
        .map_err(|error| format!("cannot open managed note: {error}"))?;
    let before = file
        .metadata()
        .map_err(|error| format!("cannot inspect managed note: {error}"))?;
    if before.len() > maximum {
        return Err(format!(
            "managed note exceeds the {maximum}-byte read limit"
        ));
    }
    let mut bytes = Vec::new();
    file.by_ref()
        .take(maximum.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|error| format!("cannot read managed note: {error}"))?;
    let after = file
        .metadata()
        .map_err(|error| format!("cannot recheck managed note: {error}"))?;
    if bytes.len() as u64 > maximum || after.len() > maximum {
        return Err(format!(
            "managed note changed beyond the {maximum}-byte read limit"
        ));
    }
    String::from_utf8(bytes).map_err(|_| "managed note is not valid UTF-8".to_string())
}

fn read_note_with_limit(root: &Path, input: &str, maximum: u64) -> Result<Value, String> {
    let (path, relative) = resolve_managed_note(root, input)?;
    let text = read_bounded(&path, maximum)?;
    let parsed = parse_frontmatter(&text, &path)?;
    let errors = validate_document(&parsed, &path);
    if !errors.is_empty() {
        return Err(format!(
            "managed note frontmatter is invalid: {}",
            errors.join("; ")
        ));
    }
    let relative_path = Path::new(&relative);
    let parts: Vec<&str> = relative_path
        .components()
        .filter_map(|component| match component {
            Component::Normal(value) => value.to_str(),
            _ => None,
        })
        .collect();
    let expected = match parts.as_slice() {
        ["inbox", _] => Some("capture"),
        ["projects", _, "state.md"] => Some("project-state"),
        ["projects", _, "decisions", _] => Some("decision"),
        ["projects", _, "notes", _] => Some("project-note"),
        ["reference", _] => Some("reference"),
        ["reference", "maps", _] => Some("map"),
        _ => None,
    };
    if let Some(expected_type) = expected {
        if !document_type_matches_location(parsed.metadata["type"].as_str(), expected_type) {
            return Err(format!(
                "note type does not match its managed location; expected {expected_type}"
            ));
        }
    }
    if parts.first() == Some(&"projects")
        && parts.len() >= 2
        && parsed.metadata["project"].as_str() != Some(parts[1])
    {
        return Err(
            "note frontmatter project does not match its managed project directory".to_string(),
        );
    }
    Ok(json!({
        "path": relative,
        "title": parsed.metadata["title"],
        "type": parsed.metadata["type"],
        "project": parsed.metadata.get("project").cloned().unwrap_or(Value::Null),
        "created_at": parsed.metadata["created_at"],
        "updated_at": parsed.metadata["updated_at"],
        "tags": parsed.metadata.get("tags").cloned().unwrap_or_else(|| json!([])),
        "body": parsed.body
    }))
}

pub fn read_note(root: &Path, input: &str) -> Result<Value, String> {
    read_note_with_limit(root, input, MAX_NOTE_BYTES)
}

fn read_project_state_with_limit(
    root: &Path,
    project: &str,
    maximum: u64,
) -> Result<Value, String> {
    valid_slug(project, "project")?;
    let project_dir = resolve_project_directory(root, project)?;
    let state_path = project_dir.join("state.md");
    let canonical_root = canonical_root(root)?;
    let canonical_state = state_path
        .canonicalize()
        .map_err(|error| format!("project state is unavailable: {error}"))?;
    if !canonical_state.starts_with(&canonical_root) {
        return Err("project state resolves outside the active instance".to_string());
    }
    let state_metadata = fs::symlink_metadata(&state_path)
        .map_err(|error| format!("project state is unavailable: {error}"))?;
    if state_metadata.file_type().is_symlink() || !state_metadata.is_file() {
        return Err("project state must be a regular file, not a symlink".to_string());
    }
    let note = read_note_with_limit(root, &format!("projects/{project}/state.md"), maximum)?;
    if note["type"] != "project-state"
        || note["project"].as_str() != Some(project)
        || note["path"].as_str() != Some(format!("projects/{project}/state.md").as_str())
    {
        return Err(
            "project state frontmatter or canonical path does not match the requested project"
                .to_string(),
        );
    }
    Ok(json!({
        "project":project,
        "path":note["path"],
        "title":note["title"],
        "body":note["body"]
    }))
}

pub fn read_project_state(root: &Path, project: &str) -> Result<Value, String> {
    read_project_state_with_limit(root, project, u64::MAX)
}

pub fn read_project_state_bounded(root: &Path, project: &str) -> Result<Value, String> {
    read_project_state_with_limit(root, project, MAX_NOTE_BYTES)
}

fn resolve_project_directory(root: &Path, project: &str) -> Result<PathBuf, String> {
    valid_slug(project, "project")?;
    let canonical_root = canonical_root(root)?;
    let projects = canonical_root.join("projects");
    let projects_metadata = fs::symlink_metadata(&projects)
        .map_err(|error| format!("projects directory is unavailable: {error}"))?;

    let canonical_projects = projects
        .canonicalize()
        .map_err(|error| format!("cannot resolve projects directory: {error}"))?;

    if !canonical_projects.starts_with(&canonical_root) {
        return Err("projects directory resolves outside the active instance".to_string());
    }
    if projects_metadata.file_type().is_symlink() {
        return Err("projects directory must be a real directory, not a symlink".to_string());
    }
    if !projects_metadata.is_dir() {
        return Err("projects path is not a real directory".to_string());
    }

    let candidate = canonical_projects.join(project);
    let metadata = fs::symlink_metadata(&candidate).map_err(|error| {
        format!("project '{project}' does not exist or cannot be inspected: {error}")
    })?;
    let canonical = candidate.canonicalize().map_err(|error| {
        format!("project '{project}' does not exist or cannot be resolved: {error}")
    })?;

    if !canonical.starts_with(&canonical_root) {
        return Err(format!(
            "project '{project}' resolves outside the active instance"
        ));
    }
    if metadata.file_type().is_symlink() {
        return Err(format!(
            "project '{project}' must be a real directory, not a symlink"
        ));
    }
    if !canonical.is_dir() {
        return Err(format!("project '{project}' is not a directory"));
    }

    Ok(canonical)
}

pub fn list_projects(root: &Path, limit: usize) -> Result<Value, String> {
    if !(1..=MAX_LIST_RESULTS).contains(&limit) {
        return Err(format!("limit must be between 1 and {MAX_LIST_RESULTS}"));
    }
    let canonical_root = canonical_root(root)?;
    let projects = canonical_root.join("projects");
    let metadata = match fs::symlink_metadata(&projects) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(json!({"projects":[]}))
        }
        Err(error) => return Err(format!("cannot inspect projects directory: {error}")),
    };
    let canonical_projects = projects
        .canonicalize()
        .map_err(|error| format!("cannot resolve projects directory: {error}"))?;
    if !canonical_projects.starts_with(&canonical_root) {
        return Err("projects directory resolves outside the active instance".to_string());
    }
    if metadata.file_type().is_symlink() {
        return Err("projects directory must be a real directory, not a symlink".to_string());
    }
    if !canonical_projects.is_dir() {
        return Err(
            "projects directory is outside the active instance or is not a directory".to_string(),
        );
    }
    let mut entries = Vec::new();
    let mut scanned = 0usize;
    for entry in fs::read_dir(&canonical_projects)
        .map_err(|error| format!("cannot list projects: {error}"))?
    {
        let entry = entry.map_err(|error| format!("cannot read project entry: {error}"))?;
        scanned += 1;
        if scanned > MAX_SCAN_FILES {
            return Err("projects directory exceeds the 500-entry scan limit".to_string());
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if valid_slug(&name, "project").is_err() {
            continue;
        }
        let path = entry.path();
        let entry_metadata = fs::symlink_metadata(&path)
            .map_err(|error| format!("cannot inspect project '{name}': {error}"))?;
        if entry_metadata.file_type().is_symlink() {
            let resolved = path
                .canonicalize()
                .map_err(|error| format!("cannot resolve project '{name}': {error}"))?;
            if !resolved.starts_with(&canonical_root) {
                continue;
            }
            continue;
        }
        let resolved = match path.canonicalize() {
            Ok(path) if path.starts_with(&canonical_root) && path.is_dir() => path,
            Ok(_) => continue,
            Err(_) => continue,
        };
        let _ = resolved;
        entries.push(json!({"project":name}));
    }
    entries.sort_by(|left, right| left["project"].as_str().cmp(&right["project"].as_str()));
    entries.truncate(limit);
    Ok(json!({"projects":entries}))
}

pub fn list_decisions(root: &Path, project: &str, limit: usize) -> Result<Value, String> {
    if !(1..=MAX_LIST_RESULTS).contains(&limit) {
        return Err(format!("limit must be between 1 and {MAX_LIST_RESULTS}"));
    }
    let canonical_root = canonical_root(root)?;
    let project_dir = resolve_project_directory(root, project)?;
    let decisions = project_dir.join("decisions");
    let metadata = match fs::symlink_metadata(&decisions) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(json!({"project":project,"decisions":[]}))
        }
        Err(error) => return Err(format!("cannot inspect decisions directory: {error}")),
    };
    let canonical_decisions = decisions
        .canonicalize()
        .map_err(|error| format!("cannot resolve decisions directory: {error}"))?;
    if !canonical_decisions.starts_with(&canonical_root) {
        return Err("decisions directory resolves outside the active instance".to_string());
    }
    if metadata.file_type().is_symlink() {
        return Err("decisions directory must be a real directory, not a symlink".to_string());
    }
    if !canonical_decisions.is_dir() {
        return Err(
            "decisions directory is outside the active instance or is not a directory".to_string(),
        );
    }
    let mut entries = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut scanned = 0usize;
    for entry in fs::read_dir(&canonical_decisions)
        .map_err(|error| format!("cannot list decisions: {error}"))?
    {
        let entry = entry.map_err(|error| format!("cannot read decision entry: {error}"))?;
        scanned += 1;
        if scanned > MAX_SCAN_FILES {
            return Err("decisions directory exceeds the 500-entry scan limit".to_string());
        }
        let path = entry.path();
        if path.extension().and_then(|extension| extension.to_str()) != Some("md") {
            continue;
        }
        let resolved = match path.canonicalize() {
            Ok(path)
                if path.starts_with(&canonical_decisions)
                    && path.starts_with(&canonical_root)
                    && path.is_file()
                    && path.extension().and_then(|extension| extension.to_str()) == Some("md") =>
            {
                path
            }
            Ok(_) => continue,
            Err(_) => continue,
        };
        if !seen.insert(resolved.clone()) {
            continue;
        }
        let slug = resolved
            .file_stem()
            .and_then(|value| value.to_str())
            .unwrap_or("");
        if valid_slug(slug, "decision").is_err() {
            continue;
        }
        entries.push(
            json!({"decision":slug,"path":format!("projects/{project}/decisions/{slug}.md")}),
        );
    }
    entries.sort_by(|left, right| left["decision"].as_str().cmp(&right["decision"].as_str()));
    entries.truncate(limit);
    Ok(json!({"project":project,"decisions":entries}))
}

pub fn read_decision(root: &Path, project: &str, decision: &str) -> Result<Value, String> {
    valid_slug(project, "project")?;
    valid_slug(decision, "decision")?;
    let note = read_note(root, &format!("projects/{project}/decisions/{decision}.md"))?;
    if note["type"] != "decision"
        || note["project"].as_str() != Some(project)
        || note["path"].as_str()
            != Some(format!("projects/{project}/decisions/{decision}.md").as_str())
    {
        return Err("decision frontmatter or canonical path does not match the requested project and decision".to_string());
    }
    Ok(note)
}

pub fn recent_captures(root: &Path, limit: usize) -> Result<Value, String> {
    if !(1..=MAX_LIST_RESULTS).contains(&limit) {
        return Err(format!("limit must be between 1 and {MAX_LIST_RESULTS}"));
    }
    let canonical_root = canonical_root(root)?;
    let inbox = canonical_root.join("inbox");
    let metadata = match fs::symlink_metadata(&inbox) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(json!({"captures":[]}))
        }
        Err(error) => return Err(format!("cannot inspect inbox: {error}")),
    };
    let canonical_inbox = inbox
        .canonicalize()
        .map_err(|error| format!("cannot resolve inbox: {error}"))?;
    if !canonical_inbox.starts_with(&canonical_root) {
        return Err("inbox resolves outside the active instance".to_string());
    }
    if metadata.file_type().is_symlink() {
        return Err("inbox must be a real directory, not a symlink".to_string());
    }
    if !canonical_inbox.is_dir() {
        return Err("inbox is outside the active instance or is not a directory".to_string());
    }
    let mut candidates = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut scanned = 0usize;
    for entry in
        fs::read_dir(&canonical_inbox).map_err(|error| format!("cannot list inbox: {error}"))?
    {
        let entry = entry.map_err(|error| format!("cannot read inbox entry: {error}"))?;
        scanned += 1;
        if scanned > 1000 {
            return Err("inbox exceeds the 1000-entry MCP scan limit".to_string());
        }
        let path = entry.path();
        if path.extension().and_then(|extension| extension.to_str()) != Some("md") {
            continue;
        }
        let canonical = match path.canonicalize() {
            Ok(path) if path.starts_with(&canonical_root) && path.is_file() => path,
            Ok(_) => continue,
            Err(_) => continue,
        };
        let relative = match canonical.strip_prefix(&canonical_root) {
            Ok(relative) if is_managed_note_path(relative) => relative,
            _ => continue,
        };
        let parts: Vec<&str> = relative
            .components()
            .filter_map(|component| match component {
                Component::Normal(value) => value.to_str(),
                _ => None,
            })
            .collect();
        if parts.len() != 2 || parts.first() != Some(&"inbox") {
            continue;
        }
        if seen.insert(canonical.clone()) {
            candidates.push(canonical);
        }
    }
    let mut captures = Vec::new();
    let mut total = 0u64;
    for path in candidates {
        let length = fs::metadata(&path)
            .map_err(|error| format!("cannot inspect capture size: {error}"))?
            .len();
        let remaining = MAX_RECENT_CAPTURE_BYTES.saturating_sub(total);
        let read_limit = MAX_NOTE_BYTES.min(remaining);
        if length > read_limit {
            return Err(
                "recent captures exceed the 2 MiB total or 64 KiB per-note MCP read budget"
                    .to_string(),
            );
        }
        let text = read_bounded(&path, read_limit)?;
        total = total.saturating_add(text.len() as u64);
        let parsed = match parse_frontmatter(&text, &path) {
            Ok(parsed) => parsed,
            Err(_) => continue,
        };
        if !validate_document(&parsed, &path).is_empty() || parsed.metadata["type"] != "capture" {
            continue;
        }
        let relative_path = path
            .strip_prefix(&canonical_root)
            .map_err(|_| "capture escaped active instance".to_string())?;
        let relative = relative_path.to_string_lossy().replace('\\', "/");
        let snippet: String = parsed.body.chars().take(500).collect();
        captures.push(json!({
            "path":relative,
            "title":parsed.metadata["title"],
            "created_at":parsed.metadata["created_at"],
            "snippet":snippet
        }));
    }
    captures.sort_by(|left, right| {
        let left_timestamp = left["created_at"]
            .as_str()
            .and_then(crate::rfc3339_timestamp_nanos);
        let right_timestamp = right["created_at"]
            .as_str()
            .and_then(crate::rfc3339_timestamp_nanos);
        right_timestamp
            .cmp(&left_timestamp)
            .then_with(|| left["path"].as_str().cmp(&right["path"].as_str()))
    });
    captures.truncate(limit);
    Ok(json!({"captures":captures}))
}
