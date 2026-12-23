use engcrate::*;
use serde_json::json;
use std::env;
use std::fs;
use std::io::{self, IsTerminal, Read};
use std::path::{Path, PathBuf};
use std::process::Command;
use tempfile::Builder;

fn fail(message: impl AsRef<str>) -> ! {
    eprintln!("error: {}", message.as_ref());
    std::process::exit(2);
}

fn usage() {
    println!(
        "Engcrate {}\n\nCommands:\n  init [PATH]\n  capture [TEXT]\n  today [--json]\n  project new <slug>\n  project status <slug> [--json]\n  decision new <project> <slug>\n  note new <project> <slug>\n  validate [--strict] [--json]\n  doctor [--json]\n  version [--json]\n  instance register <PATH> [--label LABEL]\n  instance list [--json]\n  instance use <UUID>\n  instance current [--json]\n\nGlobal option: --instance <PATH|UUID>",
        env!("CARGO_PKG_VERSION")
    );
}

fn init_instance(path: &Path) -> Result<InstanceMarker, String> {
    if path.exists() && !path.is_dir() {
        return Err(format!(
            "{}: destination is not a directory; choose a directory path",
            path.display()
        ));
    }
    if path.exists()
        && fs::read_dir(path)
            .map_err(|e| format!("{}: cannot inspect destination: {e}", path.display()))?
            .next()
            .is_some()
    {
        return Err(format!("{}: destination is not empty; choose an empty directory to avoid overwriting user files", path.display()));
    }
    fs::create_dir_all(path)
        .map_err(|e| format!("{}: cannot create instance directory: {e}", path.display()))?;
    let root = path
        .canonicalize()
        .map_err(|e| format!("{}: cannot resolve instance directory: {e}", path.display()))?;
    for dir in [
        "inbox",
        "projects",
        "reference/maps",
        "archive",
        "attachments",
        "templates",
        ".engcrate",
    ] {
        fs::create_dir_all(root.join(dir))
            .map_err(|e| format!("{}: cannot create directory: {e}", root.join(dir).display()))?;
    }
    let marker = InstanceMarker {
        format_version: 1,
        instance_id: uuid::Uuid::new_v4().to_string(),
        created_at: now_rfc3339()?,
        preferred_language: None,
    };
    let marker_value = serde_json::to_value(&marker)
        .map_err(|e| format!("cannot serialize instance marker: {e}"))?;
    validate_json_schema(&marker_value, INSTANCE_SCHEMA, "new instance marker")
        .map_err(|e| e.join("\n"))?;
    let marker_bytes = serde_json::to_vec_pretty(&marker_value)
        .map_err(|e| format!("cannot serialize marker: {e}"))?;
    atomic_write(&marker_path(&root), &marker_bytes, false)?;
    atomic_write(
        &root.join("README.md"),
        include_bytes!("../instance-template/README.md"),
        false,
    )?;
    atomic_write(
        &root.join("AGENTS.md"),
        include_bytes!("../instance-template/AGENTS.md"),
        false,
    )?;
    atomic_write(
        &root.join(".gitignore"),
        include_bytes!("../instance-template/.gitignore"),
        false,
    )?;
    atomic_write(
        &root.join("inbox/.gitkeep"),
        include_bytes!("../instance-template/inbox/.gitkeep"),
        false,
    )?;
    atomic_write(
        &root.join("projects/.gitkeep"),
        include_bytes!("../instance-template/projects/.gitkeep"),
        false,
    )?;
    atomic_write(
        &root.join("reference/maps/.gitkeep"),
        include_bytes!("../instance-template/reference/maps/.gitkeep"),
        false,
    )?;
    atomic_write(
        &root.join("archive/.gitkeep"),
        include_bytes!("../instance-template/archive/.gitkeep"),
        false,
    )?;
    atomic_write(
        &root.join("attachments/.gitkeep"),
        include_bytes!("../instance-template/attachments/.gitkeep"),
        false,
    )?;
    for (name, body) in template_files() {
        atomic_write(&root.join("templates").join(name), body.as_bytes(), false)?;
    }
    register_instance(&root, None)?;
    Ok(marker)
}

fn template_files() -> Vec<(&'static str, &'static str)> {
    vec![
        (
            "capture.md",
            include_str!("../instance-template/templates/capture.md"),
        ),
        (
            "project-state.md",
            include_str!("../instance-template/templates/project-state.md"),
        ),
        (
            "decision.md",
            include_str!("../instance-template/templates/decision.md"),
        ),
        (
            "project-note.md",
            include_str!("../instance-template/templates/project-note.md"),
        ),
        (
            "reference.md",
            include_str!("../instance-template/templates/reference.md"),
        ),
        (
            "map.md",
            include_str!("../instance-template/templates/map.md"),
        ),
        (
            "runbook.md",
            include_str!("../instance-template/templates/runbook.md"),
        ),
        (
            "postmortem.md",
            include_str!("../instance-template/templates/postmortem.md"),
        ),
    ]
}

fn read_capture_body() -> Result<String, String> {
    if !io::stdin().is_terminal() {
        let mut body = String::new();
        io::stdin()
            .read_to_string(&mut body)
            .map_err(|e| format!("cannot read note from stdin: {e}"))?;
        return Ok(body);
    }

    let editor = env::var("VISUAL")
        .or_else(|_| env::var("EDITOR"))
        .map_err(|_| {
            "no note text supplied; pipe Markdown on stdin or configure VISUAL/EDITOR. Capture never asks for classification".to_string()
        })?;
    let arguments = split_editor_command(&editor)?;
    let temporary_file = Builder::new()
        .prefix("engcrate-capture-")
        .suffix(".md")
        .tempfile()
        .map_err(|e| format!("cannot create temporary Markdown file for editor: {e}"))?;
    let temporary_path = temporary_file.into_temp_path();
    let temporary_path_ref: &Path = temporary_path.as_ref();
    let status = Command::new(&arguments[0])
        .args(&arguments[1..])
        .arg(temporary_path_ref)
        .status()
        .map_err(|e| {
            format!(
                "cannot start configured editor '{}': {e}; check VISUAL/EDITOR",
                arguments[0]
            )
        })?;
    if !status.success() {
        return Err(format!(
            "configured editor '{}' exited with {status}; capture was not saved",
            arguments[0]
        ));
    }
    fs::read_to_string(temporary_path_ref)
        .map_err(|e| format!("cannot read edited capture body: {e}"))
}

