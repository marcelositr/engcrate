use crate::{
    atomic_write, make_metadata, now_rfc3339, parse_frontmatter, render_document, slugify,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs,
    io::{Read, Write},
    path::{Component, Path, PathBuf},
};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use uuid::Uuid;

const MAX_ATTACHMENT: u64 = crate::attachment::MAX_ATTACHMENT_BYTES;
const MAX_JOURNAL_BYTES: u64 = 4 * 1024 * 1024;
const WARN_TOTAL: u64 = crate::attachment::WARN_ATTACHMENT_TOTAL_BYTES;

// Import limits are intentionally independent from the stricter MCP read budgets.
const MAX_SOURCE_ENTRIES: usize = 4096;
const MAX_SOURCE_DEPTH: usize = 32;
const MAX_MARKDOWN_FILES: usize = 500;
const MAX_MARKDOWN_BYTES: u64 = 1024 * 1024;
const MAX_TOTAL_READ_BYTES: u64 = 256 * 1024 * 1024;
const MAX_EXISTING_ATTACHMENT_ENTRIES: usize = 4096;
const MAX_EXISTING_ATTACHMENT_DEPTH: usize = 32;

#[derive(Default)]
struct ScanBudget {
    entries: usize,
    markdown_files: usize,
    bytes_read: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportItem {
    pub source: String,
    pub destination: Option<String>,
    pub action: String,
    pub reason: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportReport {
    pub source: String,
    pub destination_instance: String,
    pub dry_run: bool,
    pub applied: bool,
    pub blocked: bool,
    pub imported: usize,
    pub converted: usize,
    pub excluded: usize,
    pub unresolved_links: usize,
    pub unknown_frontmatter: usize,
    pub attachment_bytes: u64,
    pub warnings: Vec<String>,
    pub items: Vec<ImportItem>,
}
#[derive(Clone)]
struct Entry {
    relative: PathBuf,
    bytes: Vec<u8>,
    markdown: bool,
}
#[derive(Clone)]
struct WritePlan {
    source: String,
    source_path: PathBuf,
    target: PathBuf,
    bytes: Vec<u8>,
    action: String,
    markdown_body: Option<String>,
    metadata: Option<Value>,
    raw_frontmatter: Option<String>,
}
#[derive(Serialize, Deserialize)]
struct Journal {
    version: u8,
    stage_dir: String,
    writes: Vec<JournalWrite>,
    installed: Vec<String>,
}
#[derive(Serialize, Deserialize)]
struct JournalWrite {
    destination: String,
    staged: String,
    size: u64,
    sha256: String,
}

impl JournalWrite {
    fn new(destination: impl Into<String>, staged: impl Into<String>, bytes: &[u8]) -> Self {
        Self {
            destination: destination.into(),
            staged: staged.into(),
            size: bytes.len() as u64,
            sha256: format!("{:x}", Sha256::digest(bytes)),
        }
    }

    fn matches(&self, bytes: &[u8]) -> bool {
        bytes.len() as u64 == self.size && format!("{:x}", Sha256::digest(bytes)) == self.sha256
    }
}

fn charge_read_budget(total: &mut u64, amount: u64, label: &str) -> Result<(), String> {
    *total = total.saturating_add(amount);
    if *total > MAX_TOTAL_READ_BYTES {
        return Err(format!(
            "{label}: recovery read budget exceeds {MAX_TOTAL_READ_BYTES} bytes"
        ));
    }
    Ok(())
}

fn read_regular_file_limited(path: &Path, maximum: u64, label: &str) -> Result<Vec<u8>, String> {
    let metadata = fs::symlink_metadata(path)
        .map_err(|error| format!("{}: cannot inspect {label}: {error}", path.display()))?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(format!(
            "{}: {label} must be a regular file",
            path.display()
        ));
    }
    if metadata.len() > maximum {
        return Err(format!(
            "{}: {label} exceeds the {maximum}-byte read limit",
            path.display()
        ));
    }

    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC | libc::O_NONBLOCK);
    }
    let mut file = options
        .open(path)
        .map_err(|error| format!("{}: cannot safely open {label}: {error}", path.display()))?;
    let before = file
        .metadata()
        .map_err(|error| format!("{}: cannot inspect opened {label}: {error}", path.display()))?;
    if !before.is_file() || before.len() != metadata.len() || before.len() > maximum {
        return Err(format!(
            "{}: {label} changed before reading",
            path.display()
        ));
    }

    let mut bytes = Vec::new();
    Read::by_ref(&mut file)
        .take(maximum.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|error| format!("{}: cannot read {label}: {error}", path.display()))?;
    let after = file
        .metadata()
        .map_err(|error| format!("{}: cannot recheck {label}: {error}", path.display()))?;
    if bytes.len() as u64 > maximum
        || after.len() > maximum
        || before.len() != after.len()
        || bytes.len() as u64 != after.len()
    {
        return Err(format!("{}: {label} changed while reading", path.display()));
    }
    Ok(bytes)
}

pub fn print_report(r: &ImportReport) {
    println!("Import source: {}", r.source);
    println!("Destination: {}", r.destination_instance);
    println!(
        "Mode: {}",
        if r.blocked {
            "blocked (no writes)"
        } else if r.dry_run {
            "dry-run (no writes)"
        } else if r.applied {
            "applied"
        } else {
            "not applied"
        }
    );
    println!(
        "Imported: {}  Converted: {}  Excluded: {}",
        r.imported, r.converted, r.excluded
    );
    println!(
        "Unresolved links: {}  Unknown frontmatter: {}",
        r.unresolved_links, r.unknown_frontmatter
    );
    for w in &r.warnings {
        println!("warning: {w}")
    }
    for i in &r.items {
        if let Some(d) = &i.destination {
            println!("{}: {} -> {}", i.action, i.source, d)
        } else {
            println!(
                "exclude: {} ({})",
                i.source,
                i.reason.as_deref().unwrap_or("unknown")
            )
        }
    }
}

