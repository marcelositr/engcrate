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
    println!("Engcrate 0.1.0\n\nCommands:\n  init [PATH]\n  capture [TEXT]\n  project new <slug>\n  decision new <project> <slug>\n  validate [--strict] [--json]\n  doctor [--json]\n  instance register <PATH> [--label LABEL]\n  instance list\n  instance use <UUID>\n  instance current\n\nGlobal option: --instance <PATH|UUID>");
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

fn command_project_new(root: &Path, input_slug: &str) -> Result<PathBuf, String> {
    let slug = slugify(input_slug);
    if slug.is_empty() || slug != input_slug {
        return Err("project slug must already be lowercase ASCII kebab-case; choose a stable slug such as orbit-ledger".to_string());
    }
    let dir = root.join("projects").join(&slug);
    if dir.exists() {
        return Err(format!(
            "{}: project already exists; choose another slug instead of overwriting it",
            dir.display()
        ));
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
    let project_dir = root.join("projects").join(&project);
    if !project_dir.is_dir() {
        return Err(format!(
            "{}: project does not exist; create it first with engcrate project new {}",
            project_dir.display(),
            project
        ));
    }
    let title = title_from_slug(&slug);
    let body = "## Context\n\nDescribe the context and constraints.\n\n## Decision\n\nRecord the decision.\n\n## Consequences\n\nRecord positive and negative consequences.\n";
    let content = new_document("decision", &title, Some(&project), Some("proposed"), body)?;
    let path = project_dir.join("decisions").join(format!("{slug}.md"));
    atomic_write(&path, content.as_bytes(), false)?;
    Ok(path)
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
    let accepts_json = matches!(command_name.as_str(), "validate" | "doctor" | "instance");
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
                let registry = load_registry()?;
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
                let resolved = resolve_instance(explicit_instance.as_deref(), &cwd)?;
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
        "doctor" => {
            let config = registry_path()?;
            let cwd =
                env::current_dir().map_err(|e| format!("cannot read current directory: {e}"))?;
            match resolve_instance(explicit_instance.as_deref(), &cwd) {
                Ok(instance) => {
                    if json_output {
                        println!(
                            "{}",
                            json!({"registry_path":config.to_string_lossy().to_string(),"instance_id":instance.marker.instance_id,"instance_path":instance.root.to_string_lossy().to_string(),"selected_by":instance.source,"healthy":true})
                        );
                    } else {
                        println!("Registry: {}", config.display());
                        println!("Instance: {}", instance.root.display());
                        println!("UUID: {}", instance.marker.instance_id);
                        println!("Selected by: {}", instance.source);
                        println!("Marker: valid");
                    }
                }
                Err(error) => {
                    if json_output {
                        println!(
                            "{}",
                            json!({"registry_path":config.to_string_lossy().to_string(),"instance":null,"healthy":false,"error":error})
                        );
                    } else {
                        println!("Registry: {}", config.display());
                        println!("Instance: not resolved");
                        println!("Cause: {error}");
                    }
                }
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
            let instance = resolve_instance(explicit_instance.as_deref(), &cwd)?;
            let report = validate_instance(&instance.root, strict)?;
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