fn command_capture(root: &Path, args: &[String]) -> Result<PathBuf, String> {
    let body = if !args.is_empty() {
        args.join(" ")
    } else {
        read_capture_body()?
    };
    let title = first_nonempty_line(&body)
        .ok_or_else(|| "capture body is empty; provide at least one non-empty line".to_string())?;
    let timestamp = now_rfc3339()?;
    let id = uuid::Uuid::new_v4().to_string();
    let metadata = make_metadata("capture", &title, None, None, Some(&id), &timestamp);
    let content = render_document(&metadata, &body)?;
    validate_json_schema(&metadata, DOCUMENT_SCHEMA, "generated capture")
        .map_err(|e| e.join("\n"))?;
    let date = timestamp.get(0..10).unwrap_or("capture");
    let slug = slugify(&title);
    let base = if slug.is_empty() {
        "capture".to_string()
    } else {
        slug
    };
    let inbox = root.join("inbox");
    fs::create_dir_all(&inbox)
        .map_err(|e| format!("{}: cannot create inbox: {e}", inbox.display()))?;
    let mut suffix = 1;
    loop {
        let filename = if suffix == 1 {
            format!("{date}-{base}.md")
        } else {
            format!("{date}-{base}-{suffix}.md")
        };
        let candidate = inbox.join(filename);
        match atomic_write(&candidate, content.as_bytes(), false) {
            Ok(()) => return Ok(candidate),
            Err(_) if candidate.exists() => suffix += 1,
            Err(error) => return Err(error),
        }
    }
}

fn resolve_projects_root(root: &Path) -> Result<PathBuf, String> {
    let canonical_root = root
        .canonicalize()
        .map_err(|e| format!("{}: cannot resolve instance root: {e}", root.display()))?;
    let projects = root.join("projects");
    let metadata = fs::symlink_metadata(&projects).map_err(|e| {
        format!(
            "{}: projects directory is unavailable: {e}; restore it with engcrate init or repair the instance layout",
            projects.display()
        )
    })?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err(format!(
            "{}: projects path must be a real directory inside the instance, not a symlink or file; restore the directory",
            projects.display()
        ));
    }
    let canonical_projects = projects
        .canonicalize()
        .map_err(|e| format!("{}: cannot resolve projects directory: {e}", projects.display()))?;
    if !canonical_projects.starts_with(&canonical_root)
        || canonical_projects.parent() != Some(canonical_root.as_path())
    {
        return Err(format!(
            "{}: projects directory is not the direct projects/ child of this instance; restore the instance layout",
            projects.display()
        ));
    }
    Ok(projects)
}

fn resolve_existing_project_dir(root: &Path, slug: &str) -> Result<PathBuf, String> {
    let projects = resolve_projects_root(root)?;
    let project_dir = projects.join(slug);
    let metadata = fs::symlink_metadata(&project_dir).map_err(|e| {
        format!(
            "{}: project does not exist or cannot be inspected: {e}; create it with engcrate project new {}",
            project_dir.display(),
            slug
        )
    })?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err(format!(
            "{}: project path must be a real directory, not a symlink or file; restore the project directory inside projects/",
            project_dir.display()
        ));
    }
    let canonical_projects = projects
        .canonicalize()
        .map_err(|e| format!("{}: cannot resolve projects directory: {e}", projects.display()))?;
    let canonical_project = project_dir
        .canonicalize()
        .map_err(|e| format!("{}: cannot resolve project directory: {e}", project_dir.display()))?;
    if canonical_project.parent() != Some(canonical_projects.as_path()) {
        return Err(format!(
            "{}: project directory resolves outside its direct projects/<slug> location; remove the symlink and restore a regular directory",
            project_dir.display()
        ));
    }
    Ok(project_dir)
}

fn resolve_existing_project_child(
    project_dir: &Path,
    child: &str,
) -> Result<PathBuf, String> {
    let path = project_dir.join(child);
    let metadata = fs::symlink_metadata(&path).map_err(|e| {
        format!(
            "{}: project {} directory is unavailable: {e}; restore it before creating content",
            path.display(),
            child
        )
    })?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err(format!(
            "{}: project {} path must be a real directory, not a symlink or file; restore the directory",
            path.display(),
            child
        ));
    }
    let canonical_project = project_dir
        .canonicalize()
        .map_err(|e| format!("{}: cannot resolve project directory: {e}", project_dir.display()))?;
    let canonical_child = path
        .canonicalize()
        .map_err(|e| format!("{}: cannot resolve project {} directory: {e}", path.display(), child))?;
    if canonical_child.parent() != Some(canonical_project.as_path()) {
        return Err(format!(
            "{}: project {} directory resolves outside its expected location; remove the symlink and restore a regular directory",
            path.display(),
            child
        ));
    }
    Ok(path)
}

