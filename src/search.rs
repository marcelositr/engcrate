use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use super::{
    document_type_matches_location, expected_document_type, is_attachment_target, markdown_targets,
    parse_frontmatter, safe_relative_target, scan_attachments, scan_attachments_bounded,
    scan_secret_warnings, validate_document, validate_managed_path, walk_markdown,
    walk_markdown_bounded, ScanBudget, ValidationReport,
};

/// Internal index schema version. It is deliberately independent from both
/// the product version and the Markdown content-format version.
pub const INDEX_SCHEMA_VERSION: i64 = 2;
const INDEX_RELATIVE_PATH: &str = ".engcrate/index.sqlite";
pub const DEFAULT_SEARCH_LIMIT: usize = 10;
pub const MAX_SEARCH_LIMIT: usize = 100;
const SUPPORTED_DOCUMENT_TYPES: [&str; 8] = [
    "capture",
    "project-state",
    "decision",
    "project-note",
    "reference",
    "map",
    "runbook",
    "postmortem",
];

#[derive(Debug, Clone)]
struct SearchDocument {
    path: String,
    title: String,
    body: String,
    tags: String,
    project: String,
    doc_type: String,
    fingerprint: String,
    modified_ns: i64,
    byte_len: i64,
    warnings_json: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SearchResult {
    pub path: String,
    pub title: String,
    #[serde(rename = "type")]
    pub doc_type: String,
    pub project: Option<String>,
    pub tags: Vec<String>,
    pub snippet: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SearchReport {
    pub query: String,
    pub index_schema_version: i64,
    pub project: Option<String>,
    #[serde(rename = "type")]
    pub doc_type: Option<String>,
    pub limit: usize,
    pub indexed_documents: usize,
    pub skipped_documents: usize,
    pub scan_complete: bool,
    pub updated_documents: usize,
    pub removed_documents: usize,
    pub index_rebuilt: bool,
    pub results: Vec<SearchResult>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RebuildReport {
    pub index_path: String,
    pub index_schema_version: i64,
    pub indexed_documents: usize,
    pub skipped_documents: usize,
    pub scan_complete: bool,
    pub warnings: Vec<String>,
}

#[derive(Debug, Default)]
struct SyncStats {
    indexed_documents: usize,
    updated_documents: usize,
    removed_documents: usize,
}

fn index_path(root: &Path) -> Result<PathBuf, String> {
    let canonical_root = root
        .canonicalize()
        .map_err(|error| format!("{}: cannot resolve instance root: {error}", root.display()))?;
    let metadata_dir = canonical_root.join(".engcrate");

    match fs::symlink_metadata(&metadata_dir) {
        Ok(metadata) if metadata.file_type().is_symlink() => {
            return Err(format!(
                "{}: generated metadata directory must not be a symlink; restore a real .engcrate directory inside the instance",
                metadata_dir.display()
            ));
        }
        Ok(metadata) if !metadata.is_dir() => {
            return Err(format!(
                "{}: generated metadata path is not a directory; restore .engcrate",
                metadata_dir.display()
            ));
        }
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            fs::create_dir(&metadata_dir).map_err(|create_error| {
                format!(
                    "{}: cannot create generated metadata directory: {create_error}",
                    metadata_dir.display()
                )
            })?;
        }
        Err(error) => {
            return Err(format!(
                "{}: cannot inspect generated metadata directory: {error}",
                metadata_dir.display()
            ));
        }
    }

    let canonical_metadata = metadata_dir.canonicalize().map_err(|error| {
        format!(
            "{}: cannot resolve generated metadata directory: {error}",
            metadata_dir.display()
        )
    })?;
    if !canonical_metadata.starts_with(&canonical_root) {
        return Err(format!(
            "{}: generated metadata directory escapes the instance root",
            metadata_dir.display()
        ));
    }

    Ok(canonical_metadata.join("index.sqlite"))
}

fn sidecar_path(database: &Path, suffix: &str) -> PathBuf {
    PathBuf::from(format!("{}{suffix}", database.to_string_lossy()))
}

fn remove_regular_file(path: &Path) -> Result<(), String> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() => Err(format!(
            "{}: refusing to remove a symlink while rebuilding the derived index",
            path.display()
        )),
        Ok(metadata) if metadata.is_file() => fs::remove_file(path)
            .map_err(|error| format!("{}: cannot remove derived index file: {error}", path.display())),
        Ok(_) => Err(format!(
            "{}: expected a regular derived-index file; refusing to remove another filesystem object",
            path.display()
        )),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!(
            "{}: cannot inspect derived-index file: {error}",
            path.display()
        )),
    }
}

fn remove_database_files(database: &Path) -> Result<(), String> {
    remove_regular_file(database)?;
    for suffix in ["-wal", "-shm", "-journal"] {
        remove_regular_file(&sidecar_path(database, suffix))?;
    }
    Ok(())
}

fn is_database_busy(error: &rusqlite::Error) -> bool {
    matches!(
        error.sqlite_error_code(),
        Some(rusqlite::ffi::ErrorCode::DatabaseBusy | rusqlite::ffi::ErrorCode::DatabaseLocked)
    )
}

fn is_recoverable_index_error(error: &rusqlite::Error) -> bool {
    matches!(
        error.sqlite_error_code(),
        Some(
            rusqlite::ffi::ErrorCode::DatabaseCorrupt
                | rusqlite::ffi::ErrorCode::NotADatabase
                | rusqlite::ffi::ErrorCode::SchemaChanged
                | rusqlite::ffi::ErrorCode::Unknown
        )
    )
}

fn compatibility_query_failed(error: rusqlite::Error, operation: &str) -> Result<bool, String> {
    if is_database_busy(&error) {
        Err(format!(
            "search index is currently busy while checking {operation}: {error}; retry the search after the other Engcrate operation finishes"
        ))
    } else if is_recoverable_index_error(&error) {
        Ok(false)
    } else {
        Err(format!(
            "cannot verify derived search index during {operation}: {error}; check filesystem permissions and available storage before rebuilding"
        ))
    }
}

fn validate_sidecar_paths(database: &Path) -> Result<(), String> {
    for suffix in ["-wal", "-shm", "-journal"] {
        let sidecar = sidecar_path(database, suffix);
        match fs::symlink_metadata(&sidecar) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Err(format!(
                    "{}: SQLite sidecar must not be a symlink; move it aside and rebuild the derived index",
                    sidecar.display()
                ));
            }
            Ok(metadata) if !metadata.is_file() => {
                return Err(format!(
                    "{}: SQLite sidecar is not a regular file; inspect it before rebuilding",
                    sidecar.display()
                ));
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(format!(
                    "{}: cannot inspect SQLite sidecar: {error}",
                    sidecar.display()
                ));
            }
        }
    }
    Ok(())
}

