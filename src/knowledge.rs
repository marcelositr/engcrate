use crate::{parse_frontmatter, slugify, validate_document, DOCUMENT_SCHEMA};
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
        return Err(format!("{label} must be a lowercase ASCII kebab-case identifier"));
    }
    Ok(())
}

fn validate_relative_input(value: &str) -> Result<PathBuf, String> {
    if value.is_empty()
        || value.len() > 1024
        || value.contains('\0')
        || value.contains('\\')
        || value.contains(':')
        || value.contains('%')
        || value.starts_with('/')
        || value.starts_with("//")
    {
        return Err("path must be a plain instance-relative Markdown path; absolute paths, traversal encodings, backslashes, drive prefixes and alternate data streams are rejected".to_string());
    }
    let path = Path::new(value);
    if path.components().any(|component| !matches!(component, Component::Normal(_))) {
        return Err("path must not contain root, current-directory, parent-directory or platform-prefix components".to_string());
    }
    if path.extension().and_then(|extension| extension.to_str()) != Some("md") {
        return Err("only managed Markdown .md files can be read".to_string());
    }
    Ok(path.to_path_buf())
}

fn is_managed_note_path(relative: &Path) -> bool {
    let parts: Vec<&str> = relative
        .components()
        .filter_map(|component| match component {
            Component::Normal(value) => value.to_str(),
            _ => None,
        })
        .collect();
    match parts.as_slice() {
        ["inbox", file] => file.ends_with(".md"),
        ["projects", project, "state.md"] => valid_slug(project, "project").is_ok(),
        ["projects", project, "decisions", file] => {
            valid_slug(project, "project").is_ok() && file.ends_with(".md")
        }
        ["projects", project, "notes", file] => {
            valid_slug(project, "project").is_ok() && file.ends_with(".md")
        }
        ["reference", "maps", file] => file.ends_with(".md"),
        ["archive", rest @ ..] => !rest.is_empty() && rest.last().is_some_and(|file| file.ends_with(".md")),
        _ => false,
    }
}