fn command_project_new(root: &Path, input_slug: &str) -> Result<PathBuf, String> {
    let slug = slugify(input_slug);
    if slug.is_empty() || slug != input_slug {
        return Err("project slug must already be lowercase ASCII kebab-case; choose a stable slug such as orbit-ledger".to_string());
    }
    let projects = resolve_projects_root(root)?;
    let dir = projects.join(&slug);
    match fs::symlink_metadata(&dir) {
        Ok(_) => {
            return Err(format!(
                "{}: project already exists or is a symlink; choose another slug instead of overwriting it",
                dir.display()
            ));
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(format!(
                "{}: cannot inspect project destination ({error}); check the projects directory",
                dir.display()
            ));
        }
    }
    let decisions_dir = dir.join("decisions");
    fs::create_dir_all(&decisions_dir)
        .map_err(|e| format!("{}: cannot create decisions directory: {e}", decisions_dir.display()))?;
    let notes_dir = dir.join("notes");
    fs::create_dir_all(&notes_dir)
        .map_err(|e| format!("{}: cannot create notes directory: {e}", notes_dir.display()))?;
    atomic_write(&decisions_dir.join(".gitkeep"), b"", false)?;
    atomic_write(&notes_dir.join(".gitkeep"), b"", false)?;
    let title = title_from_slug(&slug);
    let body = format!("# {title}\n\n## Current status\n\nNot started.\n\n## Next step\n\nDefine the first concrete step.\n");
    let content = new_document("project-state", &title, Some(&slug), None, &body)?;
    let path = dir.join("state.md");
    atomic_write(&path, content.as_bytes(), false)?;
    Ok(path)
}

fn command_decision_new(
    root: &Path,
    project_input: &str,
    slug_input: &str,
) -> Result<PathBuf, String> {
    let project = slugify(project_input);
    let slug = slugify(slug_input);
    if project.is_empty() || slug.is_empty() || project != project_input || slug != slug_input {
        return Err(
            "project and decision identifiers must be lowercase ASCII kebab-case".to_string(),
        );
    }
    let project_dir = resolve_existing_project_dir(root, &project)?;
    let decisions_dir = resolve_existing_project_child(&project_dir, "decisions")?;
    let title = title_from_slug(&slug);
    let body = "## Context\n\nDescribe the context and constraints.\n\n## Decision\n\nRecord the decision.\n\n## Consequences\n\nRecord positive and negative consequences.\n";
    let content = new_document("decision", &title, Some(&project), Some("proposed"), body)?;
    let path = decisions_dir.join(format!("{slug}.md"));
    atomic_write(&path, content.as_bytes(), false)?;
    Ok(path)
}

fn relative_display(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .to_string()
}

fn safe_managed_directory(
    root: &Path,
    name: &str,
    warnings: &mut Vec<String>,
) -> Option<PathBuf> {
    let path = root.join(name);
    let metadata = match fs::symlink_metadata(&path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return None,
        Err(error) => {
            warnings.push(format!(
                "{}: cannot inspect managed directory ({error}); check the path and filesystem permissions",
                path.display()
            ));
            return None;
        }
    };
    if metadata.file_type().is_symlink() {
        warnings.push(format!(
            "{}: managed directory is a symlink and was not traversed; restore a real directory inside the instance",
            path.display()
        ));
        return None;
    }
    if !metadata.is_dir() {
        warnings.push(format!(
            "{}: expected a directory; restore the managed directory",
            path.display()
        ));
        return None;
    }
    let canonical_root = match root.canonicalize() {
        Ok(root) => root,
        Err(error) => {
            warnings.push(format!(
                "{}: cannot resolve instance root ({error}); use a valid instance directory",
                root.display()
            ));
            return None;
        }
    };
    match path.canonicalize() {
        Ok(canonical)
            if canonical.starts_with(&canonical_root)
                && canonical.parent() == Some(canonical_root.as_path()) =>
        {
            Some(path)
        }
        Ok(_) => {
            warnings.push(format!(
                "{}: managed directory does not resolve to its direct child location inside the instance root; restore a regular directory",
                path.display()
            ));
            None
        }
        Err(error) => {
            warnings.push(format!(
                "{}: cannot resolve managed directory ({error}); repair the directory",
                path.display()
            ));
            None
        }
    }
}