fn database_is_compatible(connection: &Connection) -> Result<bool, String> {
    let integrity: String = match connection.query_row("PRAGMA quick_check", [], |row| row.get(0)) {
        Ok(value) => value,
        Err(error) => return compatibility_query_failed(error, "SQLite integrity"),
    };
    if integrity != "ok" {
        return Ok(false);
    }

    let version: i64 = match connection.pragma_query_value(None, "user_version", |row| row.get(0)) {
        Ok(version) => version,
        Err(error) => return compatibility_query_failed(error, "index schema version"),
    };
    if version != INDEX_SCHEMA_VERSION {
        return Ok(false);
    }

    let has_documents: i64 = match connection.query_row(
        "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'documents'",
        [],
        |row| row.get(0),
    ) {
        Ok(count) => count,
        Err(error) => return compatibility_query_failed(error, "document table metadata"),
    };
    let has_fts: i64 = match connection.query_row(
        "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'documents_fts'",
        [],
        |row| row.get(0),
    ) {
        Ok(count) => count,
        Err(error) => return compatibility_query_failed(error, "FTS5 table metadata"),
    };
    if has_documents != 1 || has_fts != 1 {
        return Ok(false);
    }

    let fts_definition: String = match connection.query_row(
        "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = 'documents_fts'",
        [],
        |row| row.get(0),
    ) {
        Ok(definition) => definition,
        Err(error) => return compatibility_query_failed(error, "FTS5 table definition"),
    };
    let fts_definition = fts_definition.to_ascii_lowercase();
    if !fts_definition.contains("using fts5")
        || !fts_definition.contains("unicode61 remove_diacritics 2")
    {
        return Ok(false);
    }

    let document_columns = match connection.prepare(
        "SELECT id, path, title, body, tags, project, doc_type, fingerprint,
                modified_ns, byte_len, warnings
         FROM documents LIMIT 0",
    ) {
        Ok(statement) => {
            drop(statement);
            true
        }
        Err(error) => return compatibility_query_failed(error, "document table layout"),
    };
    let fts_columns = match connection.prepare(
        "SELECT rowid, title, body, tags, project
         FROM documents_fts LIMIT 0",
    ) {
        Ok(statement) => {
            drop(statement);
            true
        }
        Err(error) => return compatibility_query_failed(error, "FTS5 table layout"),
    };
    let fts_readable: i64 =
        match connection.query_row("SELECT count(*) FROM documents_fts", [], |row| row.get(0)) {
            Ok(count) => count,
            Err(error) => return compatibility_query_failed(error, "FTS5 index contents"),
        };

    Ok(document_columns && fts_columns && fts_readable >= 0)
}

fn initialize_schema(connection: &Connection, label: &str) -> Result<(), String> {
    connection
        .execute_batch(
            "PRAGMA journal_mode = DELETE;
             PRAGMA synchronous = FULL;
             CREATE TABLE IF NOT EXISTS documents (
                 id INTEGER PRIMARY KEY,
                 path TEXT NOT NULL UNIQUE,
                 title TEXT NOT NULL,
                 body TEXT NOT NULL,
                 tags TEXT NOT NULL,
                 project TEXT NOT NULL,
                 doc_type TEXT NOT NULL,
                 fingerprint TEXT NOT NULL,
                 modified_ns INTEGER NOT NULL,
                 byte_len INTEGER NOT NULL,
                 warnings TEXT NOT NULL
             );
             CREATE VIRTUAL TABLE IF NOT EXISTS documents_fts USING fts5(
                 title,
                 body,
                 tags,
                 project,
                 tokenize = 'unicode61 remove_diacritics 2'
             );
             PRAGMA user_version = 2;",
        )
        .map_err(|error| {
            format!(
                "{label}: cannot initialize SQLite FTS5 schema; verify that the bundled SQLite build includes FTS5: {error}"
            )
        })
}

fn create_database(database: &Path) -> Result<Connection, String> {
    let connection = Connection::open(database).map_err(|error| {
        format!(
            "{}: cannot create the SQLite FTS5 search index: {error}",
            database.display()
        )
    })?;
    connection
        .busy_timeout(std::time::Duration::from_secs(5))
        .map_err(|error| format!("cannot configure SQLite busy timeout: {error}"))?;
    initialize_schema(&connection, &database.display().to_string())?;
    Ok(connection)
}

fn read_bounded_text(path: &Path, maximum: u64) -> Result<String, String> {
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC | libc::O_NONBLOCK);
    }
    let mut file = options
        .open(path)
        .map_err(|error| format!("{}: cannot open Markdown: {error}", path.display()))?;
    let before = file
        .metadata()
        .map_err(|error| format!("{}: cannot inspect Markdown: {error}", path.display()))?;
    if before.len() > maximum {
        return Err(format!(
            "{}: Markdown exceeds the {maximum}-byte MCP per-file read limit",
            path.display()
        ));
    }
    let mut bytes = Vec::new();
    file.by_ref()
        .take(maximum.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|error| format!("{}: cannot read Markdown: {error}", path.display()))?;
    let after = file
        .metadata()
        .map_err(|error| format!("{}: cannot recheck Markdown: {error}", path.display()))?;
    if bytes.len() as u64 > maximum || after.len() > maximum {
        return Err(format!(
            "{}: Markdown changed beyond the {maximum}-byte MCP per-file read limit",
            path.display()
        ));
    }
    String::from_utf8(bytes).map_err(|_| format!("{}: Markdown is not valid UTF-8", path.display()))
}

fn open_index(root: &Path) -> Result<(Connection, bool, Vec<String>), String> {
    let database = index_path(root)?;
    validate_sidecar_paths(&database)?;
    let mut warnings = Vec::new();

    match fs::symlink_metadata(&database) {
        Ok(metadata) if metadata.file_type().is_symlink() => {
            return Err(format!(
                "{}: search index path is a symlink; replace it with a regular file inside .engcrate",
                database.display()
            ));
        }
        Ok(metadata) if !metadata.is_file() => {
            return Err(format!(
                "{}: search index path is not a regular file; move it aside and run engcrate index rebuild",
                database.display()
            ));
        }
        Ok(_) => {
            match Connection::open(&database) {
                Ok(connection) => {
                    connection
                        .busy_timeout(std::time::Duration::from_secs(10))
                        .map_err(|error| {
                            format!("cannot configure SQLite busy timeout: {error}")
                        })?;
                    if database_is_compatible(&connection)? {
                        return Ok((connection, false, warnings));
                    }
                    drop(connection);
                }
                Err(error) if is_database_busy(&error) => {
                    return Err(format!(
                        "search index is currently busy: {error}; retry after the other Engcrate operation finishes"
                    ));
                }
                Err(error) if is_recoverable_index_error(&error) => {}
                Err(error) => {
                    return Err(format!(
                        "{}: cannot open search index ({error}); check permissions and available storage before rebuilding",
                        database.display()
                    ));
                }
            }
            remove_database_files(&database)?;
            warnings.push(format!(
                "{}: missing, corrupt or incompatible search index was discarded and rebuilt from Markdown",
                database.strip_prefix(root).unwrap_or(&database).display()
            ));
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            warnings.push(
                "search index was missing; it was generated automatically from Markdown"
                    .to_string(),
            );
        }
        Err(error) => {
            return Err(format!(
                "{}: cannot inspect search index: {error}",
                database.display()
            ));
        }
    }

    let connection = create_database(&database)?;
    Ok((connection, true, warnings))
}