pub fn import_path(source: &Path, instance: &Path, apply: bool) -> Result<ImportReport, String> {
    let source = source
        .canonicalize()
        .map_err(|e| format!("{}: {e}", source.display()))?;
    if !source.is_dir() {
        return Err("import source must be a directory".into());
    }
    let root = instance
        .canonicalize()
        .map_err(|e| format!("{}: {e}", instance.display()))?;
    crate::load_marker(&root)?;
    if source.starts_with(&root) || root.starts_with(&source) {
        return Err("import source and destination instance trees must not overlap".into());
    }
    let pending = root.join(".engcrate/tmp");
    if let Ok(meta) = fs::symlink_metadata(&pending) {
        if meta.file_type().is_symlink() || !meta.is_dir() {
            return Err(format!(
                "{}: import staging path is not a regular directory",
                pending.display()
            ));
        }
        for entry in fs::read_dir(&pending).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let journal = entry.path().join("journal.json");
            if let Ok(m) = fs::symlink_metadata(&journal) {
                if m.is_file() && !m.file_type().is_symlink() {
                    return Err(format!("unfinished import transaction found at {}; run engcrate import recover <JOURNAL> before starting another import",journal.display()));
                }
            }
        }
    }
    let mut r = ImportReport {
        source: source.display().to_string(),
        destination_instance: root.display().to_string(),
        dry_run: !apply,
        applied: false,
        blocked: false,
        imported: 0,
        converted: 0,
        excluded: 0,
        unresolved_links: 0,
        unknown_frontmatter: 0,
        attachment_bytes: 0,
        warnings: Vec::new(),
        items: Vec::new(),
    };
    let mut entries = Vec::new();
    let mut scan_budget = ScanBudget::default();
    scan(&source, &source, 0, &mut entries, &mut r, &mut scan_budget)?;
    let mut attachment_targets = HashMap::new();
    let mut writes = Vec::new();
    let mut counts: HashMap<String, usize> = HashMap::new();
    for e in entries.iter().filter(|e| !e.markdown) {
        if e.bytes.len() as u64 <= MAX_ATTACHMENT {
            if let Some((_, ext)) = sniff(&e.bytes) {
                if let Ok(name) = safe_name(&e.relative, Some(ext)) {
                    attachment_targets
                        .insert(e.relative.clone(), PathBuf::from("attachments").join(name));
                }
            }
        }
    }
    for e in entries.iter().filter(|e| e.markdown) {
        let text = match String::from_utf8(e.bytes.clone()) {
            Ok(s) => s,
            Err(_) => {
                exclude(&mut r, &e.relative, "Markdown is not valid UTF-8");
                continue;
            }
        };
        let (meta, body, raw) = match split_doc(&text, &e.relative) {
            Ok(v) => v,
            Err(err) => {
                exclude(&mut r, &e.relative, &err);
                continue;
            }
        };
        if meta
            .get("schema_version")
            .and_then(Value::as_u64)
            .map(|v| v > 1)
            .unwrap_or(false)
        {
            exclude(
                &mut r,
                &e.relative,
                "future Engcrate content schema version; refusing to downgrade or reinterpret",
            );
            continue;
        }
        let declared_type = meta
            .get("type")
            .or_else(|| meta.get("kind"))
            .and_then(Value::as_str)
            .unwrap_or("");
        let supported_type = [
            "capture",
            "project-state",
            "decision",
            "project-note",
            "reference",
            "map",
            "runbook",
            "postmortem",
        ]
        .contains(&declared_type);
        let mut unknown: Vec<String> = meta
            .as_object()
            .map(|o| {
                o.keys()
                    .filter(|k| {
                        ![
                            "schema_version",
                            "type",
                            "title",
                            "created_at",
                            "updated_at",
                            "id",
                            "project",
                            "tags",
                            "source",
                            "status",
                            "kind",
                        ]
                        .contains(&k.as_str())
                    })
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        if !declared_type.is_empty() && !supported_type {
            unknown.push(format!("unsupported type value: {declared_type}"));
            r.warnings.push(format!("{}: unsupported source type '{declared_type}' preserved in original frontmatter; imported as reference",e.relative.display()));
        }
        if !unknown.is_empty() {
            r.unknown_frontmatter += 1;
            r.warnings.push(format!(
                "{}: preserved unknown frontmatter fields: {}",
                e.relative.display(),
                unknown.join(", ")
            ))
        }
        let project = meta
            .get("project")
            .and_then(Value::as_str)
            .map(slugify)
            .filter(|s| !s.is_empty())
            .or_else(|| project_from_path(&e.relative));
        if project
            .as_deref()
            .map(crate::is_windows_reserved_component)
            .unwrap_or(false)
        {
            exclude(
                &mut r,
                &e.relative,
                "project name is reserved on Windows; rename the project before importing",
            );
            continue;
        }
        if (declared_type == "decision"
            || e.relative
                .components()
                .any(|c| c.as_os_str() == "decisions"))
            && project.is_none()
        {
            exclude(
                &mut r,
                &e.relative,
                "decision has no project identity; refusing to downgrade it to a generic reference",
            );
            continue;
        }
        if declared_type == "project-state" && project.is_none() {
            exclude(&mut r, &e.relative, "project state has no project identity");
            continue;
        }
        let kind = classify(&e.relative, &meta, project.is_some());
        let target = destination(&e.relative, &kind, project.as_deref())?;
        let original_body = body.clone();
        let body = if unknown.is_empty() {
            body
        } else {
            format!(
                "{}\n\n> Original frontmatter preserved verbatim:\n>\n{}",
                body,
                raw.lines()
                    .map(|l| format!("> {l}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            )
        };
        let title = meta
            .get("title")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .map(str::to_string)
            .or_else(|| {
                body.lines()
                    .find(|l| l.starts_with("# "))
                    .map(|l| l[2..].trim().into())
            })
            .unwrap_or_else(|| {
                e.relative
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Imported note")
                    .replace('-', " ")
                    .replace('_', " ")
            });
        let now = now_rfc3339()?;
        let status = if kind == "decision" {
            Some(
                meta.get("status")
                    .and_then(Value::as_str)
                    .filter(|s| ["proposed", "accepted", "superseded", "rejected"].contains(s))
                    .unwrap_or("proposed"),
            )
        } else {
            meta.get("status").and_then(Value::as_str)
        };
        let mut normalized = make_metadata(&kind, &title, project.as_deref(), status, None, &now);
        for key in ["created_at", "updated_at"] {
            if let Some(value) = meta.get(key).and_then(Value::as_str) {
                if OffsetDateTime::parse(value, &Rfc3339).is_ok() {
                    normalized[key] = json!(value)
                } else {
                    r.warnings.push(format!(
                        "{}: invalid {key} replaced with import timestamp",
                        e.relative.display()
                    ))
                }
            }
        }
        if let Some(s) = meta.get("source").and_then(Value::as_str) {
            normalized["source"] = json!(s)
        }
        if let Some(id) = meta.get("id").and_then(Value::as_str) {
            if Uuid::parse_str(id).is_ok() {
                normalized["id"] = json!(id)
            }
        }
        if let Some(tags) = meta.get("tags").and_then(Value::as_array) {
            let mut values = Vec::<String>::new();
            for tag in tags.iter().filter_map(Value::as_str) {
                let tag = slugify(tag);
                if !tag.is_empty() && !values.contains(&tag) {
                    values.push(tag)
                }
            }
            if !values.is_empty() {
                normalized["tags"] = json!(values)
            }
        }
        let rendered = render_document(&normalized, &body)?;
        let parsed = parse_frontmatter(&rendered, &target)?;
        let errors = crate::validate_document(&parsed, &target);
        if !errors.is_empty() {
            exclude(
                &mut r,
                &e.relative,
                &format!("normalized frontmatter invalid: {}", errors.join("; ")),
            );
            continue;
        }
        *counts
            .entry(target.to_string_lossy().into_owned())
            .or_default() += 1;
        writes.push(WritePlan {
            source: e.relative.display().to_string(),
            source_path: e.relative.clone(),
            target,
            bytes: rendered.into_bytes(),
            action: "import".into(),
            // Keep the original body separate so preserved source frontmatter
            // is not interpreted as Markdown links during conversion.
            markdown_body: Some(original_body),
            metadata: Some(normalized),
            raw_frontmatter: if unknown.is_empty() { None } else { Some(raw) },
        });
    }
    for e in entries.iter().filter(|e| !e.markdown) {
        if e.bytes.len() as u64 > MAX_ATTACHMENT {
            exclude(&mut r, &e.relative, "attachment exceeds 10 MiB");
            continue;
        }
        if let Some((kind, ext)) = sniff(&e.bytes) {
            let old = e
                .relative
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if old != ext {
                r.warnings.push(format!(
                    "{}: extension mismatch; detected {kind}, stored as .{ext}",
                    e.relative.display()
                ))
            }
            let target = attachment_targets
                .get(&e.relative)
                .cloned()
                .unwrap_or(PathBuf::from("attachments").join(safe_name(&e.relative, Some(ext))?));
            *counts
                .entry(target.to_string_lossy().into_owned())
                .or_default() += 1;
            r.attachment_bytes += e.bytes.len() as u64;
            writes.push(WritePlan {
                source: e.relative.display().to_string(),
                source_path: e.relative.clone(),
                target,
                bytes: e.bytes.clone(),
                action: "import-attachment".into(),
                markdown_body: None,
                metadata: None,
                raw_frontmatter: None,
            });
        } else {
            exclude(
                &mut r,
                &e.relative,
                "not an allowed JPEG, PNG, GIF, WebP, PDF or UTF-8 plain-text attachment",
            )
        }
    }
    let existing_attachment_bytes = attachment_tree_bytes(&root.join("attachments"))?;
    r.attachment_bytes = r.attachment_bytes.saturating_add(existing_attachment_bytes);
    if r.attachment_bytes > WARN_TOTAL {
        r.warnings.push(format!(
            "projected stored attachments total {} bytes exceeds 100 MiB; warning only",
            r.attachment_bytes
        ))
    }
    let planned_states: Vec<String> = writes
        .iter()
        .filter_map(|w| {
            let p = w.target.strip_prefix("projects").ok()?;
            let mut c = p.components();
            let slug = c.next()?.as_os_str().to_str()?.to_string();
            if w.target.file_name().and_then(|n| n.to_str()) == Some("state.md") {
                Some(slug)
            } else {
                None
            }
        })
        .collect();
    let mut keep = Vec::new();
    for w in writes.drain(..) {
        let parts: Vec<_> = w
            .target
            .components()
            .filter_map(|c| match c {
                Component::Normal(v) => v.to_str(),
                _ => None,
            })
            .collect();
        if parts.first() == Some(&"projects") && parts.len() > 1 {
            let slug = parts[1];
            let state_path = root.join("projects").join(slug).join("state.md");
            let state_exists = fs::symlink_metadata(&state_path)
                .map(|m| m.is_file() && !m.file_type().is_symlink())
                .unwrap_or(false)
                || planned_states.iter().any(|p| p == slug);
            if !state_exists {
                exclude(&mut r,Path::new(&w.source),"project note/decision has no corresponding state.md in the source plan or destination instance");
                continue;
            }
        }
        keep.push(w)
    }
    writes = keep;
    counts.clear();
    for w in &writes {
        *counts
            .entry(w.target.to_string_lossy().into_owned())
            .or_default() += 1;
    }
    let collisions: Vec<_> = counts
        .iter()
        .filter(|(_, n)| **n > 1)
        .map(|(p, _)| p.clone())
        .collect();
    for p in &collisions {
        r.warnings.push(format!("destination collision: {p}"))
    }
    let existing: Vec<_> = writes
        .iter()
        .filter(|w| {
            root.join(&w.target).exists() || fs::symlink_metadata(root.join(&w.target)).is_ok()
        })
        .map(|w| w.target.display().to_string())
        .collect();
    for p in &existing {
        r.warnings
            .push(format!("destination exists; never overwritten: {p}"))
    }
    let unsafe_paths: Vec<_> = writes
        .iter()
        .filter_map(|w| {
            check_path(&root, &w.target)
                .err()
                .map(|e| format!("{}: {e}", w.target.display()))
        })
        .collect();
    for p in &unsafe_paths {
        r.warnings
            .push(format!("unsafe destination path; application blocked: {p}"))
    }
    if !collisions.is_empty() || !existing.is_empty() || !unsafe_paths.is_empty() {
        r.blocked = true;
        for w in &writes {
            r.items.push(ImportItem {
                source: w.source.clone(),
                destination: Some(w.target.display().to_string()),
                action: "blocked".into(),
                reason: Some("resolve collision explicitly".into()),
            })
        }
        r.excluded += writes.len();
        return Ok(r);
    }
    let final_link_targets: HashMap<PathBuf, PathBuf> = writes
        .iter()
        .map(|write| (write.source_path.clone(), write.target.clone()))
        .collect();

    for write in writes
        .iter_mut()
        .filter(|write| write.markdown_body.is_some())
    {
        let original_body = write
            .markdown_body
            .as_deref()
            .expect("filtered Markdown write must have a body");
        let (attachments_rewritten, unresolved_markdown) = rewrite_attachment_links(
            original_body,
            &write.source_path,
            &write.target,
            &final_link_targets,
        );
        r.unresolved_links += unresolved_markdown;
        if unresolved_markdown > 0 {
            r.warnings.push(format!(
                "{}: {unresolved_markdown} relative Markdown link(s) unresolved and preserved",
                write.source
            ));
        }

        let (converted, unresolved) = wikilinks(
            &attachments_rewritten,
            &write.source_path,
            &entries,
            &final_link_targets,
        );
        r.unresolved_links += unresolved;
        if unresolved > 0 {
            r.warnings.push(format!(
                "{}: {unresolved} unresolved/ambiguous wikilinks preserved",
                write.source
            ));
        }

        let body = if let Some(raw) = &write.raw_frontmatter {
            format!(
                "{}\n\n> Original frontmatter preserved verbatim:\n>\n{}",
                converted,
                raw.lines()
                    .map(|line| format!("> {line}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            )
        } else {
            converted.clone()
        };
        let metadata = write
            .metadata
            .as_ref()
            .expect("Markdown write must retain normalized metadata");
        write.bytes = render_document(metadata, &body)?.into_bytes();
        if converted != original_body {
            write.action = "convert".into();
        }
    }

    for w in &writes {
        if w.action == "convert" {
            r.converted += 1
        } else {
            r.imported += 1
        }
        r.items.push(ImportItem {
            source: w.source.clone(),
            destination: Some(w.target.display().to_string()),
            action: w.action.clone(),
            reason: None,
        })
    }
    if apply {
        apply_transaction(&root, &writes)?;
        r.applied = true;
        r.warnings
            .push("transaction completed; source was not modified".into())
    }
    Ok(r)
}

fn scan(
    root: &Path,
    dir: &Path,
    depth: usize,
    out: &mut Vec<Entry>,
    report: &mut ImportReport,
    budget: &mut ScanBudget,
) -> Result<(), String> {
    if depth > MAX_SOURCE_DEPTH {
        return Err(format!(
            "import source exceeds the maximum directory depth of {MAX_SOURCE_DEPTH}"
        ));
    }

    let mut children = Vec::new();
    for child in fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let child = child.map_err(|e| format!("{}: {e}", dir.display()))?;
        budget.entries = budget.entries.saturating_add(1);
        if budget.entries > MAX_SOURCE_ENTRIES {
            return Err(format!(
                "import source exceeds the maximum of {MAX_SOURCE_ENTRIES} filesystem entries"
            ));
        }
        children.push(child);
    }
    children.sort_by_key(|entry| entry.file_name());

    for child in children {
        let path = child.path();
        let relative = path
            .strip_prefix(root)
            .map_err(|_| "source path escaped root")?
            .to_path_buf();
        let name = child.file_name();
        if name == ".obsidian" || name == ".git" {
            continue;
        }

        let metadata = fs::symlink_metadata(&path).map_err(|error| error.to_string())?;
        if metadata.file_type().is_symlink() {
            exclude(report, &relative, "symbolic link not followed");
            continue;
        }
        if metadata.is_dir() {
            scan(root, &path, depth + 1, out, report, budget)?;
            continue;
        }
        if !metadata.is_file() {
            continue;
        }
        if name == ".gitkeep" && metadata.len() == 0 {
            continue;
        }

        let markdown = path
            .extension()
            .and_then(|extension| extension.to_str())
            .map(|extension| {
                extension.eq_ignore_ascii_case("md") || extension.eq_ignore_ascii_case("markdown")
            })
            .unwrap_or(false);

        let read_limit = if markdown {
            budget.markdown_files = budget.markdown_files.saturating_add(1);
            if budget.markdown_files > MAX_MARKDOWN_FILES {
                return Err(format!(
                    "import source exceeds the maximum of {MAX_MARKDOWN_FILES} Markdown files"
                ));
            }
            if metadata.len() > MAX_MARKDOWN_BYTES {
                return Err(format!(
                    "{}: Markdown file exceeds the 1 MiB import limit",
                    relative.display()
                ));
            }
            MAX_MARKDOWN_BYTES
        } else {
            if metadata.len() > MAX_ATTACHMENT {
                exclude(report, &relative, "attachment exceeds 10 MiB");
                continue;
            }
            MAX_ATTACHMENT
        };

        let remaining = MAX_TOTAL_READ_BYTES.saturating_sub(budget.bytes_read);
        if metadata.len() > remaining {
            return Err(format!(
                "import source exceeds the total read budget of 256 MiB"
            ));
        }
        let mut options = fs::OpenOptions::new();
        options.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC | libc::O_NONBLOCK);
        }
        let mut file = options
            .open(&path)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        let opened = file.metadata().map_err(|error| {
            format!(
                "{}: cannot inspect opened source file: {error}",
                path.display()
            )
        })?;
        if !opened.is_file() || opened.len() != metadata.len() {
            return Err(format!(
                "{}: source changed during inspection; retry after filesystem activity stops",
                relative.display()
            ));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if opened.dev() != metadata.dev() || opened.ino() != metadata.ino() {
                return Err(format!(
                    "{}: source changed during inspection; retry after filesystem activity stops",
                    relative.display()
                ));
            }
        }
        let mut bytes = Vec::new();
        (&mut file)
            .take(read_limit.min(remaining).saturating_add(1))
            .read_to_end(&mut bytes)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        let after = file.metadata().map_err(|error| {
            format!(
                "{}: cannot recheck opened source file: {error}",
                path.display()
            )
        })?;
        if !after.is_file()
            || after.len() != opened.len()
            || after.modified().ok() != opened.modified().ok()
        {
            return Err(format!(
                "{}: source changed while being read; retry after filesystem activity stops",
                relative.display()
            ));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if after.dev() != opened.dev()
                || after.ino() != opened.ino()
                || after.mtime() != opened.mtime()
                || after.mtime_nsec() != opened.mtime_nsec()
                || after.ctime() != opened.ctime()
                || after.ctime_nsec() != opened.ctime_nsec()
            {
                return Err(format!(
                    "{}: source changed while being read; retry after filesystem activity stops",
                    relative.display()
                ));
            }
        }

        if bytes.len() as u64 > read_limit {
            if markdown {
                return Err(format!(
                    "{}: Markdown file grew beyond the 1 MiB import limit while being read",
                    relative.display()
                ));
            }
            exclude(
                report,
                &relative,
                "attachment grew beyond 10 MiB while being read",
            );
            continue;
        }
        if bytes.len() as u64 > remaining {
            return Err(
                "import source exceeded the total read budget of 256 MiB while being read".into(),
            );
        }
        budget.bytes_read = budget.bytes_read.saturating_add(bytes.len() as u64);
        out.push(Entry {
            relative,
            bytes,
            markdown,
        });
    }
    Ok(())
}
fn exclude(r: &mut ImportReport, p: &Path, reason: &str) {
    r.excluded += 1;
    r.items.push(ImportItem {
        source: p.display().to_string(),
        destination: None,
        action: "exclude".into(),
        reason: Some(reason.into()),
    })
}
fn split_doc(s: &str, p: &Path) -> Result<(Value, String, String), String> {
    if !s.starts_with("---\n") && !s.starts_with("---\r\n") {
        return Ok((json!({}), s.into(), String::new()));
    }
    let parsed = parse_frontmatter(s, p)?;
    let first = s.find('\n').ok_or("frontmatter missing")?;
    let mut cursor = first + 1;
    let mut end = None;
    while cursor <= s.len() {
        let line_end = s[cursor..]
            .find('\n')
            .map(|i| cursor + i)
            .unwrap_or(s.len());
        let line = s[cursor..line_end].trim_end_matches('\r');
        if line == "---" {
            end = Some(cursor);
            break;
        }
        if line_end == s.len() {
            break;
        }
        cursor = line_end + 1
    }
    let end = end.ok_or("frontmatter closing delimiter missing")?;
    Ok((parsed.metadata, parsed.body, s[first + 1..end].into()))
}
fn project_from_path(p: &Path) -> Option<String> {
    let v: Vec<_> = p
        .components()
        .filter_map(|c| match c {
            Component::Normal(x) => x.to_str(),
            _ => None,
        })
        .collect();
    if v.first() == Some(&"projects") && v.len() > 1 {
        let s = slugify(v[1]);
        if !s.is_empty() {
            return Some(s);
        }
    }
    None
}
fn classify(p: &Path, m: &Value, project: bool) -> String {
    let v: Vec<_> = p
        .components()
        .filter_map(|c| match c {
            Component::Normal(x) => x.to_str(),
            _ => None,
        })
        .collect();
    let declared = m
        .get("type")
        .or_else(|| m.get("kind"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let kind = if declared == "capture" || v.first() == Some(&"inbox") {
        "capture"
    } else if (declared == "project-state" || v.last() == Some(&"state.md")) && project {
        "project-state"
    } else if (declared == "decision" || v.iter().any(|x| *x == "decisions")) && project {
        "decision"
    } else if ["map", "runbook", "postmortem"].contains(&declared) {
        declared
    } else if project {
        "project-note"
    } else {
        "reference"
    };
    kind.to_string()
}
fn safe_name(p: &Path, ext: Option<&str>) -> Result<PathBuf, String> {
    let v: Vec<_> = p
        .components()
        .filter_map(|c| match c {
            Component::Normal(x) => x.to_str(),
            _ => None,
        })
        .collect();
    if v.is_empty() {
        return Err("empty source path".into());
    }
    let mut out = PathBuf::new();
    for (i, x) in v.iter().enumerate() {
        if i + 1 == v.len() {
            let stem = Path::new(x)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("imported");
            let slug = if slugify(stem).is_empty() {
                "imported".into()
            } else {
                slugify(stem)
            };
            let slug = if crate::is_windows_reserved_component(&slug) {
                format!("file-{slug}")
            } else {
                slug
            };
            let e = ext
                .or_else(|| Path::new(x).extension().and_then(|s| s.to_str()))
                .unwrap_or("dat")
                .to_ascii_lowercase();
            out.push(format!("{slug}.{e}"))
        } else {
            let slug = slugify(x);
            if !slug.is_empty() {
                if crate::is_windows_reserved_component(&slug) {
                    out.push(format!("folder-{slug}"));
                } else {
                    out.push(slug);
                }
            }
        }
    }
    Ok(out)
}
fn destination(p: &Path, k: &str, project: Option<&str>) -> Result<PathBuf, String> {
    let name = safe_name(p, Some("md"))?;
    let file = name.file_name().ok_or("filename missing")?;
    Ok(match k {
        "capture" => PathBuf::from("inbox").join(file),
        "project-state" => PathBuf::from("projects")
            .join(project.ok_or("state project missing")?)
            .join("state.md"),
        "decision" => PathBuf::from("projects")
            .join(project.ok_or("decision project missing")?)
            .join("decisions")
            .join(file),
        "project-note" | "runbook" | "postmortem" if project.is_some() => PathBuf::from("projects")
            .join(project.unwrap())
            .join("notes")
            .join(file),
        "map" => PathBuf::from("reference/maps").join(file),
        _ => PathBuf::from("reference").join(file),
    })
}
fn wikilinks(
    body: &str,
    current: &Path,
    entries: &[Entry],
    targets: &HashMap<PathBuf, PathBuf>,
) -> (String, usize) {
    transform_outside_code(body, |text| {
        wikilinks_plain(text, current, entries, targets)
    })
}

fn wikilinks_plain(
    body: &str,
    current: &Path,
    entries: &[Entry],
    targets: &HashMap<PathBuf, PathBuf>,
) -> (String, usize) {
    let mut out = String::new();
    let mut at = 0;
    let mut unresolved = 0;
    while let Some(i) = body[at..].find("[[") {
        let start = at + i;
        out.push_str(&body[at..start]);
        let Some(j) = body[start + 2..].find("]]") else {
            out.push_str(&body[start..]);
            return (out, unresolved);
        };
        let end = start + 2 + j;
        if start > 0 && body[..start].ends_with('!') {
            unresolved += 1;
            out.push_str(&body[start..end + 2]);
            at = end + 2;
            continue;
        }
        let mut alias = body[start + 2..end].splitn(2, '|');
        let raw = alias.next().unwrap_or("").trim();
        let label = alias.next().map(str::trim);
        let mut frag = raw.splitn(2, '#');
        let name = frag.next().unwrap_or("").trim();
        let heading = frag.next();
        let found = resolve(name, current, entries, targets);
        if let (Some(dest), Some(current_dest)) = (found, targets.get(current)) {
            let mut link = relative_link(current_dest, &dest);
            if let Some(h) = heading {
                link.push('#');
                link.push_str(&slugify(h))
            }
            out.push('[');
            out.push_str(label.unwrap_or_else(|| {
                Path::new(name)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("note")
            }));
            out.push_str("](");
            out.push_str(&link);
            out.push(')')
        } else {
            unresolved += 1;
            out.push_str(&body[start..end + 2])
        }
        at = end + 2
    }
    out.push_str(&body[at..]);
    (out, unresolved)
}
fn resolve(
    n: &str,
    current: &Path,
    entries: &[Entry],
    targets: &HashMap<PathBuf, PathBuf>,
) -> Option<PathBuf> {
    let mut found = Vec::new();
    for e in entries.iter().filter(|e| e.markdown) {
        let rel = e.relative.to_string_lossy().replace('\\', "/");
        let stem = e
            .relative
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("");
        if rel == n || rel == format!("{n}.md") || stem.eq_ignore_ascii_case(n) {
            if let Some(t) = targets.get(&e.relative) {
                found.push(t.clone())
            }
        }
    }
    if found.len() == 1 {
        found.pop()
    } else {
        let candidate = current
            .parent()
            .unwrap_or(Path::new(""))
            .join(format!("{n}.md"));
        let exact: Vec<_> = entries
            .iter()
            .filter(|e| e.markdown && e.relative == candidate)
            .filter_map(|e| targets.get(&e.relative).cloned())
            .collect();
        if exact.len() == 1 {
            exact.into_iter().next()
        } else {
            None
        }
    }
}
fn relative_link(from: &Path, to: &Path) -> String {
    let a: Vec<_> = from
        .parent()
        .unwrap_or(Path::new(""))
        .components()
        .filter_map(|c| match c {
            Component::Normal(v) => v.to_str(),
            _ => None,
        })
        .collect();
    let b: Vec<_> = to
        .components()
        .filter_map(|c| match c {
            Component::Normal(v) => v.to_str(),
            _ => None,
        })
        .collect();
    let mut n = 0;
    while n < a.len() && n < b.len() && a[n] == b[n] {
        n += 1
    }
    let mut p = vec![".."; a.len() - n];
    p.extend(b[n..].iter().copied());
    p.join("/")
}

fn normalize_source_link(current: &Path, raw: &str) -> Option<PathBuf> {
    let mut parts: Vec<std::ffi::OsString> = current
        .parent()
        .unwrap_or(Path::new(""))
        .components()
        .filter_map(|c| match c {
            Component::Normal(v) => Some(v.to_os_string()),
            _ => None,
        })
        .collect();
    for c in Path::new(raw).components() {
        match c {
            Component::Normal(v) => parts.push(v.to_os_string()),
            Component::CurDir => {}
            Component::ParentDir => {
                parts.pop()?;
            }
            _ => return None,
        }
    }
    Some(parts.iter().collect())
}
fn rewrite_attachment_links(
    body: &str,
    current_source: &Path,
    current_target: &Path,
    map: &HashMap<PathBuf, PathBuf>,
) -> (String, usize) {
    transform_outside_code(body, |text| {
        rewrite_attachment_links_plain(text, current_source, current_target, map)
    })
}

fn rewrite_attachment_links_plain(
    body: &str,
    current_source: &Path,
    current_target: &Path,
    map: &HashMap<PathBuf, PathBuf>,
) -> (String, usize) {
    let (markdown_rewritten, mut unresolved) =
        rewrite_markdown_attachment_links_plain(body, current_source, current_target, map);
    let body = markdown_rewritten.as_str();
    let mut text = String::new();
    let mut at = 0;
    while let Some(i) = body[at..].find("![[") {
        let start = at + i;
        text.push_str(&body[at..start]);
        let Some(j) = body[start + 3..].find("]]") else {
            text.push_str(&body[start..]);
            return (text, unresolved);
        };
        let end = start + 3 + j;
        let mut split = body[start + 3..end].splitn(2, '|');
        let raw = split.next().unwrap_or("").trim();
        let label = split.next().map(str::trim);
        let mut no_heading = raw.split('#');
        let path = no_heading.next().unwrap_or("").trim();
        let found = normalize_source_link(current_source, path).and_then(|p| map.get(&p).cloned());
        if let Some(destination) = found {
            let link = relative_link(current_target, &destination);
            let image = destination
                .extension()
                .and_then(|s| s.to_str())
                .map(|s| ["jpg", "png", "gif", "webp"].contains(&s))
                .unwrap_or(false);
            text.push_str(if image { "![" } else { "[" });
            text.push_str(label.unwrap_or_else(|| {
                destination
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("attachment")
            }));
            text.push_str("](");
            text.push_str(&link);
            text.push(')')
        } else {
            unresolved += 1;
            text.push_str(&body[start..end + 2])
        }
        at = end + 2;
    }
    text.push_str(&body[at..]);
    (text, unresolved)
}
fn rewrite_markdown_attachment_links_plain(
    body: &str,
    current_source: &Path,
    current_target: &Path,
    map: &HashMap<PathBuf, PathBuf>,
) -> (String, usize) {
    let (inline, inline_unresolved) =
        rewrite_markdown_inline_attachment_links_plain(body, current_source, current_target, map);
    let (references, reference_unresolved) =
        rewrite_markdown_reference_definitions(&inline, current_source, current_target, map);
    (references, inline_unresolved + reference_unresolved)
}

fn rewrite_markdown_inline_attachment_links_plain(
    body: &str,
    current_source: &Path,
    current_target: &Path,
    map: &HashMap<PathBuf, PathBuf>,
) -> (String, usize) {
    let mut out = String::new();
    let mut at = 0;
    let mut unresolved = 0;
    while let Some(i) = body[at..].find("](") {
        let start = at + i;
        out.push_str(&body[at..start + 2]);
        let Some(j) = body[start + 2..].find(')') else {
            out.push_str(&body[start + 2..]);
            return (out, unresolved);
        };
        let end = start + 2 + j;
        let inside = &body[start + 2..end];
        let trimmed = inside.trim_start();
        let (raw, suffix, angle_wrapped) = if let Some(after_open) = trimmed.strip_prefix('<') {
            if let Some(close) = after_open.find('>') {
                (
                    &trimmed[..close + 2],
                    after_open[close + 1..].trim_start(),
                    true,
                )
            } else {
                let mut pieces = inside.splitn(2, char::is_whitespace);
                (
                    pieces.next().unwrap_or(""),
                    pieces.next().unwrap_or(""),
                    false,
                )
            }
        } else {
            let mut pieces = inside.splitn(2, char::is_whitespace);
            (
                pieces.next().unwrap_or(""),
                pieces.next().unwrap_or(""),
                false,
            )
        };
        let clean = if angle_wrapped {
            raw.strip_prefix('<')
                .and_then(|value| value.strip_suffix('>'))
                .unwrap_or(raw)
        } else {
            raw
        };
        if clean.is_empty()
            || clean.starts_with('#')
            || clean.starts_with('/')
            || clean.contains("://")
            || clean.starts_with("mailto:")
        {
            out.push_str(inside)
        } else {
            let path_end = clean.find(|c| c == '?' || c == '#').unwrap_or(clean.len());
            let file = &clean[..path_end];
            let suffix_url = &clean[path_end..];
            let found =
                normalize_source_link(current_source, file).and_then(|p| map.get(&p).cloned());
            if let Some(destination) = found {
                if angle_wrapped {
                    out.push('<');
                }
                out.push_str(&relative_link(current_target, &destination));
                out.push_str(suffix_url);
                if angle_wrapped {
                    out.push('>');
                }
                if !suffix.is_empty() {
                    out.push(' ');
                    out.push_str(suffix)
                }
            } else {
                unresolved += 1;
                out.push_str(inside)
            }
        }
        out.push(')');
        at = end + 1;
    }
    out.push_str(&body[at..]);
    (out, unresolved)
}

fn rewrite_markdown_reference_definitions(
    body: &str,
    current_source: &Path,
    current_target: &Path,
    map: &HashMap<PathBuf, PathBuf>,
) -> (String, usize) {
    let mut output = String::with_capacity(body.len());
    let mut unresolved = 0;

    for line in body.split_inclusive('\n') {
        let content = line.strip_suffix('\n').unwrap_or(line);
        let indentation = content.bytes().take_while(|byte| *byte == b' ').count();
        let candidate = content.get(indentation..).unwrap_or("");
        let parsed = if indentation <= 3 && candidate.starts_with('[') {
            candidate.find("]:").and_then(|close| {
                let label = &candidate[1..close];
                let after_colon = &candidate[close + 2..];
                if label.trim().is_empty()
                    || !after_colon
                        .chars()
                        .next()
                        .map(char::is_whitespace)
                        .unwrap_or(false)
                {
                    return None;
                }
                let leading = after_colon.len() - after_colon.trim_start().len();
                let destination_and_title = &after_colon[leading..];
                let (destination, suffix, angle_wrapped) =
                    if let Some(after_open) = destination_and_title.strip_prefix('<') {
                        let end = after_open.find('>')?;
                        (&after_open[..end], &after_open[end + 1..], true)
                    } else {
                        let end = destination_and_title
                            .find(char::is_whitespace)
                            .unwrap_or(destination_and_title.len());
                        (
                            &destination_and_title[..end],
                            &destination_and_title[end..],
                            false,
                        )
                    };
                Some((
                    indentation + close + 2 + leading,
                    destination,
                    suffix,
                    angle_wrapped,
                ))
            })
        } else {
            None
        };

        if let Some((destination_start, destination, suffix, angle_wrapped)) = parsed {
            let path_end = destination
                .find(|character| character == '?' || character == '#')
                .unwrap_or(destination.len());
            let file = &destination[..path_end];
            let suffix_url = &destination[path_end..];
            if file.is_empty()
                || file.starts_with('#')
                || file.starts_with('/')
                || file.contains("://")
                || file.starts_with("mailto:")
            {
                output.push_str(line);
                continue;
            }

            let found = normalize_source_link(current_source, file)
                .and_then(|path| map.get(&path).cloned());
            if let Some(target) = found {
                let mut rewritten = String::new();
                rewritten.push_str(&content[..destination_start]);
                if angle_wrapped {
                    rewritten.push('<');
                }
                rewritten.push_str(&relative_link(current_target, &target));
                rewritten.push_str(suffix_url);
                if angle_wrapped {
                    rewritten.push('>');
                }
                rewritten.push_str(suffix);
                if line.ends_with('\n') {
                    rewritten.push('\n');
                }
                output.push_str(&rewritten);
            } else {
                unresolved += 1;
                output.push_str(line);
            }
        } else {
            output.push_str(line);
        }
    }

    (output, unresolved)
}

pub(crate) fn markdown_outside_code_ranges(body: &str) -> Vec<std::ops::Range<usize>> {
    let bytes = body.as_bytes();
    let mut ranges = Vec::new();
    let mut segment_start = 0;
    let mut cursor = 0;

    while cursor < bytes.len() {
        if cursor == 0 || bytes[cursor - 1] == b'\n' {
            if let Some((marker, length, line_end)) = markdown_fence(&body[cursor..]) {
                if segment_start < cursor {
                    ranges.push(segment_start..cursor);
                }
                let mut fence_end = cursor + line_end;
                let mut search = fence_end;
                let mut closed = false;
                while search < bytes.len() {
                    let next_line = search;
                    let relative_end = body[next_line..]
                        .find('\n')
                        .map(|n| n + 1)
                        .unwrap_or(bytes.len() - next_line);
                    let line = &body[next_line..next_line + relative_end];
                    if markdown_fence_close(line, marker, length) {
                        fence_end = next_line + relative_end;
                        closed = true;
                        break;
                    }
                    search = next_line + relative_end;
                    fence_end = search;
                }
                if !closed {
                    fence_end = bytes.len();
                }
                cursor = fence_end;
                segment_start = cursor;
                continue;
            }
        }

        if bytes[cursor] == b'`' {
            let run = byte_run(bytes, cursor, b'`');
            if let Some(end) = find_matching_backtick_run(bytes, cursor + run, run) {
                if segment_start < cursor {
                    ranges.push(segment_start..cursor);
                }
                cursor = end;
                segment_start = cursor;
                continue;
            }
            cursor += run;
        } else {
            cursor += 1;
        }
    }

    if segment_start < bytes.len() {
        ranges.push(segment_start..bytes.len());
    }
    ranges
}

fn transform_outside_code<F>(body: &str, mut transform: F) -> (String, usize)
where
    F: FnMut(&str) -> (String, usize),
{
    let mut output = String::with_capacity(body.len());
    let mut unresolved = 0;
    let mut cursor = 0;

    for range in markdown_outside_code_ranges(body) {
        output.push_str(&body[cursor..range.start]);
        let (converted, count) = transform(&body[range.clone()]);
        output.push_str(&converted);
        unresolved += count;
        cursor = range.end;
    }

    output.push_str(&body[cursor..]);
    (output, unresolved)
}
fn byte_run(bytes: &[u8], start: usize, byte: u8) -> usize {
    let mut end = start;
    while end < bytes.len() && bytes[end] == byte {
        end += 1;
    }
    end - start
}

fn find_matching_backtick_run(bytes: &[u8], mut cursor: usize, run: usize) -> Option<usize> {
    while cursor < bytes.len() {
        if bytes[cursor] == b'`' {
            let found = byte_run(bytes, cursor, b'`');
            if found == run {
                return Some(cursor + found);
            }
            cursor += found;
        } else {
            cursor += 1;
        }
    }
    None
}

fn markdown_fence(line: &str) -> Option<(u8, usize, usize)> {
    let bytes = line.as_bytes();
    let mut cursor = 0;
    while cursor < bytes.len() && bytes[cursor] == b' ' && cursor < 3 {
        cursor += 1;
    }
    if cursor < bytes.len() && bytes[cursor] == b' ' {
        return None;
    }
    let marker = *bytes.get(cursor)?;
    if marker != b'`' && marker != b'~' {
        return None;
    }
    let run = byte_run(bytes, cursor, marker);
    if run < 3 {
        return None;
    }
    let line_end = line.find('\n').map(|n| n + 1).unwrap_or(line.len());
    Some((marker, run, line_end))
}

fn markdown_fence_close(line: &str, marker: u8, minimum: usize) -> bool {
    let bytes = line.as_bytes();
    let mut cursor = 0;
    while cursor < bytes.len() && bytes[cursor] == b' ' && cursor < 3 {
        cursor += 1;
    }
    if cursor < bytes.len() && bytes[cursor] == b' ' {
        return false;
    }
    if bytes.get(cursor).copied() != Some(marker) {
        return false;
    }
    let run = byte_run(bytes, cursor, marker);
    if run < minimum {
        return false;
    }
    bytes[cursor + run..]
        .iter()
        .all(|byte| matches!(byte, b' ' | b'\t' | b'\r' | b'\n'))
}
fn attachment_tree_bytes(root: &Path) -> Result<u64, String> {
    let meta = match fs::symlink_metadata(root) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(0),
        Err(e) => return Err(e.to_string()),
    };
    if meta.file_type().is_symlink() {
        return Err(format!(
            "{}: attachments directory must not be a symlink",
            root.display()
        ));
    }
    if !meta.is_dir() {
        return Err(format!(
            "{}: attachments path is not a directory",
            root.display()
        ));
    }
    let mut total = 0u64;
    let mut entries = 0usize;
    let mut stack = vec![(root.to_path_buf(), 0usize)];
    while let Some((dir, depth)) = stack.pop() {
        if depth > MAX_EXISTING_ATTACHMENT_DEPTH {
            return Err(format!(
                "{}: existing attachments tree exceeds the {MAX_EXISTING_ATTACHMENT_DEPTH}-level depth limit",
                root.display()
            ));
        }
        for entry in fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))? {
            let entry = entry.map_err(|e| e.to_string())?;
            entries = entries.saturating_add(1);
            if entries > MAX_EXISTING_ATTACHMENT_ENTRIES {
                return Err(format!(
                    "{}: existing attachments tree exceeds the {MAX_EXISTING_ATTACHMENT_ENTRIES}-entry inspection limit",
                    root.display()
                ));
            }
            let path = entry.path();
            let m = fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
            if m.file_type().is_symlink() {
                continue;
            }
            if m.is_dir() {
                stack.push((path, depth + 1));
            } else if m.is_file() {
                total = total.saturating_add(m.len());
            }
        }
    }
    Ok(total)
}
fn sniff(bytes: &[u8]) -> Option<(&'static str, &'static str)> {
    crate::attachment::sniff(bytes)
}
pub fn pending_import_journals(root: &Path) -> Result<Vec<PathBuf>, String> {
    let root = root.canonicalize().map_err(|error| {
        format!(
            "{}: cannot resolve instance for pending import scan: {error}",
            root.display()
        )
    })?;
    crate::load_marker(&root)?;
    let tmp = root.join(".engcrate/tmp");
    let metadata = match fs::symlink_metadata(&tmp) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(format!(
                "{}: cannot inspect temporary directory: {error}",
                tmp.display()
            ))
        }
    };
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err(format!(
            "{}: import temporary path must be a real directory",
            tmp.display()
        ));
    }

    let mut pending = Vec::new();
    let mut entries = 0usize;
    for entry in fs::read_dir(&tmp).map_err(|error| {
        format!(
            "{}: cannot scan import temporary directory: {error}",
            tmp.display()
        )
    })? {
        let entry = entry.map_err(|error| error.to_string())?;
        entries += 1;
        if entries > MAX_SOURCE_ENTRIES {
            return Err(format!(
                "{}: temporary directory exceeds the {MAX_SOURCE_ENTRIES}-entry inspection limit",
                tmp.display()
            ));
        }
        let stage = entry.path();
        let stage_metadata = fs::symlink_metadata(&stage).map_err(|error| {
            format!("{}: cannot inspect staging entry: {error}", stage.display())
        })?;
        if stage_metadata.file_type().is_symlink() {
            return Err(format!(
                "{}: symlink in import temporary directory",
                stage.display()
            ));
        }
        if !stage_metadata.is_dir() {
            continue;
        }
        let journal = stage.join("journal.json");
        match fs::symlink_metadata(&journal) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(format!(
                    "{}: cannot inspect import journal: {error}",
                    journal.display()
                ));
            }
            Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => {
                return Err(format!(
                    "{}: pending import journal is not a regular file",
                    journal.display()
                ));
            }
            Ok(_) => pending.push(
                journal
                    .strip_prefix(&root)
                    .map_err(|error| error.to_string())?
                    .to_path_buf(),
            ),
        }
    }
    pending.sort();
    Ok(pending)
}