fn command_today(root: &Path) -> Result<serde_json::Value, String> {
    let mut captures = Vec::new();
    let mut warnings = Vec::new();
    if let Some(inbox) = safe_managed_directory(root, "inbox", &mut warnings) {
        let entries = match fs::read_dir(&inbox) {
            Ok(entries) => entries,
            Err(error) => {
                warnings.push(format!(
                    "{}: cannot list captures ({error}); check the directory and permissions",
                    inbox.display()
                ));
                return Ok(json!({
                    "captures": captures,
                    "active_projects": [],
                    "warnings": warnings
                }));
            }
        };
        for entry in entries {

            let entry = entry
                .map_err(|e| format!("{}: cannot read inbox entry: {e}", inbox.display()))?;
            let path = entry.path();
            let kind = entry
                .file_type()
                .map_err(|e| format!("{}: cannot inspect inbox entry: {e}", path.display()))?;
            if kind.is_symlink() {
                warnings.push(format!(
                    "{}: symlink skipped; replace it with a regular Markdown file to include it",
                    path.display()
                ));
                continue;
            }
            let is_markdown = path
                .extension()
                .and_then(|extension| extension.to_str())
                .map(|extension| extension.eq_ignore_ascii_case("md"))
                .unwrap_or(false);
            if !kind.is_file() || !is_markdown {
                continue;
            }
            let content = fs::read_to_string(&path)
                .map_err(|e| format!("{}: cannot read capture: {e}", path.display()))?;
            match parse_frontmatter(&content, &path) {
                Ok(document) => {
                    let schema_errors = validate_document(&document, &path);
                    if !schema_errors.is_empty() {
                        warnings.extend(schema_errors);
                        continue;
                    }
                    if document.metadata["type"] != "capture" {
                        warnings.push(format!(
                            "{}: inbox Markdown is not type capture; move it to its correct content directory",
                            path.display()
                        ));
                        continue;
                    }
                    let title = document.metadata["title"]
                        .as_str()
                        .unwrap_or_else(|| path.file_stem().and_then(|s| s.to_str()).unwrap_or("Untitled"));
                    let created_at = document.metadata["created_at"].as_str().unwrap_or("");
                    captures.push(json!({
                        "path": relative_display(root, &path),
                        "title": title,
                        "created_at": created_at
                    }));
                }
                Err(error) => warnings.push(format!(
                    "{error}; restore valid frontmatter and run engcrate validate"
                )),
            }
        }
    }
    captures.sort_by(|left, right| {
        right["created_at"]
            .as_str()
            .unwrap_or("")
            .cmp(left["created_at"].as_str().unwrap_or(""))
            .then_with(|| {
                left["path"]
                    .as_str()
                    .unwrap_or("")
                    .cmp(right["path"].as_str().unwrap_or(""))
            })
    });

    let mut projects = Vec::new();
    if let Some(projects_root) = safe_managed_directory(root, "projects", &mut warnings) {
        let entries = match fs::read_dir(&projects_root) {
            Ok(entries) => entries,
            Err(error) => {
                warnings.push(format!(
                    "{}: cannot list projects ({error}); check the directory and permissions",
                    projects_root.display()
                ));
                return Ok(json!({
                    "captures": captures,
                    "active_projects": projects,
                    "warnings": warnings
                }));
            }
        };
        for entry in entries {

            let entry = entry
                .map_err(|e| format!("{}: cannot read project entry: {e}", projects_root.display()))?;
            let project_dir = entry.path();
            let kind = entry
                .file_type()
                .map_err(|e| format!("{}: cannot inspect project entry: {e}", project_dir.display()))?;
            if kind.is_symlink() {
                warnings.push(format!(
                    "{}: project directory is a symlink and was skipped; keep projects inside the instance root",
                    project_dir.display()
                ));
                continue;
            }
            if !kind.is_dir() {
                continue;
            }
            let slug = project_dir
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("");
            let state_path = project_dir.join("state.md");
            let state_metadata = match fs::symlink_metadata(&state_path) {
                Ok(metadata) => metadata,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(error) => {
                    warnings.push(format!(
                        "{}: cannot inspect project state: {error}",
                        state_path.display()
                    ));
                    continue;
                }
            };
            if state_metadata.file_type().is_symlink() || !state_metadata.is_file() {
                warnings.push(format!(
                    "{}: project state is not a regular file; repair state.md before using today",
                    state_path.display()
                ));
                continue;
            }
            let content = fs::read_to_string(&state_path)
                .map_err(|e| format!("{}: cannot read project state: {e}", state_path.display()))?;
            match parse_frontmatter(&content, &state_path) {
                Ok(document) => {
                    let schema_errors = validate_document(&document, &state_path);
                    if !schema_errors.is_empty()
                        || document.metadata["type"] != "project-state"
                        || document.metadata["project"].as_str() != Some(slug)
                    {
                        warnings.extend(schema_errors);
                        warnings.push(format!(
                            "{}: project-state metadata does not match its directory or schema; run engcrate validate and correct the reported fields",
                            state_path.display()
                        ));
                        continue;
                    }
                    projects.push(json!({
                        "slug": slug,
                        "path": relative_display(root, &state_path),
                        "title": document.metadata["title"],
                        "body": document.body
                    }));
                }
                Err(error) => warnings.push(format!(
                    "{error}; restore a valid project-state document and run engcrate validate"
                )),
            }
        }
    }
    projects.sort_by(|left, right| {
        left["slug"]
            .as_str()
            .unwrap_or("")
            .cmp(right["slug"].as_str().unwrap_or(""))
    });
    warnings.sort();
    warnings.dedup();
    Ok(json!({
        "captures": captures,
        "active_projects": projects,
        "warnings": warnings
    }))
}

fn command_project_status(root: &Path, input_slug: &str) -> Result<serde_json::Value, String> {
    let slug = slugify(input_slug);
    if slug.is_empty() || slug != input_slug {
        return Err(format!(
            "project identifier '{}' is not lowercase ASCII kebab-case; use a stable slug",
            input_slug
        ));
    }
    let project_dir = resolve_existing_project_dir(root, &slug)?;
    let state_path = project_dir.join("state.md");
    let metadata = fs::symlink_metadata(&state_path).map_err(|e| {
        format!(
            "{}: project state is unavailable: {e}; create or restore state.md",
            state_path.display()
        )
    })?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(format!(
            "{}: project state must be a regular file; replace the symlink or restore state.md",
            state_path.display()
        ));
    }
    let text = fs::read_to_string(&state_path)
        .map_err(|e| format!("{}: cannot read project state: {e}", state_path.display()))?;
    let document = parse_frontmatter(&text, &state_path)?;
    let schema_errors = validate_document(&document, &state_path);
    if !schema_errors.is_empty() {
        return Err(schema_errors.join("\n"));
    }
    if document.metadata["type"] != "project-state"
        || document.metadata["project"].as_str() != Some(slug.as_str())
    {
        return Err(format!(
            "{}: frontmatter type/project does not match this project; correct it using schemas/document.schema.json",
            state_path.display()
        ));
    }
    Ok(json!({
        "project": slug,
        "path": relative_display(root, &state_path),
        "title": document.metadata["title"],
        "body": document.body
    }))
}

fn command_note_new(root: &Path, project_input: &str, slug_input: &str) -> Result<PathBuf, String> {
    let project = slugify(project_input);
    let slug = slugify(slug_input);
    if project.is_empty() || slug.is_empty() || project != project_input || slug != slug_input {
        return Err("project and note identifiers must be lowercase ASCII kebab-case".to_string());
    }
    let project_dir = resolve_existing_project_dir(root, &project)?;
    let notes_dir = match fs::symlink_metadata(project_dir.join("notes")) {
        Ok(_) => resolve_existing_project_child(&project_dir, "notes")?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let path = project_dir.join("notes");
            fs::create_dir(&path)
                .map_err(|e| format!("{}: cannot create notes directory: {e}", path.display()))?;
            path
        }
        Err(error) => {
            return Err(format!(
                "{}: cannot inspect notes directory: {error}",
                project_dir.join("notes").display()
            ));
        }
    };
    let body = read_capture_body()?;
    if body.trim().is_empty() {
        return Err("project note body is empty; pipe Markdown on stdin or configure VISUAL/EDITOR".to_string());
    }
    let title = first_nonempty_line(&body)
        .ok_or_else(|| "project note body is empty; provide at least one non-empty line".to_string())?;
    let content = new_document("project-note", &title, Some(&project), None, &body)?;
    let path = notes_dir.join(format!("{slug}.md"));
    atomic_write(&path, content.as_bytes(), false)?;
    Ok(path)
}