fn fingerprint(text: &str) -> String {
    // FNV-1a is used only as a fast change detector, not as a security hash.
    let mut hash = 0xcbf29ce484222325_u64;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

fn indexed_metadata_cache(
    connection: &Connection,
) -> Result<HashMap<String, (i64, i64, String, String)>, String> {
    let mut statement = connection
        .prepare("SELECT path, modified_ns, byte_len, fingerprint, warnings FROM documents")
        .map_err(|error| format!("cannot prepare indexed-file metadata scan: {error}"))?;
    let rows = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
            ))
        })
        .map_err(|error| format!("cannot read indexed-file metadata: {error}"))?;

    let mut cache = HashMap::new();
    for row in rows {
        let (path, modified_ns, byte_len, fingerprint, warnings) =
            row.map_err(|error| format!("cannot decode indexed-file metadata: {error}"))?;
        cache.insert(path, (modified_ns, byte_len, fingerprint, warnings));
    }
    Ok(cache)
}

fn file_modified_ns(metadata: &fs::Metadata) -> i64 {
    metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|duration| duration.as_nanos().min(i64::MAX as u128) as i64)
        .unwrap_or(0)
}

fn relative_warnings(root: &Path, warnings: Vec<String>) -> Vec<String> {
    let root_prefix = format!("{}{}", root.display(), std::path::MAIN_SEPARATOR);
    warnings
        .into_iter()
        .map(|warning| warning.replace(root_prefix.as_str(), ""))
        .collect()
}

fn collect_search_documents(
    root: &Path,
    connection: &Connection,
    force_scan: bool,
    read_budget: Option<(usize, u64, u64)>,
) -> Result<
    (
        Vec<SearchDocument>,
        Vec<String>,
        usize,
        HashSet<String>,
        bool,
    ),
    String,