pub fn ensure_no_pending_import(root: &Path, operation: &str) -> Result<(), String> {
    let pending = pending_import_journals(root)?;
    if pending.is_empty() {
        return Ok(());
    }
    let journals = pending
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>()
        .join(", ");
    Err(format!(
        "{operation} blocked because import recovery is pending ({journals}); complete recovery with engcrate import recover <JOURNAL> before continuing"
    ))
}

fn apply_transaction(root: &Path, writes: &[WritePlan]) -> Result<(), String> {
    ensure_no_pending_import(root, "import apply")?;
    let tmp_rel = Path::new(".engcrate/tmp");
    check_path(root, tmp_rel)?;
    let tmp = root.join(tmp_rel);
    crate::create_dir_all_durable(&tmp)?;
    check_path(root, tmp_rel)?;
    let stage = tmp.join(format!("import-{}", Uuid::new_v4()));
    fs::create_dir(&stage).map_err(|e| e.to_string())?;
    crate::sync_directory(&tmp)?;

    let mut journal = Journal {
        version: 2,
        stage_dir: stage
            .strip_prefix(root)
            .unwrap_or(&stage)
            .to_string_lossy()
            .into(),
        writes: Vec::new(),
        installed: Vec::new(),
    };

    for (index, write) in writes.iter().enumerate() {
        let staged = format!("payload-{index:06}");
        let staged_path = stage.join(&staged);
        let staged_result = (|| -> std::io::Result<()> {
            let mut file = fs::File::create(&staged_path)?;
            file.write_all(&write.bytes)?;
            file.sync_all()?;
            Ok(())
        })();
        if let Err(error) = staged_result {
            let cleanup = fs::remove_dir_all(&stage);
            let _ = crate::sync_directory(&tmp);
            return Err(match cleanup {
                Ok(()) => format!("could not stage {}: {error}", write.source),
                Err(cleanup_error) => format!(
                    "could not stage {}: {error}; staging cleanup failed: {cleanup_error}",
                    write.source
                ),
            });
        }
        journal.writes.push(JournalWrite::new(
            write.target.to_string_lossy().into_owned(),
            staged,
            &write.bytes,
        ));
    }

    crate::sync_directory(&stage)?;
    let journal_path = stage.join("journal.json");
    if let Err(error) = save_journal(&journal_path, &journal) {
        let cleanup = fs::remove_dir_all(&stage);
        let _ = crate::sync_directory(&tmp);
        return Err(match cleanup {
            Ok(()) => format!("could not create import journal: {error}"),
            Err(cleanup_error) => format!(
                "could not create import journal: {error}; staging cleanup failed: {cleanup_error}"
            ),
        });
    }

    for write in writes {
        let install = (|| -> Result<(), String> {
            check_path(root, &write.target)?;
            let target = root.join(&write.target);
            let parent = target.parent().ok_or("target parent missing")?;
            crate::create_dir_all_durable(parent)?;
            check_path(root, write.target.parent().unwrap_or(Path::new("")))?;
            atomic_write(&target, &write.bytes, false)
        })();

        if let Err(error) = install {
            if error.contains("file was published but its parent directory could not be synced:") {
                journal
                    .installed
                    .push(write.target.to_string_lossy().into());
                let _ = save_journal(&journal_path, &journal);
            }
            let rollback_result = rollback(root, &stage, &journal);
            return Err(format!(
                "import failed: {error}; rollback: {rollback_result:?}"
            ));
        }

        journal
            .installed
            .push(write.target.to_string_lossy().into());
        if let Err(error) = save_journal(&journal_path, &journal) {
            let rollback_result = rollback(root, &stage, &journal);
            return Err(format!(
                "journal update failed: {error}; rollback: {rollback_result:?}"
            ));
        }
    }

    for write in writes {
        let target = root.join(&write.target);
        if let Err(error) = check_path(root, &write.target) {
            let rollback_result = rollback(root, &stage, &journal);
            return Err(format!(
                "post-write verification path check failed: {error}; rollback: {rollback_result:?}"
            ));
        }
        match fs::read(&target) {
            Ok(actual) if actual == write.bytes => {}
            _ => {
                let rollback_result = rollback(root, &stage, &journal);
                return Err(format!(
                    "post-write verification failed for {}; rollback: {rollback_result:?}",
                    target.display()
                ));
            }
        }
    }

    fs::remove_dir_all(&stage)
        .map_err(|e| format!("import applied but staging cleanup failed: {e}"))?;
    crate::sync_directory(&tmp)
        .map_err(|error| format!("import applied but staging cleanup was not synced: {error}"))?;
    Ok(())
}
fn save_journal(p: &Path, j: &Journal) -> Result<(), String> {
    atomic_write(
        p,
        &serde_json::to_vec_pretty(j).map_err(|e| e.to_string())?,
        true,
    )
}
fn check_path(root: &Path, rel: &Path) -> Result<(), String> {
    if rel.components().any(|c| !matches!(c, Component::Normal(_))) {
        return Err("destination traversal rejected".into());
    }
    let mut p = root.to_path_buf();
    for c in rel.components() {
        p.push(c.as_os_str());
        if let Ok(m) = fs::symlink_metadata(&p) {
            if m.file_type().is_symlink() {
                return Err(format!("{}: symlink in destination path", p.display()));
            }
        }
    }
    Ok(())
}
fn rollback(root: &Path, stage: &Path, journal: &Journal) -> Result<(), String> {
    let mut errors = Vec::new();
    let mut bytes_read = 0u64;

    for relative in journal.installed.iter().rev() {
        let destination = Path::new(relative);
        if let Err(error) = check_path(root, destination) {
            errors.push(format!("{relative}: {error}"));
            continue;
        }

        let Some(write) = journal
            .writes
            .iter()
            .find(|write| write.destination == *relative)
        else {
            errors.push(format!(
                "{relative}: installed path is absent from the journal plan"
            ));
            continue;
        };

        let staged = stage.join(&write.staged);
        match fs::symlink_metadata(&staged) {
            Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => {}
            Ok(_) => {
                errors.push(format!(
                    "{}: staged payload is not a regular file",
                    staged.display()
                ));
                continue;
            }
            Err(error) => {
                errors.push(format!(
                    "{}: staged payload unavailable: {error}",
                    staged.display()
                ));
                continue;
            }
        }

        let expected = match read_regular_file_limited(&staged, MAX_ATTACHMENT, "staged payload") {
            Ok(bytes) if write.matches(&bytes) => {
                if let Err(error) =
                    charge_read_budget(&mut bytes_read, bytes.len() as u64, "import rollback")
                {
                    errors.push(error);
                    break;
                }
                bytes
            }
            Ok(_) => {
                errors.push(format!(
                    "{}: staged payload hash or size mismatch",
                    staged.display()
                ));
                continue;
            }
            Err(error) => {
                errors.push(error);
                continue;
            }
        };
        let target = root.join(destination);
        let actual = match read_regular_file_limited(&target, write.size, "rollback destination") {
            Ok(actual) => {
                if let Err(error) =
                    charge_read_budget(&mut bytes_read, actual.len() as u64, "import rollback")
                {
                    errors.push(error);
                    break;
                }
                Some(actual)
            }
            Err(_) if !target.exists() => None,
            Err(error) => {
                errors.push(format!("{}: {error}", target.display()));
                continue;
            }
        };
        match actual {
            None => {}
            Some(actual) if actual == expected => {
                if let Err(error) = fs::remove_file(&target) {
                    errors.push(format!("{}: {error}", target.display()));
                } else if let Some(parent) = target.parent() {
                    if let Err(error) = crate::sync_directory(parent) {
                        errors.push(format!("{}: {error}", parent.display()));
                    }
                }
            }
            Some(_) => errors.push(format!("{} changed; left untouched", target.display())),
        }
    }

    if errors.is_empty() {
        fs::remove_dir_all(stage).map_err(|e| e.to_string())?;
        let parent = stage
            .parent()
            .ok_or_else(|| "staging directory has no parent".to_string())?;
        crate::sync_directory(parent)
    } else {
        Err(errors.join("; "))
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecoveryReport {
    pub installed: usize,
    pub already_present: usize,
}

pub fn recover_import(root: &Path, journal_path: &Path) -> Result<RecoveryReport, String> {
    recover_import_with_hook(root, journal_path, |_| Ok(()))
}

fn recover_import_with_hook<F>(
    root: &Path,
    journal_path: &Path,
    mut after_install: F,
) -> Result<RecoveryReport, String>
where
    F: FnMut(usize) -> Result<(), String>,
{
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    crate::load_marker(&root)?;

    let requested = if journal_path.is_absolute() {
        journal_path.to_path_buf()
    } else {
        root.join(journal_path)
    };
    let requested_metadata = fs::symlink_metadata(&requested).map_err(|e| e.to_string())?;
    if requested_metadata.file_type().is_symlink() || !requested_metadata.is_file() {
        return Err("journal must be a regular file, not a symlink".into());
    }
    let requested = requested.canonicalize().map_err(|e| e.to_string())?;
    let journal_bytes = read_regular_file_limited(&requested, MAX_JOURNAL_BYTES, "import journal")?;
    let journal: Journal = serde_json::from_slice(&journal_bytes).map_err(|e| e.to_string())?;
    if journal.version != 2 {
        return Err("unsupported journal version".into());
    }

    let stage_relative = Path::new(&journal.stage_dir);
    let stage_components: Vec<_> = stage_relative.components().collect();
    if stage_components.len() != 3
        || !stage_relative.starts_with(Path::new(".engcrate/tmp"))
        || stage_components
            .iter()
            .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err("journal staging path must be a direct child of .engcrate/tmp".into());
    }
    check_path(&root, stage_relative)?;
    let stage = root.join(stage_relative);
    let stage_metadata = fs::symlink_metadata(&stage).map_err(|e| e.to_string())?;
    if stage_metadata.file_type().is_symlink() || !stage_metadata.is_dir() {
        return Err("journal staging directory is not a regular in-instance directory".into());
    }

    let journal_relative = stage_relative.join("journal.json");
    check_path(&root, &journal_relative)?;
    let expected_journal = root
        .join(&journal_relative)
        .canonicalize()
        .map_err(|e| e.to_string())?;
    if requested != expected_journal {
        return Err("journal must be journal.json inside its own staging directory".into());
    }

    if journal.writes.len() > MAX_SOURCE_ENTRIES {
        return Err(format!(
            "import journal exceeds the {MAX_SOURCE_ENTRIES}-write limit; no recovery performed"
        ));
    }
    let mut destinations = std::collections::HashSet::new();
    let mut staged_names = std::collections::HashSet::new();
    for write in &journal.writes {
        if write.size > MAX_ATTACHMENT
            || write.sha256.len() != 64
            || !write.sha256.bytes().all(|byte| byte.is_ascii_hexdigit())
        {
            return Err(format!(
                "{}: invalid payload size or SHA-256 metadata; no recovery performed",
                write.staged
            ));
        }
        let destination = Path::new(&write.destination);
        let components: Vec<_> = destination.components().collect();
        let valid_root = components
            .first()
            .map(|component| match component {
                Component::Normal(name) => ["inbox", "projects", "reference", "attachments"]
                    .contains(&name.to_str().unwrap_or("")),
                _ => false,
            })
            .unwrap_or(false);
        if !valid_root
            || components.len() < 2
            || components
                .iter()
                .any(|component| !matches!(component, Component::Normal(_)))
        {
            return Err(format!(
                "unsafe journal destination '{}'; no recovery performed",
                write.destination
            ));
        }
        if !destinations.insert(write.destination.as_str()) {
            return Err("duplicate destination in import journal; no recovery performed".into());
        }

        let staged = Path::new(&write.staged);
        if staged.components().count() != 1
            || !staged
                .components()
                .all(|component| matches!(component, Component::Normal(_)))
            || !staged_names.insert(write.staged.as_str())
        {
            return Err("invalid or duplicate staged payload path; no recovery performed".into());
        }
    }

    let mut installed = std::collections::HashSet::new();
    for destination in &journal.installed {
        if !destinations.contains(destination.as_str()) || !installed.insert(destination.as_str()) {
            return Err(
                "journal installed list contains an unknown or duplicate destination; no recovery performed"
                    .into(),
            );
        }
    }

    // Reconcile the complete durable plan. A process can stop after publishing a
    // destination but before recording it in `installed`; rolling back only the
    // recorded subset would leave a partially applied import. Preflight every
    // destination before publishing any missing payload during recovery.
    let mut pending_installs = Vec::new();
    let mut recovery_read_bytes = 0u64;
    for write in &journal.writes {
        let staged_path = stage.join(&write.staged);
        let destination = Path::new(&write.destination);
        check_path(&root, destination)?;

        let target = root.join(destination);
        let staged_result = match fs::symlink_metadata(&staged_path) {
            Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => {
                let bytes =
                    read_regular_file_limited(&staged_path, MAX_ATTACHMENT, "staged payload")?;
                charge_read_budget(
                    &mut recovery_read_bytes,
                    bytes.len() as u64,
                    "recovery preflight",
                )?;
                if !write.matches(&bytes) {
                    return Err(format!(
                        "{}: staged payload size or SHA-256 mismatch; no recovery performed",
                        staged_path.display()
                    ));
                }
                Some(bytes)
            }
            Ok(_) => {
                return Err(format!(
                    "{}: staged payload must be a regular file; no recovery performed",
                    staged_path.display()
                ));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => {
                return Err(format!(
                    "{}: staged payload cannot be inspected: {error}; no recovery performed",
                    staged_path.display()
                ));
            }
        };

        match staged_result {
            Some(expected) => {
                match fs::symlink_metadata(&target) {
                    Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => {
                        let actual =
                            read_regular_file_limited(&target, write.size, "recovery destination")?;
                        charge_read_budget(
                            &mut recovery_read_bytes,
                            actual.len() as u64,
                            "recovery preflight",
                        )?;
                        if !write.matches(&actual) {
                            return Err(format!(
                                "{} changed; left untouched; no recovery performed",
                                target.display()
                            ));
                        }
                        // A matching destination may predate the transaction. Preserve it.
                    }
                    Ok(_) => {
                        return Err(format!(
                            "{}: destination is not a regular file; no recovery performed",
                            target.display()
                        ));
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                        pending_installs.push((destination.to_path_buf(), target, expected));
                    }
                    Err(error) => {
                        return Err(format!(
                            "{}: cannot inspect destination: {error}; no recovery performed",
                            target.display()
                        ));
                    }
                }
            }
            None => {
                // Cleanup may have removed a staged payload after the destination
                // was durably published. Accept absence only when the destination
                // independently matches the journal's size and SHA-256.
                let actual = read_regular_file_limited(&target, write.size, "recovered destination")
                    .map_err(|error| format!(
                        "{}: staged payload is absent and destination cannot prove completion: {error}; no recovery performed",
                        staged_path.display()
                    ))?;
                charge_read_budget(
                    &mut recovery_read_bytes,
                    actual.len() as u64,
                    "recovery preflight",
                )?;
                if !write.matches(&actual) {
                    return Err(format!(
                        "{}: staged payload is absent and destination hash or size does not match; no recovery performed",
                        staged_path.display()
                    ));
                }
            }
        }
    }

    // All conflicts have been checked. Complete the missing writes without
    // replacing anything that appeared after preflight.
    let pending_count = pending_installs.len();
    let already_present_count = journal.writes.len().saturating_sub(pending_count);
    let mut installed_this_run = 0usize;
    for (destination, target, expected) in pending_installs {
        let install_result = (|| -> Result<(), String> {
            let parent = target.parent().ok_or("destination parent missing")?;
            crate::create_dir_all_durable(parent)?;
            check_path(&root, destination.parent().unwrap_or(Path::new("")))?;
            atomic_write(&target, &expected, false)?;
            after_install(installed_this_run + 1)?;
            Ok(())
        })();

        if let Err(error) = install_result {
            let current_was_published =
                read_regular_file_limited(&target, expected.len() as u64, "recovery destination")
                    .map(|actual| actual == expected)
                    .unwrap_or(false);
            let completed_pending = installed_this_run + if current_was_published { 1 } else { 0 };
            let completed_total = already_present_count + completed_pending;
            let remaining = pending_count.saturating_sub(completed_pending);
            return Err(format!(
                "recovery incomplete: {completed_total} of {} journal destinations are verified; {remaining} pending installation(s) remain; journal retained at {}: {error}",
                journal.writes.len(),
                requested.display()
            ));
        }
        installed_this_run += 1;
    }
    let installed_count = pending_count;

    // Verify every destination against the journal's durable size and hash
    // before removing the journal. Staged payloads may already be absent after
    // an interrupted cleanup, but their destinations must still match exactly.
    let mut verification_read_bytes = 0u64;
    for write in &journal.writes {
        let target = root.join(&write.destination);
        check_path(&root, Path::new(&write.destination))?;
        let actual = read_regular_file_limited(&target, write.size, "recovery destination")
            .map_err(|error| {
                format!(
                    "{}: destination verification failed: {error}; no recovery cleanup performed",
                    target.display()
                )
            })?;
        charge_read_budget(
            &mut verification_read_bytes,
            actual.len() as u64,
            "recovery verification",
        )?;
        if !write.matches(&actual) {
            return Err(format!(
                "{}: destination size or SHA-256 verification failed; no recovery cleanup performed",
                target.display()
            ));
        }
    }

    fs::remove_dir_all(&stage)
        .map_err(|error| format!("recovery applied but staging cleanup failed: {error}"))?;
    let parent = stage.parent().ok_or("staging directory has no parent")?;
    crate::sync_directory(parent)?;
    Ok(RecoveryReport {
        installed: installed_count,
        already_present: already_present_count,
    })
}
#[cfg(test)]
mod tests {
    use super::*;

    fn scan_report() -> ImportReport {
        ImportReport {
            source: String::new(),
            destination_instance: String::new(),
            dry_run: true,
            applied: false,
            blocked: false,
            imported: 0,
            converted: 0,
            excluded: 0,
            unresolved_links: 0,
            unknown_frontmatter: 0,
            attachment_bytes: 0,
            warnings: Vec::new(),
            items: Vec::new(),
        }
    }

    #[test]
    fn safe_name_normalizes_windows_reserved_components() {
        assert_eq!(
            safe_name(Path::new("CON.md"), Some("md")).unwrap(),
            PathBuf::from("file-con.md")
        );
        assert_eq!(
            safe_name(Path::new("CON/image.png"), Some("png")).unwrap(),
            PathBuf::from("folder-con/image.png")
        );
        assert_eq!(
            safe_name(Path::new("NUL.txt"), Some("txt")).unwrap(),
            PathBuf::from("file-nul.txt")
        );
    }

    #[test]
    fn existing_attachment_tree_rejects_excessive_entry_count() {
        let temp = tempfile::tempdir().unwrap();
        for index in 0..=MAX_EXISTING_ATTACHMENT_ENTRIES {
            fs::write(temp.path().join(format!("file-{index}")), b"x").unwrap();
        }

        let error = attachment_tree_bytes(temp.path()).unwrap_err();
        assert!(error.contains("existing attachments tree"));
        assert!(error.contains("entry inspection limit"));
    }

    #[test]
    fn existing_attachment_tree_rejects_excessive_depth() {
        let temp = tempfile::tempdir().unwrap();
        let mut nested = temp.path().to_path_buf();
        for index in 0..=MAX_EXISTING_ATTACHMENT_DEPTH {
            nested.push(format!("d{index}"));
        }
        fs::create_dir_all(&nested).unwrap();

        let error = attachment_tree_bytes(temp.path()).unwrap_err();
        assert!(error.contains("depth limit"));
    }

    #[test]
    fn scan_rejects_directory_depth_over_limit() {
        let temp = tempfile::tempdir().unwrap();
        let mut nested = temp.path().to_path_buf();
        for index in 0..=MAX_SOURCE_DEPTH {
            nested.push(format!("d{index}"));
        }
        fs::create_dir_all(&nested).unwrap();

        let result = scan(
            temp.path(),
            temp.path(),
            0,
            &mut Vec::new(),
            &mut scan_report(),
            &mut ScanBudget::default(),
        );

        assert!(result.unwrap_err().contains("maximum directory depth"));
    }

    #[test]
    fn scan_rejects_too_many_filesystem_entries() {
        let temp = tempfile::tempdir().unwrap();
        for index in 0..=MAX_SOURCE_ENTRIES {
            fs::write(temp.path().join(format!("file-{index}")), b"x").unwrap();
        }

        let result = scan(
            temp.path(),
            temp.path(),
            0,
            &mut Vec::new(),
            &mut scan_report(),
            &mut ScanBudget::default(),
        );

        assert!(result.unwrap_err().contains("filesystem entries"));
    }

    #[test]
    fn scan_rejects_too_many_markdown_files() {
        let temp = tempfile::tempdir().unwrap();
        for index in 0..=MAX_MARKDOWN_FILES {
            fs::write(temp.path().join(format!("note-{index}.md")), b"x").unwrap();
        }

        let result = scan(
            temp.path(),
            temp.path(),
            0,
            &mut Vec::new(),
            &mut scan_report(),
            &mut ScanBudget::default(),
        );

        assert!(result.unwrap_err().contains("Markdown files"));
    }

    #[test]
    fn scan_rejects_oversized_markdown_file() {
        let temp = tempfile::tempdir().unwrap();
        fs::write(
            temp.path().join("large.md"),
            vec![b'x'; MAX_MARKDOWN_BYTES as usize + 1],
        )
        .unwrap();

        let result = scan(
            temp.path(),
            temp.path(),
            0,
            &mut Vec::new(),
            &mut scan_report(),
            &mut ScanBudget::default(),
        );

        assert!(result.unwrap_err().contains("1 MiB"));
    }

    #[test]
    fn scan_enforces_total_read_budget() {
        let temp = tempfile::tempdir().unwrap();
        let mut budget = ScanBudget {
            bytes_read: MAX_TOTAL_READ_BYTES - 1,
            ..ScanBudget::default()
        };
        fs::write(temp.path().join("note.md"), b"two").unwrap();

        let result = scan(
            temp.path(),
            temp.path(),
            0,
            &mut Vec::new(),
            &mut scan_report(),
            &mut budget,
        );

        assert!(result.unwrap_err().contains("total read budget"));
    }

    #[test]
    fn scan_reads_markdown_at_exact_size_limit() {
        let temp = tempfile::tempdir().unwrap();
        let expected = vec![b'x'; MAX_MARKDOWN_BYTES as usize];
        fs::write(temp.path().join("limit.md"), &expected).unwrap();
        let mut entries = Vec::new();

        scan(
            temp.path(),
            temp.path(),
            0,
            &mut entries,
            &mut scan_report(),
            &mut ScanBudget::default(),
        )
        .unwrap();

        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].bytes.len(), MAX_MARKDOWN_BYTES as usize);
    }

    #[test]
    fn wikilinks_are_not_rewritten_inside_inline_or_fenced_code() {
        let entries = vec![Entry {
            relative: "Guide.md".into(),
            bytes: vec![],
            markdown: true,
        }];
        let mut targets = HashMap::new();
        targets.insert(
            PathBuf::from("Guide.md"),
            PathBuf::from("reference/guide.md"),
        );
        targets.insert(
            PathBuf::from("current.md"),
            PathBuf::from("reference/current.md"),
        );

        let input =
            "Normal [[Guide]] and `[[Guide]]`.\n```md\n[[Guide]]\n```\n~~~text\n[[Guide]]\n~~~\n";
        let (rewritten, unresolved) = wikilinks(input, Path::new("current.md"), &entries, &targets);

        assert_eq!(unresolved, 0);
        assert!(rewritten.contains("Normal [Guide](guide.md) and `[[Guide]]`."));
        assert!(rewritten.contains("```md\n[[Guide]]\n```"));
        assert!(rewritten.contains("~~~text\n[[Guide]]\n~~~"));
    }

    #[test]
    fn angle_bracket_attachment_links_preserve_spaces_query_and_fragment() {
        let mut map = HashMap::new();
        map.insert(
            PathBuf::from("notes/assets/my image.png"),
            PathBuf::from("attachments/assets/my image.png"),
        );
        let input = "[image](<assets/my image.png?download=1#preview>)";
        let (rewritten, unresolved) = rewrite_attachment_links(
            input,
            Path::new("notes/current.md"),
            Path::new("reference/current.md"),
            &map,
        );

        assert_eq!(unresolved, 0);
        assert_eq!(
            rewritten,
            "[image](<../attachments/assets/my image.png?download=1#preview>)"
        );
    }

    #[test]
    fn reference_style_attachment_definitions_are_rewritten_and_preserve_titles() {
        let mut map = HashMap::new();
        map.insert(
            PathBuf::from("notes/assets/manual.pdf"),
            PathBuf::from("attachments/assets/manual.pdf"),
        );
        map.insert(
            PathBuf::from("notes/assets/my image.png"),
            PathBuf::from("attachments/assets/my image.png"),
        );
        let input = "[manual]: assets/manual.pdf?download=1#page=2 \"User manual\"\n[image]: <assets/my image.png> 'Image title'\n";
        let (rewritten, unresolved) = rewrite_attachment_links(
            input,
            Path::new("notes/current.md"),
            Path::new("reference/current.md"),
            &map,
        );

        assert_eq!(unresolved, 0);
        assert_eq!(
            rewritten,
            "[manual]: ../attachments/assets/manual.pdf?download=1#page=2 \"User manual\"\n[image]: <../attachments/assets/my image.png> 'Image title'\n"
        );
    }

    #[test]
    fn unresolved_reference_definitions_are_counted_but_external_ones_are_not() {
        let input = "[missing]: assets/missing.pdf \"Missing\"\n[remote]: https://example.com/file.pdf\n[fragment]: #section\n";
        let (rewritten, unresolved) = rewrite_attachment_links(
            input,
            Path::new("notes/current.md"),
            Path::new("reference/current.md"),
            &HashMap::new(),
        );

        assert_eq!(rewritten, input);
        assert_eq!(unresolved, 1);
    }

    #[test]
    fn reference_definitions_inside_code_are_preserved_without_counting() {
        let input = "`[sample]: assets/missing.pdf`\n```md\n[example]: assets/missing.pdf\n```\n";
        let (rewritten, unresolved) = rewrite_attachment_links(
            input,
            Path::new("notes/current.md"),
            Path::new("reference/current.md"),
            &HashMap::new(),
        );

        assert_eq!(rewritten, input);
        assert_eq!(unresolved, 0);
    }

    #[test]
    fn attachment_links_are_not_rewritten_inside_inline_or_fenced_code() {
        let mut map = HashMap::new();
        map.insert(
            PathBuf::from("notes/assets/pixel.png"),
            PathBuf::from("attachments/assets/pixel.png"),
        );
        let input = "![image](assets/pixel.png) ![[assets/pixel.png]]\n`![image](assets/pixel.png) ![[assets/pixel.png]]`\n```md\n![image](assets/pixel.png) ![[assets/pixel.png]]\n```\n~~~text\n![image](assets/pixel.png) ![[assets/pixel.png]]\n~~~\n";
        let (rewritten, unresolved) = rewrite_attachment_links(
            input,
            Path::new("notes/current.md"),
            Path::new("reference/current.md"),
            &map,
        );

        assert_eq!(unresolved, 0);
        assert!(rewritten.contains("![image](../attachments/assets/pixel.png)"));
        assert!(rewritten.contains("`![image](assets/pixel.png) ![[assets/pixel.png]]`"));
        assert!(rewritten.contains("```md\n![image](assets/pixel.png) ![[assets/pixel.png]]\n```"));
        assert!(
            rewritten.contains("~~~text\n![image](assets/pixel.png) ![[assets/pixel.png]]\n~~~")
        );
    }
    #[test]
    fn unresolved_embedded_attachment_is_reported_and_preserved() {
        let map = HashMap::new();
        let (rewritten, unresolved) = rewrite_attachment_links(
            "Before ![[missing-image.png]] after",
            Path::new("notes/current.md"),
            Path::new("reference/current.md"),
            &map,
        );

        assert_eq!(rewritten, "Before ![[missing-image.png]] after");
        assert_eq!(unresolved, 1);
    }

    #[test]
    fn attachment_content_allowlist() {
        assert_eq!(sniff(b"\xff\xd8\xffx").unwrap().1, "jpg");
        assert_eq!(sniff(b"\x89PNG\r\n\x1a\nx").unwrap().1, "png");
        assert_eq!(sniff(b"GIF89ax").unwrap().1, "gif");
        assert_eq!(sniff(b"RIFFxxxxWEBPx").unwrap().1, "webp");
        assert_eq!(sniff(b"%PDF-1.7").unwrap().1, "pdf");
        assert_eq!(sniff(b"text\n").unwrap().1, "txt");
    }
    #[test]
    fn rejects_executables_svg_and_binary() {
        assert!(sniff(b"\x7fELF").is_none());
        assert!(sniff(b"MZ").is_none());
        assert!(sniff(b"#!/bin/sh").is_none());
        assert!(sniff(b"<svg/>").is_none());
        assert!(sniff(b"a\0b").is_none());
    }
    #[test]
    fn generic_without_project_uses_flattened_reference_path() {
        assert_eq!(
            destination(Path::new("folder/sub/a-note.md"), "reference", None).unwrap(),
            PathBuf::from("reference/a-note.md")
        );
    }
    #[test]
    fn map_and_project_runbook_keep_first_class_types_and_valid_paths() {
        let meta = json!({"type":"map"});
        assert_eq!(classify(Path::new("map.md"), &meta, true), "map");
        assert_eq!(
            destination(Path::new("map.md"), "map", Some("p")).unwrap(),
            PathBuf::from("reference/maps/map.md")
        );
        let runbook = json!({"type":"runbook"});
        assert_eq!(
            classify(Path::new("projects/p/notes/recovery.md"), &runbook, true),
            "runbook"
        );
        assert_eq!(
            destination(
                Path::new("projects/p/notes/recovery.md"),
                "runbook",
                Some("p")
            )
            .unwrap(),
            PathBuf::from("projects/p/notes/recovery.md")
        );
    }
    #[test]
    fn capture_decision_and_state_use_approved_paths() {
        assert_eq!(
            destination(Path::new("inbox/a.md"), "capture", None).unwrap(),
            PathBuf::from("inbox/a.md")
        );
        assert_eq!(
            destination(
                Path::new("projects/p/decisions/d.md"),
                "decision",
                Some("p")
            )
            .unwrap(),
            PathBuf::from("projects/p/decisions/d.md")
        );
        assert_eq!(
            destination(Path::new("projects/p/state.md"), "project-state", Some("p")).unwrap(),
            PathBuf::from("projects/p/state.md")
        );
    }
    #[test]
    fn ambiguous_wikilink_is_not_guessed() {
        let e = vec![
            Entry {
                relative: "a/Guide.md".into(),
                bytes: vec![],
                markdown: true,
            },
            Entry {
                relative: "b/Guide.md".into(),
                bytes: vec![],
                markdown: true,
            },
        ];
        let mut t = HashMap::new();
        t.insert(
            PathBuf::from("a/Guide.md"),
            PathBuf::from("reference/a/guide.md"),
        );
        t.insert(
            PathBuf::from("b/Guide.md"),
            PathBuf::from("reference/b/guide.md"),
        );
        let (o, n) = wikilinks("[[Guide]]", Path::new("c.md"), &e, &t);
        assert_eq!(n, 1);
        assert_eq!(o, "[[Guide]]");
    }
    #[test]
    fn wikilink_alias_and_heading_convert() {
        let e = vec![Entry {
            relative: "Guide.md".into(),
            bytes: vec![],
            markdown: true,
        }];
        let mut t = HashMap::new();
        t.insert(
            PathBuf::from("Guide.md"),
            PathBuf::from("reference/guide.md"),
        );
        t.insert(PathBuf::from("x.md"), PathBuf::from("reference/x.md"));
        let (o, n) = wikilinks("[[Guide#Decisions|design]]", Path::new("x.md"), &e, &t);
        assert_eq!(n, 0);
        assert_eq!(o, "[design](guide.md#decisions)");
    }
    #[test]
    fn apply_failure_rolls_back_files_installed_earlier() {
        let t = tempfile::tempdir().unwrap();
        let root = t.path();
        fs::create_dir_all(root.join(".engcrate")).unwrap();
        fs::write(root.join("reference-existing"), b"user").unwrap();
        let writes = vec![
            WritePlan {
                source: "a".into(),
                source_path: PathBuf::from("a"),
                target: "reference/first.md".into(),
                bytes: b"new".to_vec(),
                action: "import".into(),
                markdown_body: None,
                metadata: None,
                raw_frontmatter: None,
            },
            WritePlan {
                source: "b".into(),
                source_path: PathBuf::from("b"),
                target: "reference-existing".into(),
                bytes: b"conflict".to_vec(),
                action: "import".into(),
                markdown_body: None,
                metadata: None,
                raw_frontmatter: None,
            },
        ];
        assert!(apply_transaction(root, &writes).is_err());
        assert!(!root.join("reference/first.md").exists());
        assert_eq!(fs::read(root.join("reference-existing")).unwrap(), b"user");
    }
    #[test]
    fn journal_recovery_preserves_matching_destination_and_removes_staging() {
        let t = tempfile::tempdir().unwrap();
        let root = t.path();
        let stage = root.join(".engcrate/tmp/import-recovery");
        fs::create_dir_all(&stage).unwrap();
        fs::create_dir_all(root.join("reference")).unwrap();
        let marker = crate::InstanceMarker {
            format_version: 1,
            instance_id: Uuid::new_v4().to_string(),
            created_at: now_rfc3339().unwrap(),
            preferred_language: None,
        };
        fs::create_dir_all(root.join(".engcrate")).unwrap();
        fs::write(
            root.join(".engcrate/instance.json"),
            serde_json::to_vec(&marker).unwrap(),
        )
        .unwrap();
        fs::write(stage.join("payload"), b"transaction bytes").unwrap();
        fs::write(root.join("reference/note.md"), b"transaction bytes").unwrap();
        let journal = Journal {
            version: 2,
            stage_dir: ".engcrate/tmp/import-recovery".into(),
            writes: vec![JournalWrite::new(
                "reference/note.md",
                "payload",
                b"transaction bytes",
            )],
            installed: vec!["reference/note.md".into()],
        };
        let jp = stage.join("journal.json");
        fs::write(&jp, serde_json::to_vec(&journal).unwrap()).unwrap();
        recover_import(root, &jp).unwrap();
        assert_eq!(
            fs::read(root.join("reference/note.md")).unwrap(),
            b"transaction bytes"
        );
        assert!(!stage.exists());
    }
    #[test]
    fn recovery_rejects_journal_destinations_outside_instance() {
        let t = tempfile::tempdir().unwrap();
        let root = t.path();
        let stage = root.join(".engcrate/tmp/import-recovery");
        fs::create_dir_all(&stage).unwrap();
        let marker = crate::InstanceMarker {
            format_version: 1,
            instance_id: Uuid::new_v4().to_string(),
            created_at: now_rfc3339().unwrap(),
            preferred_language: None,
        };
        fs::create_dir_all(root.join(".engcrate")).unwrap();
        fs::write(
            root.join(".engcrate/instance.json"),
            serde_json::to_vec(&marker).unwrap(),
        )
        .unwrap();
        fs::write(stage.join("payload"), b"transaction bytes").unwrap();
        let journal = Journal {
            version: 2,
            stage_dir: ".engcrate/tmp/import-recovery".into(),
            writes: vec![JournalWrite::new(
                "../../outside",
                "payload",
                b"transaction bytes",
            )],
            installed: Vec::new(),
        };
        let jp = stage.join("journal.json");
        fs::write(&jp, serde_json::to_vec(&journal).unwrap()).unwrap();
        assert!(recover_import(root, &jp).is_err());
    }
    #[test]
    fn rollback_does_not_delete_changed_file() {
        let t = tempfile::tempdir().unwrap();
        let root = t.path();
        let stage = root.join(".engcrate/tmp/import");
        fs::create_dir_all(&stage).unwrap();
        fs::write(stage.join("payload"), b"original").unwrap();
        fs::write(root.join("note"), b"user edit").unwrap();
        let j = Journal {
            version: 2,
            stage_dir: ".engcrate/tmp/import".into(),
            writes: vec![JournalWrite::new("note", "payload", b"original")],
            installed: vec!["note".into()],
        };
        assert!(rollback(root, &stage, &j).is_err());
        assert_eq!(fs::read(root.join("note")).unwrap(), b"user edit");
    }

    #[test]
    fn recovery_accepts_missing_payload_when_destination_matches_journal() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let stage = root.join(".engcrate/tmp/import-uninstalled");
        fs::create_dir_all(&stage).unwrap();
        fs::create_dir_all(root.join(".engcrate")).unwrap();
        fs::create_dir_all(root.join("reference")).unwrap();
        let marker = crate::InstanceMarker {
            format_version: 1,
            instance_id: Uuid::new_v4().to_string(),
            created_at: now_rfc3339().unwrap(),
            preferred_language: None,
        };
        fs::write(
            root.join(".engcrate/instance.json"),
            serde_json::to_vec(&marker).unwrap(),
        )
        .unwrap();
        fs::write(root.join("reference/user.md"), b"same bytes").unwrap();
        let journal = Journal {
            version: 2,
            stage_dir: ".engcrate/tmp/import-uninstalled".into(),
            writes: vec![JournalWrite::new(
                "reference/user.md",
                "payload",
                b"same bytes",
            )],
            installed: Vec::new(),
        };
        let journal_path = stage.join("journal.json");
        fs::write(&journal_path, serde_json::to_vec(&journal).unwrap()).unwrap();

        recover_import(root, &journal_path).unwrap();

        assert_eq!(
            fs::read(root.join("reference/user.md")).unwrap(),
            b"same bytes"
        );
        assert!(!stage.exists());
    }

    #[test]
    fn recovery_rejects_missing_staged_payload_without_modifying_destinations() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let stage = root.join(".engcrate/tmp/import-missing-uninstalled");
        fs::create_dir_all(&stage).unwrap();
        fs::create_dir_all(root.join(".engcrate")).unwrap();
        fs::create_dir_all(root.join("reference")).unwrap();

        let marker = crate::InstanceMarker {
            format_version: 1,
            instance_id: Uuid::new_v4().to_string(),
            created_at: now_rfc3339().unwrap(),
            preferred_language: None,
        };
        fs::write(
            root.join(".engcrate/instance.json"),
            serde_json::to_vec(&marker).unwrap(),
        )
        .unwrap();

        let journal = Journal {
            version: 2,
            stage_dir: ".engcrate/tmp/import-missing-uninstalled".into(),
            writes: vec![JournalWrite::new(
                "reference/not-installed.md",
                "payload-missing",
                b"expected payload",
            )],
            installed: Vec::new(),
        };
        let journal_path = stage.join("journal.json");
        fs::write(&journal_path, serde_json::to_vec(&journal).unwrap()).unwrap();

        assert!(recover_import(root, &journal_path).is_err());

        assert!(stage.exists());
        assert!(!root.join("reference/not-installed.md").exists());
    }

    #[test]
    fn recovery_rolls_forward_unrecorded_published_and_pending_writes() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let stage = root.join(".engcrate/tmp/import-roll-forward");
        fs::create_dir_all(&stage).unwrap();
        fs::create_dir_all(root.join(".engcrate")).unwrap();
        fs::create_dir_all(root.join("reference")).unwrap();

        let marker = crate::InstanceMarker {
            format_version: 1,
            instance_id: Uuid::new_v4().to_string(),
            created_at: now_rfc3339().unwrap(),
            preferred_language: None,
        };
        fs::write(
            root.join(".engcrate/instance.json"),
            serde_json::to_vec(&marker).unwrap(),
        )
        .unwrap();

        fs::write(stage.join("payload-0"), b"published before journal update").unwrap();
        fs::write(stage.join("payload-1"), b"not published yet").unwrap();
        fs::write(
            root.join("reference/already-published.md"),
            b"published before journal update",
        )
        .unwrap();

        let journal = Journal {
            version: 2,
            stage_dir: ".engcrate/tmp/import-roll-forward".into(),
            writes: vec![
                JournalWrite::new(
                    "reference/already-published.md",
                    "payload-0",
                    b"published before journal update",
                ),
                JournalWrite::new(
                    "reference/not-yet-published.md",
                    "payload-1",
                    b"not published yet",
                ),
            ],
            installed: Vec::new(),
        };
        let journal_path = stage.join("journal.json");
        fs::write(&journal_path, serde_json::to_vec(&journal).unwrap()).unwrap();

        recover_import(root, &journal_path).unwrap();

        assert_eq!(
            fs::read(root.join("reference/already-published.md")).unwrap(),
            b"published before journal update"
        );
        assert_eq!(
            fs::read(root.join("reference/not-yet-published.md")).unwrap(),
            b"not published yet"
        );
        assert!(!stage.exists());
    }

    #[test]
    fn recovery_rejects_journal_outside_its_staging_directory() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("instance");
        let stage = root.join(".engcrate/tmp/import-external");
        fs::create_dir_all(&stage).unwrap();
        fs::create_dir_all(root.join(".engcrate")).unwrap();
        fs::create_dir_all(root.join("reference")).unwrap();
        let marker = crate::InstanceMarker {
            format_version: 1,
            instance_id: Uuid::new_v4().to_string(),
            created_at: now_rfc3339().unwrap(),
            preferred_language: None,
        };
        fs::write(
            root.join(".engcrate/instance.json"),
            serde_json::to_vec(&marker).unwrap(),
        )
        .unwrap();
        fs::write(stage.join("payload"), b"transaction bytes").unwrap();
        fs::write(root.join("reference/user.md"), b"transaction bytes").unwrap();
        let journal = Journal {
            version: 2,
            stage_dir: ".engcrate/tmp/import-external".into(),
            writes: vec![JournalWrite::new(
                "reference/user.md",
                "payload",
                b"transaction bytes",
            )],
            installed: vec!["reference/user.md".into()],
        };
        let journal_path = stage.join("journal.json");
        fs::write(&journal_path, serde_json::to_vec(&journal).unwrap()).unwrap();
        let external_journal = temp.path().join("external-journal.json");
        fs::copy(&journal_path, &external_journal).unwrap();

        assert!(recover_import(&root, &external_journal).is_err());
        assert_eq!(
            fs::read(root.join("reference/user.md")).unwrap(),
            b"transaction bytes"
        );
    }

    #[test]
    fn recovery_rejects_staged_payload_with_wrong_hash() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let stage = root.join(".engcrate/tmp/import-tampered");
        fs::create_dir_all(&stage).unwrap();
        fs::create_dir_all(root.join(".engcrate")).unwrap();
        fs::create_dir_all(root.join("reference")).unwrap();
        let marker = crate::InstanceMarker {
            format_version: 1,
            instance_id: Uuid::new_v4().to_string(),
            created_at: now_rfc3339().unwrap(),
            preferred_language: None,
        };
        fs::write(
            root.join(".engcrate/instance.json"),
            serde_json::to_vec(&marker).unwrap(),
        )
        .unwrap();
        fs::write(stage.join("payload"), b"tampered payload").unwrap();
        let journal = Journal {
            version: 2,
            stage_dir: ".engcrate/tmp/import-tampered".into(),
            writes: vec![JournalWrite::new(
                "reference/note.md",
                "payload",
                b"original payload",
            )],
            installed: Vec::new(),
        };
        let journal_path = stage.join("journal.json");
        fs::write(&journal_path, serde_json::to_vec(&journal).unwrap()).unwrap();

        assert!(recover_import(root, &journal_path).is_err());
        assert!(!root.join("reference/note.md").exists());
        assert!(stage.exists());
    }

    #[test]
    fn recovery_resumes_after_interruption_during_installation() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let stage = root.join(".engcrate/tmp/import-interrupted");
        fs::create_dir_all(&stage).unwrap();
        fs::create_dir_all(root.join(".engcrate")).unwrap();
        fs::create_dir_all(root.join("reference")).unwrap();
        let marker = crate::InstanceMarker {
            format_version: 1,
            instance_id: Uuid::new_v4().to_string(),
            created_at: now_rfc3339().unwrap(),
            preferred_language: None,
        };
        fs::write(
            root.join(".engcrate/instance.json"),
            serde_json::to_vec(&marker).unwrap(),
        )
        .unwrap();
        fs::write(stage.join("payload-0"), b"first recovered file").unwrap();
        fs::write(stage.join("payload-1"), b"second recovered file").unwrap();
        let journal = Journal {
            version: 2,
            stage_dir: ".engcrate/tmp/import-interrupted".into(),
            writes: vec![
                JournalWrite::new("reference/first.md", "payload-0", b"first recovered file"),
                JournalWrite::new("reference/second.md", "payload-1", b"second recovered file"),
            ],
            installed: Vec::new(),
        };
        let journal_path = stage.join("journal.json");
        fs::write(&journal_path, serde_json::to_vec(&journal).unwrap()).unwrap();

        let interrupted = recover_import_with_hook(root, &journal_path, |installed| {
            if installed == 1 {
                Err("simulated interruption".into())
            } else {
                Ok(())
            }
        });
        let error = interrupted.unwrap_err();
        assert!(
            error.contains("1 of 2 journal destinations are verified"),
            "{error}"
        );
        assert!(
            error.contains("1 pending installation(s) remain"),
            "{error}"
        );
        assert!(root.join("reference/first.md").is_file());
        assert!(!root.join("reference/second.md").exists());
        assert!(stage.exists());

        let report = recover_import(root, &journal_path).unwrap();
        assert_eq!(report.installed, 1);
        assert_eq!(report.already_present, 1);
        assert_eq!(
            fs::read(root.join("reference/first.md")).unwrap(),
            b"first recovered file"
        );
        assert_eq!(
            fs::read(root.join("reference/second.md")).unwrap(),
            b"second recovered file"
        );
        assert!(!stage.exists());
    }

    #[cfg(unix)]
    #[test]
    fn recovery_rejects_symlinked_staged_payload() {
        use std::os::unix::fs::symlink;

        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let stage = root.join(".engcrate/tmp/import-symlink");
        fs::create_dir_all(&stage).unwrap();
        fs::create_dir_all(root.join(".engcrate")).unwrap();
        fs::create_dir_all(root.join("reference")).unwrap();
        let marker = crate::InstanceMarker {
            format_version: 1,
            instance_id: Uuid::new_v4().to_string(),
            created_at: now_rfc3339().unwrap(),
            preferred_language: None,
        };
        fs::write(
            root.join(".engcrate/instance.json"),
            serde_json::to_vec(&marker).unwrap(),
        )
        .unwrap();
        let external_payload = temp.path().join("external-payload");
        fs::write(&external_payload, b"transaction bytes").unwrap();
        symlink(&external_payload, stage.join("payload")).unwrap();
        fs::write(root.join("reference/user.md"), b"transaction bytes").unwrap();
        let journal = Journal {
            version: 2,
            stage_dir: ".engcrate/tmp/import-symlink".into(),
            writes: vec![JournalWrite::new(
                "reference/user.md",
                "payload",
                b"transaction bytes",
            )],
            installed: vec!["reference/user.md".into()],
        };
        let journal_path = stage.join("journal.json");
        fs::write(&journal_path, serde_json::to_vec(&journal).unwrap()).unwrap();

        assert!(recover_import(root, &journal_path).is_err());
        assert_eq!(
            fs::read(root.join("reference/user.md")).unwrap(),
            b"transaction bytes"
        );
    }
}