fn instance_layout_problems(root: &Path) -> Vec<String> {
    let canonical_root = match root.canonicalize() {
        Ok(path) => path,
        Err(error) => {
            return vec![format!(
                "{}: cannot resolve instance root ({error}); use a valid initialized instance",
                root.display()
            )];
        }
    };
    let mut problems = Vec::new();
    for name in [
        "inbox",
        "projects",
        "reference",
        "archive",
        "attachments",
        "templates",
        ".engcrate",
    ] {
        let path = root.join(name);
        let metadata = match fs::symlink_metadata(&path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                problems.push(format!(
                    "{}: required instance directory is missing; restore it with engcrate init or recreate the directory",
                    path.display()
                ));
                continue;
            }
            Err(error) => {
                problems.push(format!(
                    "{}: cannot inspect required instance directory ({error}); check the filesystem and permissions",
                    path.display()
                ));
                continue;
            }
        };
        if metadata.file_type().is_symlink() {
            problems.push(format!(
                "{}: required instance directory must not be a symlink; restore a real directory inside the instance",
                path.display()
            ));
            continue;
        }
        if !metadata.is_dir() {
            problems.push(format!(
                "{}: required instance path is not a directory; restore the directory",
                path.display()
            ));
            continue;
        }
        match path.canonicalize() {
            Ok(canonical)
                if canonical.starts_with(&canonical_root)
                    && canonical.parent() == Some(canonical_root.as_path()) => {}
            Ok(_) => problems.push(format!(
                "{}: required instance directory resolves outside its expected root location; restore a regular directory",
                path.display()
            )),
            Err(error) => problems.push(format!(
                "{}: cannot resolve required instance directory ({error}); repair the directory",
                path.display()
            )),
        }
    }
    problems.sort();
    problems.dedup();
    problems
}

fn doctor_report(explicit_instance: Option<&str>, cwd: &Path) -> serde_json::Value {
    let registry_path_result = registry_path();
    let registry_result = load_registry();
    let registry_path_text = registry_path_result
        .as_ref()
        .map(|path| path.to_string_lossy().to_string())
        .unwrap_or_default();
    let registry_exists = registry_path_result
        .as_ref()
        .map(|path| path.exists())
        .unwrap_or(false);

    let (
        registry_valid,
        registry_count,
        active_instance_id,
        registry_error,
        registry_action,
        registry_state,
        registry_entries,
        registry_problems,
    ) = match registry_result {
        Ok(registry) => {
            let mut entries = Vec::new();
            let mut problems = Vec::new();
            for entry in &registry.instances {
                let registered_path = PathBuf::from(entry.path.as_str());
                let entry_result = match registered_path.canonicalize() {
                    Err(error) => Err(format!(
                        "registered path is unavailable ({error}); move the instance back or re-register its current path"
                    )),
                    Ok(root) => match load_marker(&root) {
                        Err(error) => Err(format!(
                            "instance marker is invalid ({error}); repair the marker or remove/re-register this registry entry"
                        )),
                        Ok(marker) if marker.instance_id != entry.instance_id => Err(format!(
                            "marker UUID {} does not match registry UUID {}; re-register the instance after verifying its identity",
                            marker.instance_id, entry.instance_id
                        )),
                        Ok(_) if !root.is_dir() => Err(
                            "registered path is not a directory; re-register the correct instance root".to_string()
                        ),
                        Ok(_) => Ok(()),
                    },
                };
                let (state, error, suggested_action) = match entry_result {
                    Ok(()) => ("valid", serde_json::Value::Null, serde_json::Value::Null),
                    Err(error) => {
                        let action = "Verify the instance root and marker, then run engcrate instance register <PATH> to refresh the registry entry.";
                        problems.push(format!("{}: {}", entry.path, error));
                        ("problem", json!(error), json!(action))
                    }
                };
                entries.push(json!({
                    "instance_id": entry.instance_id,
                    "path": entry.path,
                    "label": entry.label,
                    "state": state,
                    "error": error,
                    "suggested_action": suggested_action
                }));
            }
            let registry_action = if registry_exists {
                serde_json::Value::Null
            } else {
                json!("Run engcrate instance register <PATH> to register the resolved instance in the machine-local registry.")
            };
            (
                true,
                registry.instances.len(),
                registry.active_instance_id,
                serde_json::Value::Null,
                registry_action,
                if registry_exists { "valid" } else { "missing" },
                entries,
                problems,
            )
        }
        Err(error) => (
            false,
            0,
            None,
            json!(error),
            json!("Correct the registry JSON/schema or re-register the affected instance; see the cause above."),
            "invalid",
            Vec::new(),
            Vec::new(),
        ),
    };

    let resolution = resolve_instance(explicit_instance, cwd);
    let (
        resolved,
        instance_path,
        instance_id,
        source,
        resolution_error,
        resolution_action,
        layout_valid,
        layout_problems,
    ) = match resolution {
        Ok(instance) => {
            let problems = instance_layout_problems(&instance.root);
            (
                true,
                json!(instance.root.to_string_lossy().to_string()),
                json!(instance.marker.instance_id),
                json!(instance.source),
                serde_json::Value::Null,
                serde_json::Value::Null,
                problems.is_empty(),
                problems,
            )
        }
        Err(error) => (
            false,
            serde_json::Value::Null,
            serde_json::Value::Null,
            serde_json::Value::Null,
            json!(error),
            json!("Run engcrate init <PATH>, or register an existing instance and select it with engcrate instance use <UUID>."),
            false,
            Vec::new(),
        ),
    };
    let healthy = registry_valid
        && registry_exists
        && registry_problems.is_empty()
        && resolved
        && layout_valid;
    json!({
        "healthy": healthy,
        "registry": {
            "path": registry_path_text,
            "state": registry_state,
            "exists": registry_exists,
            "valid": registry_valid,
            "instance_count": registry_count,
            "active_instance_id": active_instance_id,
            "entries": registry_entries,
            "problems": registry_problems,
            "error": registry_error,
            "suggested_action": registry_action
        },
        "resolution": {
            "resolved": resolved,
            "instance_path": instance_path,
            "instance_id": instance_id,
            "source": source,
            "error": resolution_error,
            "suggested_action": resolution_action,
            "layout_valid": layout_valid,
            "layout_problems": layout_problems
        }
    })
}