> {
    let cached_metadata = if force_scan {
        HashMap::new()
    } else {
        indexed_metadata_cache(connection)?
    };

    let mut files = Vec::new();
    let mut validation = ValidationReport::default();
    let mut scan_budget = read_budget.map(|_| ScanBudget::mcp());
    let walk_error = if let Some(budget) = scan_budget.as_mut() {
        walk_markdown_bounded(root, root, &mut files, &mut validation, budget).err()
    } else {
        walk_markdown(root, root, &mut files, &mut validation).err()
    };

    if let Some((maximum_files, _, _)) = read_budget {
        if let Some(error) = walk_error.as_ref() {
            return Err(format!("MCP search scan could not complete: {error}"));
        }
        if files.len() > maximum_files {
            return Err(format!(
                "instance exceeds the MCP search scan limit of {maximum_files} Markdown files"
            ));
        }
    }

    let mut total_bytes_read = 0u64;
    let mut warnings = validation.errors;
    warnings.extend(validation.warnings);
    let mut scan_complete = walk_error.is_none();
    if let Some(error) = walk_error {
        warnings.push(format!(
            "Markdown traversal was incomplete; search results may omit unreadable directories: {error}"
        ));
    }

    let mut attachment_report = ValidationReport::default();
    let attachment_error = if let Some(budget) = scan_budget.as_mut() {
        scan_attachments_bounded(root, &mut attachment_report, budget).err()
    } else {
        scan_attachments(root, &mut attachment_report).err()
    };
    if let Some(error) = attachment_error {
        if read_budget.is_some() {
            return Err(format!("MCP attachment scan could not complete: {error}"));
        }
        attachment_report
            .errors
            .push(format!("attachments scan could not complete: {error}"));
    }
    warnings.extend(relative_warnings(root, attachment_report.errors));
    warnings.extend(relative_warnings(root, attachment_report.warnings));

    let mut documents = Vec::new();
    let mut valid_paths = HashSet::with_capacity(files.len());
    let mut skipped_documents = 0usize;

    for path in files {
        let path_errors = validate_managed_path(root, &path);
        if !path_errors.is_empty() {
            skipped_documents += 1;
            warnings.extend(
                path_errors
                    .into_iter()
                    .map(|error| format!("invalid document skipped: {error}")),
            );
            continue;
        }

        let relative = match path.strip_prefix(root) {
            Ok(relative) => relative,
            Err(_) => {
                skipped_documents += 1;
                warnings.push(format!(
                    "{}: document path is outside the instance; file was skipped",
                    path.display()
                ));
                continue;
            }
        };
        let path_text = relative.to_string_lossy().replace('\\', "/");

        let metadata = match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                skipped_documents += 1;
                warnings.push(format!(
                    "{}: file became a symlink during search; it was skipped",
                    path.display()
                ));
                continue;
            }
            Ok(metadata) if metadata.is_file() => metadata,
            Ok(_) => {
                skipped_documents += 1;
                warnings.push(format!(
                    "{}: managed Markdown path is not a regular file; it was skipped",
                    path.display()
                ));
                continue;
            }
            Err(error) => {
                skipped_documents += 1;
                scan_complete = false;
                warnings.push(format!(
                    "{}: cannot inspect Markdown metadata ({error}); file was skipped and prior indexed content was retained",
                    path.display()
                ));
                continue;
            }
        };

        let modified_ns = file_modified_ns(&metadata);
        let byte_len = metadata.len().min(i64::MAX as u64) as i64;

        let text = match read_budget {
            Some((_, maximum_total, maximum_file)) => {
                let remaining = maximum_total.saturating_sub(total_bytes_read);
                let read_limit = maximum_file.min(remaining);
                if metadata.len() > read_limit {
                    return Err(format!(
                        "instance exceeds the MCP search read budget of {maximum_total} bytes"
                    ));
                }
                let text = read_bounded_text(&path, read_limit)?;
                total_bytes_read = total_bytes_read.saturating_add(text.len() as u64);
                text
            }
            None => match fs::read_to_string(&path) {
                Ok(text) => text,
                Err(error) => {
                    skipped_documents += 1;
                    scan_complete = false;
                    warnings.push(format!(
                        "{}: cannot read Markdown for search ({error}); file was skipped and prior indexed content was retained",
                        path.display()
                    ));
                    continue;
                }
            },
        };

        let document_fingerprint = fingerprint(&text);
        if modified_ns > 0 && !force_scan {
            if let Some((cached_modified, cached_length, cached_fingerprint, cached_warnings)) =
                cached_metadata.get(&path_text)
            {
                if *cached_modified == modified_ns
                    && *cached_length == byte_len
                    && *cached_fingerprint == document_fingerprint
                {
                    if let Ok(cached_warnings) =
                        serde_json::from_str::<Vec<String>>(cached_warnings)
                    {
                        warnings.extend(cached_warnings);
                        valid_paths.insert(path_text);
                        continue;
                    }
                }
            }
        }

        let parsed = match parse_frontmatter(&text, &path) {
            Ok(parsed) => parsed,
            Err(error) => {
                skipped_documents += 1;
                warnings.push(format!("invalid document skipped: {error}"));
                continue;
            }
        };

        let mut errors = validate_document(&parsed, &path);
        let mut document_warnings = ValidationReport::default();
        scan_secret_warnings(&path, &text, &mut document_warnings);

        for (line_number, line) in text.lines().enumerate() {
            if line.contains("[[") && line.contains("]]") {
                errors.push(format!(
                    "{}:{}: Obsidian wikilink syntax is not canonical; replace it with a relative Markdown link",
                    path.display(),
                    line_number + 1
                ));
            }
        }

        for (target, line_number) in markdown_targets(&text) {
            match safe_relative_target(root, &path, &target) {
                Ok(Some(resolved)) => {
                    let target_path = target
                        .trim()
                        .trim_matches('<')
                        .trim_matches('>')
                        .split('#')
                        .next()
                        .unwrap_or("")
                        .split('?')
                        .next()
                        .unwrap_or("");
                    let extension = Path::new(target_path)
                        .extension()
                        .and_then(|extension| extension.to_str())
                        .unwrap_or("");
                    if !extension.eq_ignore_ascii_case("md")
                        && !is_attachment_target(root, &resolved)
                    {
                        errors.push(format!(
                            "{}:{}: non-Markdown attachment '{}' must be stored under attachments/; document skipped",
                            path.display(),
                            line_number,
                            target
                        ));
                    } else if !resolved.exists() {
                        document_warnings.warnings.push(format!(
                            "{}:{}: Markdown link '{}' does not exist; correct the relative path or add the target",
                            path.display(),
                            line_number,
                            target
                        ));
                    }
                }
                Ok(None) => {}
                Err(error) => {
                    let prefix = format!("{}: ", path.display());
                    let detail = error.strip_prefix(&prefix).unwrap_or(&error);
                    errors.push(format!("{}:{}: {}", path.display(), line_number, detail));
                }
            }
        }

        let expected_type = expected_document_type(root, &path);
        let doc_type = parsed.metadata["type"].as_str().unwrap_or("");
        if let Some(expected) = expected_type {
            if !document_type_matches_location(Some(doc_type), expected) {
                errors.push(format!(
                    "{}: document type does not match its location; expected '{}'",
                    path.display(),
                    expected
                ));
            }
        }

        let components: Vec<&str> = relative
            .components()
            .filter_map(|component| match component {
                std::path::Component::Normal(value) => value.to_str(),
                _ => None,
            })
            .collect();
        if components.first().copied() == Some("projects") && components.len() >= 2 {
            if parsed.metadata["project"].as_str() != Some(components[1]) {
                errors.push(format!(
                    "{}: frontmatter project does not match the containing project directory",
                    path.display()
                ));
            }
        }

        let document_warnings = relative_warnings(root, document_warnings.warnings);
        warnings.extend(document_warnings.iter().cloned());

        if !errors.is_empty() {
            skipped_documents += 1;
            warnings.extend(
                errors
                    .into_iter()
                    .map(|error| format!("invalid document skipped: {error}")),
            );
            continue;
        }

        let title = match parsed.metadata["title"].as_str() {
            Some(title) if !title.trim().is_empty() => title.to_string(),
            _ => {
                skipped_documents += 1;
                warnings.push(format!(
                    "{}: document has no usable title; file was skipped",
                    path_text
                ));
                continue;
            }
        };
        let tags = parsed.metadata["tags"]
            .as_array()
            .map(|values| {
                values
                    .iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .unwrap_or_default();
        let project = parsed.metadata["project"]
            .as_str()
            .unwrap_or("")
            .to_string();
        let warnings_json = serde_json::to_string(&document_warnings)
            .map_err(|error| format!("cannot serialize cached search warnings: {error}"))?;

        valid_paths.insert(path_text.clone());
        documents.push(SearchDocument {
            path: path_text,
            title,
            body: parsed.body,
            tags,
            project,
            doc_type: doc_type.to_string(),
            fingerprint: document_fingerprint,
            modified_ns,
            byte_len,
            warnings_json,
        });
    }

    let mut warnings = relative_warnings(root, warnings);
    warnings.sort();
    warnings.dedup();
    documents.sort_by(|left, right| left.path.cmp(&right.path));
    Ok((
        documents,
        warnings,
        skipped_documents,
        valid_paths,
        scan_complete,
    ))
}