fn resolve_managed_note(root: &Path, input: &str) -> Result<(PathBuf, String), String> {
    let relative = validate_relative_input(input)?;
    if !is_managed_note_path(&relative) {
        return Err("path does not identify a note in an approved managed content directory".to_string());
    }
    let canonical_root = canonical_root(root)?;
    let candidate = canonical_root.join(&relative);
    let canonical = candidate.canonicalize().map_err(|error| {
        format!("{}: note does not exist or cannot be resolved: {error}", relative.display())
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
    let mut file = File::open(path).map_err(|error| format!("cannot open managed note: {error}"))?;
    let mut bytes = Vec::new();
    file.by_ref()
        .take(maximum + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("cannot read managed note: {error}"))?;
    if bytes.len() as u64 > maximum {
        return Err(format!("managed note exceeds the {maximum}-byte read limit"));
    }
    String::from_utf8(bytes).map_err(|_| "managed note is not valid UTF-8".to_string())
}

pub fn read_note(root: &Path, input: &str) -> Result<Value, String> {
    let (path, relative) = resolve_managed_note(root, input)?;
    let text = read_bounded(&path, MAX_NOTE_BYTES)?;
    let parsed = parse_frontmatter(&text, &path)?;
    let errors = validate_document(&parsed, &path);
    if !errors.is_empty() {
        return Err(format!("managed note frontmatter is invalid: {}", errors.join("; ")));
    }
    let relative_path = Path::new(&relative);
    let parts: Vec<&str> = relative_path.components().filter_map(|component| match component {
        Component::Normal(value) => value.to_str(),
        _ => None,
    }).collect();
    let expected = match parts.as_slice() {
        ["inbox", _] => Some("capture"),
        ["projects", _, "state.md"] => Some("project-state"),
        ["projects", _, "decisions", _] => Some("decision"),
        ["projects", _, "notes", _] => Some("project-note"),
        ["reference", "maps", _] => Some("map"),
        _ => None,
    };
    if let Some(expected_type) = expected {
        if parsed.metadata["type"].as_str() != Some(expected_type) {
            return Err(format!("note type does not match its managed location; expected {expected_type}"));
        }
    }
    if parts.first() == Some(&"projects") && parts.len() >= 2
        && parsed.metadata["project"].as_str() != Some(parts[1])
    {
        return Err("note frontmatter project does not match its managed project directory".to_string());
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

pub fn read_project_state(root: &Path, project: &str) -> Result<Value, String> {
    valid_slug(project, "project")?;
    let note = read_note(root, &format!("projects/{project}/state.md"))?;
    if note["type"] != "project-state" || note["project"].as_str() != Some(project) {
        return Err("project state frontmatter does not match the requested project".to_string());
    }
    Ok(json!({
        "project":project,
        "path":note["path"],
        "title":note["title"],
        "body":note["body"]
    }))
}

fn resolve_project_directory(root: &Path, project: &str) -> Result<PathBuf, String> {
    valid_slug(project, "project")?;
    let canonical_root = canonical_root(root)?;
    let candidate = canonical_root.join("projects").join(project);
    let metadata = fs::symlink_metadata(&candidate)
        .map_err(|error| format!("project '{project}' does not exist or cannot be inspected: {error}"))?;
    let canonical = candidate.canonicalize().map_err(|error| {
        format!("project '{project}' does not exist or cannot be resolved: {error}")
    })?;
    if !canonical.starts_with(&canonical_root) {
        return Err(format!("project '{project}' resolves outside the active instance"));
    }
    if metadata.file_type().is_symlink() {
        return Err(format!("project '{project}' must be a real directory, not a symlink"));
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
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(json!({"projects":[]})),
        Err(error) => return Err(format!("cannot inspect projects directory: {error}")),
    };
    let canonical_projects = projects.canonicalize().map_err(|error| format!("cannot resolve projects directory: {error}"))?;
    if !canonical_projects.starts_with(&canonical_root) {
        return Err("projects directory resolves outside the active instance".to_string());
    }
    if metadata.file_type().is_symlink() {
        return Err("projects directory must be a real directory, not a symlink".to_string());
    }
    if !canonical_projects.is_dir() {
        return Err("projects directory is outside the active instance or is not a directory".to_string());
    }
    let mut entries = Vec::new();
    for entry in fs::read_dir(&canonical_projects).map_err(|error| format!("cannot list projects: {error}"))? {
        let entry = entry.map_err(|error| format!("cannot read project entry: {error}"))?;
        let name = entry.file_name().to_string_lossy().to_string();
        if valid_slug(&name, "project").is_err() {
            continue;
        }
        let path = entry.path();
        let entry_metadata = fs::symlink_metadata(&path).map_err(|error| format!("cannot inspect project '{name}': {error}"))?;
        if entry_metadata.file_type().is_symlink() {
            let resolved = path.canonicalize().map_err(|error| format!("cannot resolve project '{name}': {error}"))?;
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
        if entries.len() > MAX_SCAN_FILES {
            return Err("projects directory exceeds the 500-entry scan limit".to_string());
        }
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
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(json!({"project":project,"decisions":[]})),
        Err(error) => return Err(format!("cannot inspect decisions directory: {error}")),
    };
    let canonical_decisions = decisions.canonicalize().map_err(|error| format!("cannot resolve decisions directory: {error}"))?;
    if !canonical_decisions.starts_with(&canonical_root) {
        return Err("decisions directory resolves outside the active instance".to_string());
    }
    if metadata.file_type().is_symlink() {
        return Err("decisions directory must be a real directory, not a symlink".to_string());
    }
    if !canonical_decisions.is_dir() {
        return Err("decisions directory is outside the active instance or is not a directory".to_string());
    }
    let mut entries = Vec::new();
    for entry in fs::read_dir(&canonical_decisions).map_err(|error| format!("cannot list decisions: {error}"))? {
        let entry = entry.map_err(|error| format!("cannot read decision entry: {error}"))?;
        let path = entry.path();
        if path.extension().and_then(|extension| extension.to_str()) != Some("md") {
            continue;
        }
        let resolved = match path.canonicalize() {
            Ok(path) if path.starts_with(&canonical_root) && path.is_file() => path,
            Ok(_) => continue,
            Err(_) => continue,
        };
        let slug = resolved.file_stem().and_then(|value| value.to_str()).unwrap_or("");
        if valid_slug(slug, "decision").is_err() {
            continue;
        }
        entries.push(json!({"decision":slug,"path":format!("projects/{project}/decisions/{slug}.md")}));
        if entries.len() > MAX_SCAN_FILES {
            return Err("decisions directory exceeds the 500-entry scan limit".to_string());
        }
    }
    entries.sort_by(|left, right| left["decision"].as_str().cmp(&right["decision"].as_str()));
    entries.truncate(limit);
    Ok(json!({"project":project,"decisions":entries}))
}

pub fn read_decision(root: &Path, project: &str, decision: &str) -> Result<Value, String> {
    valid_slug(project, "project")?;
    valid_slug(decision, "decision")?;
    let note = read_note(root, &format!("projects/{project}/decisions/{decision}.md"))?;
    if note["type"] != "decision" || note["project"].as_str() != Some(project) {
        return Err("decision frontmatter does not match the requested project and decision location".to_string());
    }
    Ok(note)
}

fn collect_managed_markdown(root: &Path, directory: &Path, files: &mut Vec<PathBuf>) -> Result<(), String> {
    for entry in fs::read_dir(directory).map_err(|error| format!("cannot scan managed directory: {error}"))? {
        let entry = entry.map_err(|error| format!("cannot read managed directory entry: {error}"))?;
        let path = entry.path();
        let kind = entry.file_type().map_err(|error| format!("cannot inspect managed entry: {error}"))?;
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            collect_managed_markdown(root, &path, files)?;
        } else if kind.is_file() && path.extension().and_then(|extension| extension.to_str()) == Some("md") {
            let canonical = path.canonicalize().map_err(|error| format!("cannot resolve managed Markdown path: {error}"))?;
            if canonical.starts_with(root) {
                files.push(canonical);
                if files.len() > MAX_SCAN_FILES {
                    return Err("managed Markdown exceeds the 500-file MCP scan limit".to_string());
                }
            }
        }
    }
    Ok(())
}

pub fn ensure_validation_budget(root: &Path) -> Result<(), String> {
    let canonical_root = canonical_root(root)?;
    let mut files = Vec::new();
    for directory in ["inbox", "projects", "reference", "archive"] {
        let path = canonical_root.join(directory);
        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => {
                let canonical = path.canonicalize().map_err(|error| format!("cannot resolve managed directory: {error}"))?;
                if !canonical.starts_with(&canonical_root) {
                    return Err(format!("managed directory '{directory}' resolves outside the active instance"));
                }
                collect_managed_markdown(&canonical_root, &canonical, &mut files)?;
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("cannot inspect managed directory '{directory}': {error}")),
        }
    }
    let mut total = 0u64;
    for path in files {
        let length = fs::metadata(&path).map_err(|error| format!("cannot inspect managed Markdown size: {error}"))?.len();
        if length > MAX_NOTE_BYTES {
            return Err(format!("{} exceeds the per-note MCP read limit of {} bytes", path.strip_prefix(&canonical_root).unwrap_or(&path).display(), MAX_NOTE_BYTES));
        }
        total = total.saturating_add(length);
        if total > MAX_SCAN_BYTES {
            return Err(format!("instance exceeds the MCP validation read budget of {} bytes", MAX_SCAN_BYTES));
        }
    }
    Ok(())
}

pub fn recent_captures(root: &Path, limit: usize) -> Result<Value, String> {
    if !(1..=MAX_LIST_RESULTS).contains(&limit) {
        return Err(format!("limit must be between 1 and {MAX_LIST_RESULTS}"));
    }
    let canonical_root = canonical_root(root)?;
    let inbox = canonical_root.join("inbox");
    let metadata = match fs::symlink_metadata(&inbox) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(json!({"captures":[]})),
        Err(error) => return Err(format!("cannot inspect inbox: {error}")),
    };
    let canonical_inbox = inbox.canonicalize().map_err(|error| format!("cannot resolve inbox: {error}"))?;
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
    let mut scanned = 0usize;
    for entry in fs::read_dir(&canonical_inbox).map_err(|error| format!("cannot list inbox: {error}"))? {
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
        candidates.push(canonical);
    }
    let mut captures = Vec::new();
    let mut total = 0u64;
    for path in candidates {
        let length = fs::metadata(&path).map_err(|error| format!("cannot inspect capture size: {error}"))?.len();
        if length > MAX_NOTE_BYTES {
            return Err("a capture exceeds the 64 KiB per-note MCP read limit".to_string());
        }
        total = total.saturating_add(length);
        if total > MAX_RECENT_CAPTURE_BYTES {
            return Err("recent captures exceed the 2 MiB MCP read budget".to_string());
        }
        let text = read_bounded(&path, MAX_NOTE_BYTES)?;
        let parsed = match parse_frontmatter(&text, &path) {
            Ok(parsed) => parsed,
            Err(_) => continue,
        };
        if !validate_document(&parsed, &path).is_empty() || parsed.metadata["type"] != "capture" {
            continue;
        }
        let relative = path.strip_prefix(&canonical_root).map_err(|_| "capture escaped active instance".to_string())?.to_string_lossy().replace('\\', "/");
        let snippet: String = parsed.body.chars().take(500).collect();
        captures.push(json!({
            "path":relative,
            "title":parsed.metadata["title"],
            "created_at":parsed.metadata["created_at"],
            "snippet":snippet
        }));
    }
    captures.sort_by(|left, right| right["created_at"].as_str().cmp(&left["created_at"].as_str()));
    captures.truncate(limit);
    Ok(json!({"captures":captures}))
}