fn print_doctor(report: &serde_json::Value) {
    println!("Registry: {}", report["registry"]["path"].as_str().unwrap_or("(unavailable)"));
    println!("Registry state: {}", report["registry"]["state"].as_str().unwrap_or("unknown"));
    println!("Registry schema valid: {}", report["registry"]["valid"]);
    println!("Registered instances: {}", report["registry"]["instance_count"]);
    println!(
        "Default instance: {}",
        report["registry"]["active_instance_id"].as_str().unwrap_or("(none)")
    );
    if let Some(entries) = report["registry"]["entries"].as_array() {
        for entry in entries {
            println!(
                "  {}  {}  [{}]",
                entry["instance_id"].as_str().unwrap_or(""),
                entry["path"].as_str().unwrap_or(""),
                entry["state"].as_str().unwrap_or("unknown")
            );
            if let Some(error) = entry["error"].as_str() {
                println!("    Problem: {error}");
                println!(
                    "    Suggested correction: {}",
                    entry["suggested_action"].as_str().unwrap_or("repair or re-register the instance")
                );
            }
        }
    }
    if !report["registry"]["error"].is_null()
        || report["registry"]["state"].as_str() == Some("missing")
    {
        println!(
            "Registry problem: {}",
            report["registry"]["error"]
                .as_str()
                .unwrap_or("registry file is missing")
        );
        if let Some(action) = report["registry"]["suggested_action"].as_str() {
            println!("Suggested correction: {action}");
        }
    }
    if report["resolution"]["resolved"] == true {
        println!("Resolved instance: {}", report["resolution"]["instance_path"].as_str().unwrap_or(""));
        println!("UUID: {}", report["resolution"]["instance_id"].as_str().unwrap_or(""));
        println!("Selected by: {}", report["resolution"]["source"].as_str().unwrap_or(""));
        println!(
            "Instance layout: {}",
            if report["resolution"]["layout_valid"] == true { "valid" } else { "problems found" }
        );
        if let Some(problems) = report["resolution"]["layout_problems"].as_array() {
            for problem in problems {
                println!("  Problem: {}", problem.as_str().unwrap_or(""));
            }
        }
    } else {
        println!("Resolved instance: no");
        println!("Cause: {}", report["resolution"]["error"].as_str().unwrap_or("no active instance"));
        println!("Suggested correction: {}", report["resolution"]["suggested_action"].as_str().unwrap_or("select an instance"));
    }
    if report["healthy"] == true {
        println!("Doctor: healthy");
    } else {
        println!("Doctor: problems found");
    }
}

fn version_report() -> serde_json::Value {
    json!({
        "product_version": env!("CARGO_PKG_VERSION"),
        "content_format_version": 1,
        "index_schema_version": null
    })
}

fn print_validation(report: &ValidationReport, json_output: bool) {
    if json_output {
        let valid = report.errors.is_empty();
        println!(
            "{}",
            json!({
                "checked_files": report.checked_files,
                "errors": &report.errors,
                "warnings": &report.warnings,
                "valid": valid
            })
        );
        return;
    }
    println!("Checked {} Markdown files", report.checked_files);
    for warning in &report.warnings {
        println!("warning: {warning}");
    }
    for error in &report.errors {
        println!("error: {error}");
    }
    if report.errors.is_empty() && report.warnings.is_empty() {
        println!("Validation passed");
    } else if report.errors.is_empty() {
        println!(
            "Validation passed with {} warning(s)",
            report.warnings.len()
        );
    } else {
        println!("Validation failed with {} error(s)", report.errors.len());
    }
}