fn sync_index(
    connection: &mut Connection,
    documents: &[SearchDocument],
    valid_paths: &HashSet<String>,
    force_rebuild: bool,
    scan_complete: bool,
) -> Result<SyncStats, String> {
    let transaction = connection
        .transaction()
        .map_err(|error| format!("cannot start search-index transaction: {error}"))?;
    let mut stats = SyncStats::default();

    if force_rebuild && scan_complete {
        transaction
            .execute("DELETE FROM documents_fts", [])
            .map_err(|error| format!("cannot clear FTS5 index: {error}"))?;
        transaction
            .execute("DELETE FROM documents", [])
            .map_err(|error| format!("cannot clear search document metadata: {error}"))?;
    }

    for document in documents {
        let existing: Option<(i64, String, i64, i64, String)> = transaction
            .query_row(
                "SELECT id, fingerprint, modified_ns, byte_len, warnings
                 FROM documents WHERE path = ?1",
                [&document.path],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                    ))
                },
            )
            .optional()
            .map_err(|error| format!("cannot inspect indexed document: {error}"))?;

        let row_id = match existing {
            Some((row_id, old_fingerprint, old_modified, old_length, old_warnings))
                if old_fingerprint == document.fingerprint =>
            {
                if old_modified != document.modified_ns
                    || old_length != document.byte_len
                    || old_warnings != document.warnings_json
                {
                    transaction
                        .execute(
                            "UPDATE documents
                             SET modified_ns = ?1, byte_len = ?2, warnings = ?3
                             WHERE id = ?4",
                            params![
                                document.modified_ns,
                                document.byte_len,
                                document.warnings_json,
                                row_id
                            ],
                        )
                        .map_err(|error| {
                            format!("cannot update indexed document metadata: {error}")
                        })?;
                }
                continue;
            }
            Some((row_id, _, _, _, _)) => {
                transaction
                    .execute("DELETE FROM documents_fts WHERE rowid = ?1", [row_id])
                    .map_err(|error| format!("cannot remove stale FTS row: {error}"))?;
                transaction
                    .execute(
                        "UPDATE documents
                         SET title = ?1, body = ?2, tags = ?3, project = ?4,
                             doc_type = ?5, fingerprint = ?6, modified_ns = ?7,
                             byte_len = ?8, warnings = ?9
                         WHERE id = ?10",
                        params![
                            document.title,
                            document.body,
                            document.tags,
                            document.project,
                            document.doc_type,
                            document.fingerprint,
                            document.modified_ns,
                            document.byte_len,
                            document.warnings_json,
                            row_id
                        ],
                    )
                    .map_err(|error| format!("cannot update indexed document: {error}"))?;
                stats.updated_documents += 1;
                row_id
            }
            None => {
                transaction
                    .execute(
                        "INSERT INTO documents
                         (path, title, body, tags, project, doc_type, fingerprint,
                          modified_ns, byte_len, warnings)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                        params![
                            document.path,
                            document.title,
                            document.body,
                            document.tags,
                            document.project,
                            document.doc_type,
                            document.fingerprint,
                            document.modified_ns,
                            document.byte_len,
                            document.warnings_json
                        ],
                    )
                    .map_err(|error| format!("cannot add indexed document: {error}"))?;
                stats.updated_documents += 1;
                transaction.last_insert_rowid()
            }
        };

        transaction
            .execute(
                "INSERT INTO documents_fts (rowid, title, body, tags, project)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    row_id,
                    document.title,
                    document.body,
                    document.tags,
                    document.project
                ],
            )
            .map_err(|error| format!("cannot add FTS5 document: {error}"))?;
    }

    let indexed_rows: Vec<(i64, String)> = {
        let mut statement = transaction
            .prepare("SELECT id, path FROM documents")
            .map_err(|error| format!("cannot list indexed documents: {error}"))?;
        let rows = statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .map_err(|error| format!("cannot read indexed document list: {error}"))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|error| format!("cannot collect indexed document list: {error}"))?
    };

    for (row_id, path) in indexed_rows {
        if scan_complete && !valid_paths.contains(&path) {
            transaction
                .execute("DELETE FROM documents_fts WHERE rowid = ?1", [row_id])
                .map_err(|error| format!("cannot remove deleted document from FTS5: {error}"))?;
            transaction
                .execute("DELETE FROM documents WHERE id = ?1", [row_id])
                .map_err(|error| format!("cannot remove deleted document metadata: {error}"))?;
            stats.removed_documents += 1;
        }
    }

    stats.indexed_documents = transaction
        .query_row("SELECT count(*) FROM documents", [], |row| {
            row.get::<_, i64>(0)
        })
        .map_err(|error| format!("cannot count indexed documents: {error}"))?
        as usize;
    transaction
        .commit()
        .map_err(|error| format!("cannot commit search-index update: {error}"))?;
    Ok(stats)
}

fn match_expression(query: &str) -> Result<String, String> {
    let terms: Vec<&str> = query
        .split(|character: char| !character.is_alphanumeric())
        .filter(|term| !term.is_empty())
        .collect();
    if terms.is_empty() {
        return Err(
            "search query contains no searchable terms; provide letters or numbers".to_string(),
        );
    }

    // Every term is quoted and passed as a bound SQL value. Operators,
    // quotes, parentheses and SQL text supplied by the user remain literal.
    Ok(terms
        .into_iter()
        .map(|term| format!("\"{}\"", term.replace('"', "\"\"")))
        .collect::<Vec<_>>()
        .join(" OR "))
}

fn validate_filters(
    project: Option<&str>,
    doc_type: Option<&str>,
    limit: usize,
) -> Result<(), String> {
    if let Some(project) = project {
        if project.is_empty() || super::slugify(project) != project {
            return Err(format!(
                "project filter '{}' must be lowercase ASCII kebab-case",
                project
            ));
        }
    }
    if let Some(doc_type) = doc_type {
        if !SUPPORTED_DOCUMENT_TYPES.contains(&doc_type) {
            return Err(format!(
                "unsupported document type filter '{}'; use one of the eight official types",
                doc_type
            ));
        }
    }
    if !(1..=MAX_SEARCH_LIMIT).contains(&limit) {
        return Err(format!(
            "search limit must be between 1 and {MAX_SEARCH_LIMIT}"
        ));
    }
    Ok(())
}

fn validate_type_filters(types: Option<&[String]>) -> Result<(), String> {
    if let Some(types) = types {
        if types.is_empty() || types.len() > SUPPORTED_DOCUMENT_TYPES.len() {
            return Err("types must contain between 1 and 8 supported document types".to_string());
        }
        let mut seen = HashSet::new();
        for doc_type in types {
            if !SUPPORTED_DOCUMENT_TYPES.contains(&doc_type.as_str()) {
                return Err(format!("unsupported document type '{doc_type}'"));
            }
            if !seen.insert(doc_type) {
                return Err(format!("duplicate document type '{doc_type}'"));
            }
        }
    }
    Ok(())
}