fn main_result() -> Result<(), String> {
    let mut args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args[0] == "help" || args[0] == "--help" {
        usage();
        return Ok(());
    }
    let mut explicit_instance: Option<String> = None;
    if args.first().map(String::as_str) == Some("--instance") {
        if args.len() < 3 {
            return Err("--instance requires a path or UUID before the command".to_string());
        }
        explicit_instance = Some(args.remove(1));
        args.remove(0);
    }
    let command_name = args.first().cloned().unwrap_or_default();
    if command_name != "capture" && args.iter().any(|arg| arg == "--instance") {
        return Err("place --instance <PATH|UUID> before the command".to_string());
    }
    let accepts_json = matches!(
        command_name.as_str(),
        "today" | "validate" | "doctor" | "version"
    ) || (command_name == "project"
        && args.get(1).map(String::as_str) == Some("status"))
        || (command_name == "instance"
            && matches!(
                args.get(1).map(String::as_str),
                Some("list") | Some("current")
            ));
    let json_output = accepts_json && args.iter().any(|a| a == "--json");
    let strict = command_name == "validate" && args.iter().any(|a| a == "--strict");
    if accepts_json {
        args.retain(|a| a != "--json");
    }
    if command_name == "validate" {
        args.retain(|a| a != "--strict");
    }
    if args.is_empty() {
        return Err("missing command; run engcrate --help".to_string());
    }

    match args[0].as_str() {
        "init" => {
            let path = args
                .get(1)
                .map(|value| PathBuf::from(value.as_str()))
                .unwrap_or(
                    env::current_dir()
                        .map_err(|e| format!("cannot read current directory: {e}"))?,
                );
            let marker = init_instance(&path)?;
            println!(
                "Initialized Engcrate instance at {}",
                path.canonicalize().unwrap_or(path).display()
            );
            println!("Instance UUID: {}", marker.instance_id);
        }
        "instance" => match args.get(1).map(String::as_str) {
            Some("register") => {
                let path = args.get(2).ok_or_else(|| {
                    "usage: engcrate instance register <PATH> [--label LABEL]".to_string()
                })?;
                if args.iter().any(|arg| arg == "--label")
                    && !args.windows(2).any(|pair| pair[0] == "--label")
                {
                    return Err("--label requires a non-empty label value".to_string());
                }
                let label = args
                    .windows(2)
                    .find(|w| w[0] == "--label")
                    .map(|w| w[1].clone());
                let marker = register_instance(Path::new(path), label)?;
                println!("Registered instance {}", marker.instance_id);
            }
            Some("list") => {
                let registry = match load_registry() {
                    Ok(registry) => registry,
                    Err(error) => {
                        if json_output {
                            println!(
                                "{}",
                                json!({
                                    "registry": null,
                                    "error": error,
                                    "suggested_action": "Correct the registry JSON/schema or re-register the affected instance."
                                })
                            );
                        }
                        return Err(error);
                    }
                };
                if json_output {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&registry).map_err(|e| e.to_string())?
                    );
                } else if registry.instances.is_empty() {
                    println!("No registered instances");
                } else {
                    for entry in &registry.instances {
                        let active = if registry.active_instance_id.as_deref()
                            == Some(entry.instance_id.as_str())
                        {
                            " [default]"
                        } else {
                            ""
                        };
                        println!(
                            "{}  {}  {}{}",
                            entry.instance_id,
                            entry.path,
                            entry.label.as_deref().unwrap_or(""),
                            active
                        );
                    }
                }
            }
            Some("use") => {
                let id = args
                    .get(2)
                    .ok_or_else(|| "usage: engcrate instance use <UUID>".to_string())?;
                let resolved = resolve_instance(
                    Some(id.as_str()),
                    &env::current_dir().map_err(|e| e.to_string())?,
                )?;
                let mut registry = load_registry()?;
                registry.active_instance_id = Some(resolved.marker.instance_id.clone());
                save_registry(&registry)?;
                println!(
                    "Default instance: {} ({})",
                    resolved.root.display(),
                    resolved.marker.instance_id
                );
            }
            Some("current") => {
                let cwd = env::current_dir()
                    .map_err(|e| format!("cannot read current directory: {e}"))?;
                let resolved = match resolve_instance(explicit_instance.as_deref(), &cwd) {
                    Ok(instance) => instance,
                    Err(error) => {
                        if json_output {
                            println!(
                                "{}",
                                json!({
                                    "instance_id": null,
                                    "path": null,
                                    "source": null,
                                    "error": error,
                                    "suggested_action": "Run engcrate init <PATH>, or register an existing instance and select it with engcrate instance use <UUID>."
                                })
                            );
                        }
                        return Err(error);
                    }
                };
                if json_output {
                    println!(
                        "{}",
                        json!({"instance_id":resolved.marker.instance_id,"path":resolved.root.to_string_lossy().to_string(),"source":resolved.source})
                    );
                } else {
                    println!(
                        "{} ({})",
                        resolved.root.display(),
                        resolved.marker.instance_id
                    );
                    println!("Selected by: {}", resolved.source);
                }
            }
            _ => return Err("usage: engcrate instance register|list|use|current".to_string()),
        },
        "today" => {
            let cwd =
                env::current_dir().map_err(|e| format!("cannot read current directory: {e}"))?;
            let instance = match resolve_instance(explicit_instance.as_deref(), &cwd) {
                Ok(instance) => instance,
                Err(error) => {
                    if json_output {
                        println!(
                            "{}",
                            json!({
                                "captures": [],
                                "active_projects": [],
                                "warnings": [],
                                "error": error,
                                "suggested_action": "Run engcrate instance current to inspect resolution, then select a valid instance with --instance or repair the instance registry."
                            })
                        );
                    }
                    return Err(error);
                }
            };
            let report = match command_today(&instance.root) {
                Ok(report) => report,
                Err(error) => {
                    if json_output {
                        println!(
                            "{}",
                            json!({
                                "captures": [],
                                "active_projects": [],
                                "warnings": [],
                                "error": error,
                                "suggested_action": "Run engcrate instance current to inspect resolution, then select a valid instance with --instance or repair the instance registry."
                            })
                        );
                    }
                    return Err(error);
                }
            };
            if json_output {
                println!("{}", serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?);
            } else {
                println!("Recent captures (newest first):");
                let captures = report["captures"].as_array().cloned().unwrap_or_default();
                if captures.is_empty() {
                    println!("  No recent captures");
                }
                for capture in captures {
                    println!(
                        "  {}  {}  ({})",
                        capture["created_at"].as_str().unwrap_or(""),
                        capture["title"].as_str().unwrap_or("Untitled"),
                        capture["path"].as_str().unwrap_or("")
                    );
                }
                println!();
                println!("Active projects (projects with a state.md outside archive/):");
                let projects = report["active_projects"].as_array().cloned().unwrap_or_default();
                if projects.is_empty() {
                    println!("  No active projects");
                }
                for project in projects {
                    println!(
                        "  {} ({})",
                        project["title"].as_str().unwrap_or("Untitled"),
                        project["slug"].as_str().unwrap_or("")
                    );
                    if let Some(body) = project["body"].as_str() {
                        for line in body.lines() {
                            println!("    {line}");
                        }
                    }
                    println!();
                }
                if let Some(warnings) = report["warnings"].as_array() {
                    for warning in warnings {
                        println!("warning: {}", warning.as_str().unwrap_or(""));
                    }
                }
            }
        }
        "doctor" => {
            let cwd =
                env::current_dir().map_err(|e| format!("cannot read current directory: {e}"))?;
            let report = doctor_report(explicit_instance.as_deref(), &cwd);
            if json_output {
                println!("{}", serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?);
            } else {
                print_doctor(&report);
            }
        }
        "version" => {
            let report = version_report();
            if json_output {
                println!("{}", serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?);
            } else {
                println!("Engcrate {}", report["product_version"].as_str().unwrap_or(""));
                println!("Content format: {}", report["content_format_version"]);
                println!("Index schema: not introduced yet (search is Phase 3)");
            }
        }
        "capture" => {
            let cwd =
                env::current_dir().map_err(|e| format!("cannot read current directory: {e}"))?;
            let instance = resolve_instance(explicit_instance.as_deref(), &cwd)?;
            let path = command_capture(&instance.root, &args[1..])?;
            println!(
                "Captured: {}",
                path.strip_prefix(&instance.root).unwrap_or(&path).display()
            );
        }
        "project" if args.get(1).map(String::as_str) == Some("new") => {
            let cwd =
                env::current_dir().map_err(|e| format!("cannot read current directory: {e}"))?;
            let instance = resolve_instance(explicit_instance.as_deref(), &cwd)?;
            let slug = args
                .get(2)
                .ok_or_else(|| "usage: engcrate project new <slug>".to_string())?;
            let path = command_project_new(&instance.root, slug)?;
            println!(
                "Created project: {}",
                path.strip_prefix(&instance.root).unwrap_or(&path).display()
            );
        }
        "project" if args.get(1).map(String::as_str) == Some("status") => {
            let cwd =
                env::current_dir().map_err(|e| format!("cannot read current directory: {e}"))?;
            let slug = args
                .get(2)
                .ok_or_else(|| "usage: engcrate project status <slug> [--json]".to_string())?;
            let instance = match resolve_instance(explicit_instance.as_deref(), &cwd) {
                Ok(instance) => instance,
                Err(error) => {
                    if json_output {
                        println!(
                            "{}",
                            json!({
                                "project": slug,
                                "path": null,
                                "title": null,
                                "body": null,
                                "error": error,
                                "suggested_action": "Select a valid instance with --instance, ENGCRATE_INSTANCE, or the instance registry."
                            })
                        );
                    }
                    return Err(error);
                }
            };
            let report = match command_project_status(&instance.root, slug) {
                Ok(report) => report,
                Err(error) => {
                    if json_output {
                        println!(
                            "{}",
                            json!({
                                "project": slug,
                                "path": null,
                                "title": null,
                                "body": null,
                                "error": error,
                                "suggested_action": "Check the project slug and restore a regular, schema-valid projects/<slug>/state.md."
                            })
                        );
                    }
                    return Err(error);
                }
            };
            if json_output {
                println!("{}", serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?);
            } else {
                println!("{} ({})", report["title"].as_str().unwrap_or("Untitled"), slug);
                println!("File: {}", report["path"].as_str().unwrap_or(""));
                println!();
                println!("{}", report["body"].as_str().unwrap_or(""));
            }
        }
        "note" if args.get(1).map(String::as_str) == Some("new") => {
            let cwd =
                env::current_dir().map_err(|e| format!("cannot read current directory: {e}"))?;
            let instance = resolve_instance(explicit_instance.as_deref(), &cwd)?;
            let project = args
                .get(2)
                .ok_or_else(|| "usage: engcrate note new <project> <slug>".to_string())?;
            let slug = args
                .get(3)
                .ok_or_else(|| "usage: engcrate note new <project> <slug>".to_string())?;
            if args.len() > 4 {
                return Err("usage: engcrate note new <project> <slug>; provide the body through stdin or VISUAL/EDITOR".to_string());
            }
            let path = command_note_new(&instance.root, project, slug)?;
            println!(
                "Created project note: {}",
                path.strip_prefix(&instance.root).unwrap_or(&path).display()
            );
        }
        "decision" if args.get(1).map(String::as_str) == Some("new") => {
            let cwd =
                env::current_dir().map_err(|e| format!("cannot read current directory: {e}"))?;
            let instance = resolve_instance(explicit_instance.as_deref(), &cwd)?;
            let project = args
                .get(2)
                .ok_or_else(|| "usage: engcrate decision new <project> <slug>".to_string())?;
            let slug = args
                .get(3)
                .ok_or_else(|| "usage: engcrate decision new <project> <slug>".to_string())?;
            let path = command_decision_new(&instance.root, project, slug)?;
            println!(
                "Created decision: {}",
                path.strip_prefix(&instance.root).unwrap_or(&path).display()
            );
        }
        "validate" => {
            let cwd =
                env::current_dir().map_err(|e| format!("cannot read current directory: {e}"))?;
            let instance = match resolve_instance(explicit_instance.as_deref(), &cwd) {
                Ok(instance) => instance,
                Err(error) => {
                    if json_output {
                        println!(
                            "{}",
                            json!({
                                "checked_files": 0,
                                "errors": [error],
                                "warnings": [],
                                "valid": false
                            })
                        );
                    } else {
                        println!("error: {error}");
                    }
                    return Err(error);
                }
            };
            let report = match validate_instance(&instance.root, strict) {
                Ok(report) => report,
                Err(error) => {
                    if json_output {
                        println!(
                            "{}",
                            json!({
                                "checked_files": 0,
                                "errors": [error],
                                "warnings": [],
                                "valid": false
                            })
                        );
                    } else {
                        println!("error: {error}");
                    }
                    return Err("validation could not complete; correct the reported filesystem or instance problem and run validate again".to_string());
                }
            };
            let failed = !report.errors.is_empty();
            print_validation(&report, json_output);
            if failed {
                return Err(
                    "validation failed; fix the reported files and run validate again".to_string(),
                );
            }
        }
        _ => {
            return Err(format!(
                "unknown or unsupported command '{}'; run engcrate --help",
                args[0]
            ))
        }
    }
    Ok(())
}

fn main() {
    if let Err(error) = main_result() {
        fail(error);
    }
}