fn query_search_results(
    connection: &Connection,
    expression: &str,
    project: Option<&str>,
    types_filter: Option<&str>,
    limit: usize,
) -> Result<Vec<SearchResult>, String> {
    let mut statement = connection
        .prepare(
            "SELECT d.path, d.title, d.doc_type, d.project, d.tags,
                    snippet(documents_fts, -1, '', '', ' … ', 20)
             FROM documents_fts
             JOIN documents AS d ON d.id = documents_fts.rowid
             WHERE documents_fts MATCH ?1
               AND (?2 IS NULL OR d.project = ?2)
               AND (?3 IS NULL OR instr(?3, '|' || d.doc_type || '|') > 0)
             ORDER BY bm25(documents_fts, 8.0, 1.0, 3.0, 2.0), d.path
             LIMIT ?4",
        )
        .map_err(|error| format!("cannot prepare FTS5 search: {error}"))?;

    let rows = statement
        .query_map(
            params![expression, project, types_filter, limit as i64],
            |row| {
                let tags_text: String = row.get(4)?;
                Ok(SearchResult {
                    path: row.get(0)?,
                    title: row.get(1)?,
                    doc_type: row.get(2)?,
                    project: match row.get::<_, String>(3)?.as_str() {
                        "" => None,
                        value => Some(value.to_string()),
                    },
                    tags: tags_text
                        .split_whitespace()
                        .filter(|tag| !tag.is_empty())
                        .map(str::to_string)
                        .collect(),
                    snippet: row.get(5)?,
                })
            },
        )
        .map_err(|error| format!("FTS5 search failed: {error}"))?;

    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("cannot read FTS5 search results: {error}"))
}

pub fn run_search(
    root: &Path,
    query: &str,
    project: Option<&str>,
    doc_type: Option<&str>,
    limit: usize,
) -> Result<SearchReport, String> {
    crate::import::ensure_no_pending_import(root, "search")?;
    let expression = match_expression(query)?;
    validate_filters(project, doc_type, limit)?;

    let (mut connection, index_rebuilt, index_warnings) = open_index(root)?;
    let (documents, mut warnings, skipped_documents, valid_paths, scan_complete) =
        collect_search_documents(root, &connection, false, None)?;
    warnings.extend(index_warnings);
    let stats = sync_index(
        &mut connection,
        &documents,
        &valid_paths,
        false,
        scan_complete,
    )?;
    let types_filter = doc_type.map(|value| format!("|{value}|"));
    let results = query_search_results(
        &connection,
        &expression,
        project,
        types_filter.as_deref(),
        limit,
    )?;
    warnings.sort();
    warnings.dedup();

    Ok(SearchReport {
        query: query.to_string(),
        index_schema_version: INDEX_SCHEMA_VERSION,
        project: project.map(str::to_string),
        doc_type: doc_type.map(str::to_string),
        limit,
        indexed_documents: stats.indexed_documents,
        skipped_documents,
        scan_complete,
        updated_documents: stats.updated_documents,
        removed_documents: stats.removed_documents,
        index_rebuilt,
        results,
        warnings,
    })
}

/// Search without touching the instance filesystem. The temporary FTS5 index
/// exists only in memory and is rebuilt from bounded Markdown reads per call.
pub fn run_search_readonly(
    root: &Path,
    query: &str,
    project: Option<&str>,
    types: Option<&[String]>,
    limit: usize,
) -> Result<SearchReport, String> {
    const MCP_MAX_FILES: usize = 500;
    const MCP_MAX_TOTAL_BYTES: u64 = 8 * 1024 * 1024;
    const MCP_MAX_FILE_BYTES: u64 = 64 * 1024;

    let expression = match_expression(query)?;
    validate_filters(project, None, limit)?;
    validate_type_filters(types)?;
    let types_filter = types.map(|values| format!("|{}|", values.join("|")));
    let mut connection = Connection::open_in_memory()
        .map_err(|error| format!("cannot create in-memory MCP search index: {error}"))?;
    connection
        .busy_timeout(std::time::Duration::from_secs(5))
        .map_err(|error| format!("cannot configure in-memory MCP search index: {error}"))?;
    initialize_schema(&connection, "in-memory MCP search index")?;

    let (documents, mut warnings, skipped_documents, valid_paths, scan_complete) =
        collect_search_documents(
            root,
            &connection,
            true,
            Some((MCP_MAX_FILES, MCP_MAX_TOTAL_BYTES, MCP_MAX_FILE_BYTES)),
        )?;
    let stats = sync_index(
        &mut connection,
        &documents,
        &valid_paths,
        true,
        scan_complete,
    )?;
    let results = query_search_results(
        &connection,
        &expression,
        project,
        types_filter.as_deref(),
        limit,
    )?;
    warnings.sort();
    warnings.dedup();

    Ok(SearchReport {
        query: query.to_string(),
        index_schema_version: INDEX_SCHEMA_VERSION,
        project: project.map(str::to_string),
        doc_type: None,
        limit,
        indexed_documents: stats.indexed_documents,
        skipped_documents,
        scan_complete,
        updated_documents: stats.updated_documents,
        removed_documents: stats.removed_documents,
        index_rebuilt: false,
        results,
        warnings,
    })
}

pub fn rebuild_index(root: &Path) -> Result<RebuildReport, String> {
    crate::import::ensure_no_pending_import(root, "index rebuild")?;
    let (mut connection, _was_created_or_repaired, index_warnings) = open_index(root)?;
    let (documents, mut warnings, skipped_documents, valid_paths, scan_complete) =
        collect_search_documents(root, &connection, true, None)?;
    warnings.extend(index_warnings);
    let stats = sync_index(
        &mut connection,
        &documents,
        &valid_paths,
        true,
        scan_complete,
    )?;
    warnings.sort();
    warnings.dedup();

    Ok(RebuildReport {
        index_path: INDEX_RELATIVE_PATH.to_string(),
        index_schema_version: INDEX_SCHEMA_VERSION,
        indexed_documents: stats.indexed_documents,
        skipped_documents,
        scan_complete,
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{make_metadata, render_document};
    use serde_json::json;
    use tempfile::tempdir;

    fn test_root(root: &Path) {
        for directory in ["inbox", "projects", "reference", "archive", ".engcrate"] {
            fs::create_dir_all(root.join(directory)).unwrap();
        }

        let marker = crate::InstanceMarker {
            format_version: 1,
            instance_id: uuid::Uuid::new_v4().to_string(),
            created_at: crate::now_rfc3339().unwrap(),
            preferred_language: None,
        };

        fs::write(
            root.join(".engcrate/instance.json"),
            serde_json::to_vec(&marker).unwrap(),
        )
        .unwrap();
    }

    fn write_document(
        root: &Path,
        relative: &str,
        doc_type: &str,
        title: &str,
        body: &str,
        project: Option<&str>,
        tags: &[&str],
    ) {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let timestamp = "2026-01-01T00:00:00Z";
        let mut metadata = make_metadata(doc_type, title, project, None, None, timestamp);
        metadata["tags"] = json!(tags);
        let content = render_document(&metadata, body).unwrap();
        fs::write(path, content).unwrap();
    }

    #[test]
    fn search_matches_case_and_removes_portuguese_diacritics() {
        let temp = tempdir().unwrap();
        test_root(temp.path());
        write_document(
            temp.path(),
            "inbox/cafe.md",
            "capture",
            "Café da conexão",
            "Documento fictício sobre conexão de banco de dados.",
            None,
            &["banco"],
        );

        let report = run_search(temp.path(), "CAFE CONEXAO", None, None, 10).unwrap();
        assert_eq!(report.results.len(), 1);
        assert_eq!(report.results[0].path, "inbox/cafe.md");
    }

    #[test]
    fn deleted_and_corrupt_indexes_are_recreated_automatically() {
        let temp = tempdir().unwrap();
        test_root(temp.path());
        write_document(
            temp.path(),
            "inbox/index.md",
            "capture",
            "Índice de teste",
            "Conteúdo fictício regenerável.",
            None,
            &[],
        );

        let first = run_search(temp.path(), "regeneravel", None, None, 10).unwrap();
        assert!(first.index_rebuilt);
        assert_eq!(first.results.len(), 1);

        let database = temp.path().join(INDEX_RELATIVE_PATH);
        fs::remove_file(&database).unwrap();
        let after_delete = run_search(temp.path(), "regeneravel", None, None, 10).unwrap();
        assert!(after_delete.index_rebuilt);
        assert_eq!(after_delete.results.len(), 1);

        fs::write(&database, b"not a sqlite database").unwrap();
        let after_corruption = run_search(temp.path(), "regeneravel", None, None, 10).unwrap();
        assert!(after_corruption.index_rebuilt);
        assert_eq!(after_corruption.results.len(), 1);
    }

    #[test]
    fn external_markdown_edits_are_detected_incrementally() {
        let temp = tempdir().unwrap();
        test_root(temp.path());
        write_document(
            temp.path(),
            "inbox/manual-edit.md",
            "capture",
            "Nota fictícia",
            "Conteúdo antigo de teste.",
            None,
            &[],
        );
        let before = run_search(temp.path(), "zebraficticia", None, None, 10).unwrap();
        assert!(before.results.is_empty());

        write_document(
            temp.path(),
            "inbox/manual-edit.md",
            "capture",
            "Nota fictícia",
            "Conteúdo novo zebraficticia atualizado fora da CLI.",
            None,
            &[],
        );
        let after = run_search(temp.path(), "zebraficticia", None, None, 10).unwrap();
        assert_eq!(after.results.len(), 1);
        assert_eq!(after.updated_documents, 1);
    }

    #[test]
    fn detects_same_size_markdown_edit_with_preserved_modification_time() {
        let temp = tempdir().unwrap();
        test_root(temp.path());
        let relative = "inbox/preserved-metadata.md";
        write_document(
            temp.path(),
            relative,
            "capture",
            "Preserved metadata fixture",
            "redwoodtree",
            None,
            &[],
        );

        let before = run_search(temp.path(), "redwoodtree", None, None, 10).unwrap();
        assert_eq!(before.results.len(), 1);

        let path = temp.path().join(relative);
        let original_modified = fs::metadata(&path).unwrap().modified().unwrap();
        let original = fs::read_to_string(&path).unwrap();
        let updated = original.replace("redwoodtree", "blueoakleaf");
        assert_eq!(original.len(), updated.len());
        fs::write(&path, updated).unwrap();

        let file = fs::OpenOptions::new().write(true).open(&path).unwrap();
        file.set_times(std::fs::FileTimes::new().set_modified(original_modified))
            .unwrap();
        assert_eq!(
            fs::metadata(&path).unwrap().modified().unwrap(),
            original_modified
        );

        let after = run_search(temp.path(), "blueoakleaf", None, None, 10).unwrap();
        assert_eq!(after.results.len(), 1);
        assert_eq!(after.updated_documents, 1);

        let stale = run_search(temp.path(), "redwoodtree", None, None, 10).unwrap();
        assert!(stale.results.is_empty());
    }

    #[test]
    fn search_filters_by_project_and_type_and_weights_titles() {
        let temp = tempdir().unwrap();
        test_root(temp.path());
        write_document(
            temp.path(),
            "projects/orbit-ledger/state.md",
            "project-state",
            "Orbit Ledger",
            "Fictional project status.",
            Some("orbit-ledger"),
            &[],
        );
        write_document(
            temp.path(),
            "projects/orbit-ledger/notes/architecture.md",
            "project-note",
            "Vector ranking architecture",
            "A short note about a query.",
            Some("orbit-ledger"),
            &["fts5"],
        );
        write_document(
            temp.path(),
            "inbox/other.md",
            "capture",
            "General note",
            "Vector appears in this body several times: vector vector vector vector vector vector.",
            None,
            &[],
        );

        let filtered = run_search(
            temp.path(),
            "vector",
            Some("orbit-ledger"),
            Some("project-note"),
            10,
        )
        .unwrap();
        assert_eq!(filtered.results.len(), 1);
        assert_eq!(
            filtered.results[0].path,
            "projects/orbit-ledger/notes/architecture.md"
        );

        let ranked = run_search(temp.path(), "vector", None, None, 10).unwrap();
        assert_eq!(
            ranked.results[0].path,
            "projects/orbit-ledger/notes/architecture.md"
        );
    }

    #[test]
    fn empty_and_hostile_queries_are_handled_without_sql_execution() {
        let temp = tempdir().unwrap();
        test_root(temp.path());
        write_document(
            temp.path(),
            "inbox/safe.md",
            "capture",
            "Safe note",
            "Fictional alpha content.",
            None,
            &[],
        );

        assert!(run_search(temp.path(), " !!! ", None, None, 10).is_err());
        let hostile = run_search(
            temp.path(),
            r#"alpha") OR 1=1; DROP TABLE documents_fts --"#,
            None,
            None,
            10,
        )
        .unwrap();
        assert_eq!(hostile.results.len(), 1);
        assert_eq!(hostile.results[0].path, "inbox/safe.md");

        let normal = run_search(temp.path(), "alpha", None, None, 10).unwrap();
        assert_eq!(normal.results.len(), 1);
    }

    #[test]
    fn deleted_and_newly_invalid_documents_are_removed_incrementally() {
        let temp = tempdir().unwrap();
        test_root(temp.path());
        let relative = "inbox/remove-me.md";
        write_document(
            temp.path(),
            relative,
            "capture",
            "Temporary fictional record",
            "uniqueghostterm exists only here.",
            None,
            &[],
        );

        let indexed = run_search(temp.path(), "uniqueghostterm", None, None, 10).unwrap();
        assert_eq!(indexed.results.len(), 1);

        fs::remove_file(temp.path().join(relative)).unwrap();
        let deleted = run_search(temp.path(), "uniqueghostterm", None, None, 10).unwrap();
        assert!(deleted.results.is_empty());
        assert_eq!(deleted.removed_documents, 1);

        write_document(
            temp.path(),
            relative,
            "capture",
            "Another fictional record",
            "uniqueinvalidterm exists only here.",
            None,
            &[],
        );
        let valid = run_search(temp.path(), "uniqueinvalidterm", None, None, 10).unwrap();
        assert_eq!(valid.results.len(), 1);

        fs::write(
            temp.path().join(relative),
            "---\ntype: capture\ntitle: Broken\n---\nmalformed fixture\n",
        )
        .unwrap();
        let invalid = run_search(temp.path(), "uniqueinvalidterm", None, None, 10).unwrap();
        assert!(invalid.results.is_empty());
        assert_eq!(invalid.removed_documents, 1);
        assert!(invalid
            .warnings
            .iter()
            .any(|warning| warning.contains("invalid document skipped")));
    }

    #[test]
    fn searches_tags_and_project_metadata() {
        let temp = tempdir().unwrap();
        test_root(temp.path());
        write_document(
            temp.path(),
            "projects/orbit-ledger/notes/metadata-only.md",
            "project-note",
            "Neutral fictional title",
            "Body text contains no matching search tokens.",
            Some("orbit-ledger"),
            &["tagneedle"],
        );

        let tag_match = run_search(temp.path(), "tagneedle", None, None, 10).unwrap();
        assert_eq!(tag_match.results.len(), 1);

        let project_match = run_search(temp.path(), "orbit ledger", None, None, 10).unwrap();
        assert!(project_match
            .results
            .iter()
            .any(|result| result.path == "projects/orbit-ledger/notes/metadata-only.md"));
    }

    #[test]
    fn incompatible_index_schema_is_rebuilt() {
        let temp = tempdir().unwrap();
        test_root(temp.path());
        write_document(
            temp.path(),
            "inbox/schema-version.md",
            "capture",
            "Schema version fixture",
            "uniqueversionedterm appears here.",
            None,
            &[],
        );

        let first = run_search(temp.path(), "uniqueversionedterm", None, None, 10).unwrap();
        assert_eq!(first.results.len(), 1);
        let database = temp.path().join(INDEX_RELATIVE_PATH);
        let connection = Connection::open(&database).unwrap();
        connection
            .execute_batch("PRAGMA user_version = 99;")
            .unwrap();
        drop(connection);

        let rebuilt = run_search(temp.path(), "uniqueversionedterm", None, None, 10).unwrap();
        assert!(rebuilt.index_rebuilt);
        assert_eq!(rebuilt.results.len(), 1);
        assert_eq!(rebuilt.index_schema_version, INDEX_SCHEMA_VERSION);
    }

    #[cfg(unix)]
    #[test]
    fn refuses_index_symlink_without_touching_external_file() {
        use std::os::unix::fs::symlink;

        let temp = tempdir().unwrap();
        test_root(temp.path());
        let external = temp.path().join("outside-index.sqlite");
        fs::write(&external, b"external sentinel").unwrap();
        let link = temp.path().join(INDEX_RELATIVE_PATH);
        symlink(&external, &link).unwrap();

        let error = run_search(temp.path(), "anything", None, None, 10).unwrap_err();
        assert!(error.contains("is a symlink"));
        assert_eq!(fs::read(&external).unwrap(), b"external sentinel");
    }

    #[cfg(unix)]
    #[test]
    fn refuses_sqlite_sidecar_symlink_without_touching_external_file() {
        use std::os::unix::fs::symlink;

        let temp = tempdir().unwrap();
        test_root(temp.path());
        write_document(
            temp.path(),
            "inbox/sidecar-test.md",
            "capture",
            "Fictional sidecar fixture",
            "unique-sidecar-token",
            None,
            &[],
        );
        let first = run_search(temp.path(), "unique-sidecar-token", None, None, 10).unwrap();
        assert_eq!(first.results.len(), 1);

        let external = temp.path().join("outside-wal");
        fs::write(&external, b"external sidecar sentinel").unwrap();
        let sidecar = temp.path().join(format!("{INDEX_RELATIVE_PATH}-wal"));
        symlink(&external, &sidecar).unwrap();

        let error = run_search(temp.path(), "unique-sidecar-token", None, None, 10).unwrap_err();
        assert!(error.contains("sidecar must not be a symlink"));
        assert_eq!(fs::read(&external).unwrap(), b"external sidecar sentinel");
    }

    #[test]
    fn versioned_fictional_corpus_meets_recall_at_ten_target() {
        let temp = tempdir().unwrap();
        test_root(temp.path());
        let corpus: Value =
            serde_json::from_str(include_str!("../tests/fixtures/search/corpus.json")).unwrap();
        let mut projects = HashSet::new();

        for document in corpus["documents"].as_array().unwrap() {
            let relative = document["path"].as_str().unwrap();
            let project = document["project"].as_str();
            if let Some(project) = project {
                if projects.insert(project.to_string()) {
                    write_document(
                        temp.path(),
                        &format!("projects/{project}/state.md"),
                        "project-state",
                        project,
                        "Projeto totalmente fictício usado somente no corpus de testes.",
                        Some(project),
                        &[],
                    );
                }
            }
            let doc_type = document["type"].as_str().unwrap();
            let title = document["title"].as_str().unwrap();
            let body = document["body"].as_str().unwrap();
            let tags: Vec<&str> = document["tags"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(Value::as_str)
                .collect();
            let status = document["status"].as_str();
            let timestamp = "2026-01-01T00:00:00Z";
            let mut metadata = make_metadata(doc_type, title, project, status, None, timestamp);
            metadata["tags"] = json!(tags);
            let content = render_document(&metadata, body).unwrap();
            let path = temp.path().join(relative);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, content).unwrap();
        }

        let mut relevant_total = 0usize;
        let mut relevant_found = 0usize;
        for evaluation in corpus["queries"].as_array().unwrap() {
            let query = evaluation["query"].as_str().unwrap();
            let relevant: HashSet<&str> = evaluation["relevant"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(Value::as_str)
                .collect();
            relevant_total += relevant.len();
            let report = run_search(temp.path(), query, None, None, 10).unwrap();
            for result in report.results {
                if relevant.contains(result.path.as_str()) {
                    relevant_found += 1;
                }
            }
        }

        let recall_at_10 = relevant_found as f64 / relevant_total as f64;
        eprintln!(
            "fictional search corpus: recall@10 = {relevant_found}/{relevant_total} = {recall_at_10:.3}"
        );
        assert!(
            recall_at_10 >= 0.90,
            "recall@10 {recall_at_10:.3} is below the required 0.90"
        );
    }
}
