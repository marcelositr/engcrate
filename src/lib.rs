use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;
use tempfile::NamedTempFile;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use uuid::Uuid;

pub(crate) mod attachment;
pub mod export;
pub mod import;
pub mod knowledge;
pub mod mcp;
pub mod search;

pub const DOCUMENT_SCHEMA: &str = include_str!("../schemas/document.schema.json");
pub const INSTANCE_SCHEMA: &str = include_str!("../schemas/instance.schema.json");
pub const REGISTRY_SCHEMA: &str = include_str!("../schemas/registry.schema.json");

static DOCUMENT_VALIDATOR: OnceLock<Result<jsonschema::Validator, String>> = OnceLock::new();
static INSTANCE_VALIDATOR: OnceLock<Result<jsonschema::Validator, String>> = OnceLock::new();
static REGISTRY_VALIDATOR: OnceLock<Result<jsonschema::Validator, String>> = OnceLock::new();

#[derive(Debug, Clone)]
pub struct ParsedDocument {
    pub metadata: Value,
    pub body: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Registry {
    pub registry_version: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_instance_id: Option<String>,
    pub instances: Vec<RegistryEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistryEntry {
    pub instance_id: String,
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstanceMarker {
    pub format_version: u8,
    pub instance_id: String,
    pub created_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preferred_language: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ResolvedInstance {
    pub root: PathBuf,
    pub marker: InstanceMarker,
    pub source: &'static str,
}

#[derive(Debug, Default)]
pub struct ValidationReport {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub checked_files: usize,
}

pub fn rfc3339_timestamp_nanos(value: &str) -> Option<i128> {
    OffsetDateTime::parse(value, &Rfc3339)
        .ok()
        .map(|timestamp| timestamp.unix_timestamp_nanos())
}

pub fn now_rfc3339() -> Result<String, String> {
    OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .map_err(|e| format!("could not format UTC timestamp: {e}"))
}

pub fn parse_frontmatter(input: &str, path: &Path) -> Result<ParsedDocument, String> {
    let first_end = input.find('\n').ok_or_else(|| {
        format!(
            "{}:1: missing YAML frontmatter delimiter; add --- on the first line",
            path.display()
        )
    })?;
    if input[..first_end].trim_end_matches('\r') != "---" {
        return Err(format!(
            "{}:1: missing YAML frontmatter; start the file with ---",
            path.display()
        ));
    }
    let mut cursor = first_end + 1;
    let mut yaml_end = None;
    let mut body_start = None;
    while cursor <= input.len() {
        let line_end = input[cursor..]
            .find('\n')
            .map(|n| cursor + n)
            .unwrap_or(input.len());
        let line = input[cursor..line_end].trim_end_matches('\r');
        if line == "---" {
            yaml_end = Some(cursor);
            body_start = Some(if line_end < input.len() {
                line_end + 1
            } else {
                line_end
            });
            break;
        }
        if line_end == input.len() {
            break;
        }
        cursor = line_end + 1;
    }
    let yaml_end = yaml_end.ok_or_else(|| {
        format!(
            "{}: frontmatter has no closing --- delimiter",
            path.display()
        )
    })?;
    let yaml = &input[first_end + 1..yaml_end];
    let options = serde_saphyr::options! {
        strict_booleans: true,
        leading_zero_numbers_as_strings: true,
        no_schema: true,
        duplicate_keys: serde_saphyr::DuplicateKeyPolicy::Error,
        merge_keys: serde_saphyr::MergeKeyPolicy::Merge,
        reject_unsupported_tags: true,
        ignore_binary_tag_for_string: true,
    };
    let metadata: Value = serde_saphyr::from_str_with_options(yaml, options).map_err(|e| {
        let line = e.location().map(|location| location.line()).unwrap_or(1);
        format!(
            "{}:{}: invalid YAML frontmatter: {}; correct the YAML syntax",
            path.display(),
            line + 1,
            e
        )
    })?;
    if !metadata.is_object() {
        return Err(format!(
            "{}: frontmatter must be a YAML mapping; use key: value fields",
            path.display()
        ));
    }
    let mut body_start = body_start.unwrap_or(input.len());
    if input[body_start..].starts_with("\r\n") {
        body_start += 2;
    } else if input[body_start..].starts_with('\n') {
        body_start += 1;
    }
    Ok(ParsedDocument {
        metadata,
        body: input[body_start..].to_string(),
    })
}

fn compile_schema_validator(schema_text: &str) -> Result<jsonschema::Validator, String> {
    let schema: Value = serde_json::from_str(schema_text)
        .map_err(|error| format!("embedded schema is invalid: {error}"))?;
    jsonschema::draft202012::options()
        .with_format("uuid", |value| {
            Uuid::parse_str(value)
                .map(|parsed| value.eq_ignore_ascii_case(&parsed.to_string()))
                .unwrap_or(false)
        })
        .should_validate_formats(true)
        .build(&schema)
        .map_err(|error| format!("could not compile Draft 2020-12 schema: {error}"))
}

fn validate_with_compiled_schema(
    instance: &Value,
    label: &str,
    compiled: &Result<jsonschema::Validator, String>,
) -> Result<(), Vec<String>> {
    let validator = compiled
        .as_ref()
        .map_err(|error| vec![format!("{label}: {error}")])?;
    let errors: Vec<String> = validator
        .iter_errors(instance)
        .map(|error| format!("{label}: {error}"))
        .collect();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

pub fn validate_json_schema(
    instance: &Value,
    schema_text: &str,
    label: &str,
) -> Result<(), Vec<String>> {
    if schema_text == DOCUMENT_SCHEMA {
        let compiled = DOCUMENT_VALIDATOR.get_or_init(|| compile_schema_validator(DOCUMENT_SCHEMA));
        return validate_with_compiled_schema(instance, label, compiled);
    }
    if schema_text == INSTANCE_SCHEMA {
        let compiled = INSTANCE_VALIDATOR.get_or_init(|| compile_schema_validator(INSTANCE_SCHEMA));
        return validate_with_compiled_schema(instance, label, compiled);
    }
    if schema_text == REGISTRY_SCHEMA {
        let compiled = REGISTRY_VALIDATOR.get_or_init(|| compile_schema_validator(REGISTRY_SCHEMA));
        return validate_with_compiled_schema(instance, label, compiled);
    }

    let compiled = compile_schema_validator(schema_text);
    validate_with_compiled_schema(instance, label, &compiled)
}

pub fn validate_document(parsed: &ParsedDocument, path: &Path) -> Vec<String> {
    validate_json_schema(
        &parsed.metadata,
        DOCUMENT_SCHEMA,
        &path.display().to_string(),
    )
    .err()
    .unwrap_or_default()
    .into_iter()
    .map(|error| format!("{error}; correct the frontmatter to match schemas/document.schema.json"))
    .collect()
}

pub fn split_editor_command(input: &str) -> Result<Vec<String>, String> {
    let mut arguments = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut escaped = false;
    let mut token_started = false;

    for character in input.chars() {
        if escaped {
            if quote == Some('"') && character != '"' && character != '\\' {
                current.push('\\');
            }
            current.push(character);
            escaped = false;
            token_started = true;
            continue;
        }

        match quote {
            Some(active_quote) => match character {
                c if c == active_quote => quote = None,
                '\\' if active_quote == '"' => escaped = true,
                _ => current.push(character),
            },
            None => match character {
                '\\' => escaped = true,
                '"' | '\'' => {
                    quote = Some(character);
                    token_started = true;
                }
                c if c.is_whitespace() => {
                    if token_started {
                        arguments.push(std::mem::take(&mut current));
                        token_started = false;
                    }
                }
                _ => {
                    current.push(character);
                    token_started = true;
                }
            },
        }
    }

    if escaped {
        return Err("editor command ends with an incomplete escape".to_string());
    }
    if quote.is_some() {
        return Err("editor command contains an unmatched quote".to_string());
    }
    if token_started {
        arguments.push(current);
    }
    if arguments.is_empty() {
        return Err("editor command is empty; set VISUAL or EDITOR".to_string());
    }
    Ok(arguments)
}

pub fn slugify(input: &str) -> String {
    let mut output = String::new();
    let mut separator = false;
    for ch in input.chars() {
        let folded = fold_char(ch);
        if folded.is_ascii_alphanumeric() {
            if separator && !output.is_empty() {
                output.push('-');
            }
            output.push(folded.to_ascii_lowercase());
            separator = false;
        } else if !output.is_empty() {
            separator = true;
        }
    }
    output.trim_matches('-').to_string()
}

fn fold_char(ch: char) -> char {
    match ch {
        'á' | 'à' | 'â' | 'ã' | 'ä' | 'Á' | 'À' | 'Â' | 'Ã' | 'Ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' | 'Í' | 'Ì' | 'Î' | 'Ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' | 'Ú' | 'Ù' | 'Û' | 'Ü' => 'u',
        'ç' | 'Ç' => 'c',
        'ñ' | 'Ñ' => 'n',
        'ý' | 'ÿ' | 'Ý' => 'y',
        _ => ch,
    }
}

pub fn first_nonempty_line(body: &str) -> Option<String> {
    body.lines()
        .find(|line| !line.trim().is_empty())
        .map(|line| line.trim().to_string())
}

pub fn render_document(metadata: &Value, body: &str) -> Result<String, String> {
    let options = serde_saphyr::ser_options! {
        yaml_12: true,
        no_lang_directive: true,
    };
    let yaml = serde_saphyr::to_string_with_options(metadata, options)
        .map_err(|e| format!("could not serialize frontmatter: {e}"))?;
    Ok(format!("---\n{}---\n\n{}", yaml, body))
}

pub fn make_metadata(
    kind: &str,
    title: &str,
    project: Option<&str>,
    status: Option<&str>,
    id: Option<&str>,
    timestamp: &str,
) -> Value {
    let mut value = json!({
        "schema_version": 1, "type": kind, "title": title,
        "created_at": timestamp, "updated_at": timestamp
    });
    if let Some(id) = id {
        value["id"] = json!(id);
    }
    if let Some(project) = project {
        value["project"] = json!(project);
    }
    if let Some(status) = status {
        value["status"] = json!(status);
    }
    value
}

pub fn new_document(
    kind: &str,
    title: &str,
    project: Option<&str>,
    status: Option<&str>,
    body: &str,
) -> Result<String, String> {
    let timestamp = now_rfc3339()?;
    let id = Uuid::new_v4().to_string();
    let metadata = make_metadata(kind, title, project, status, Some(&id), &timestamp);
    validate_json_schema(&metadata, DOCUMENT_SCHEMA, "generated document")
        .map_err(|e| e.join("\n"))?;
    render_document(&metadata, body)
}

pub(crate) fn create_dir_all_durable(path: &Path) -> Result<(), String> {
    let mut missing = Vec::new();
    let mut current = path;
    loop {
        match fs::metadata(current) {
            Ok(metadata) => {
                if !metadata.is_dir() {
                    return Err(format!(
                        "{}: directory path component is not a directory",
                        current.display()
                    ));
                }
                break;
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                missing.push(current.to_path_buf());
                current = current.parent().ok_or_else(|| {
                    format!(
                        "{}: cannot find an existing parent directory",
                        path.display()
                    )
                })?;
            }
            Err(error) => {
                return Err(format!(
                    "{}: cannot inspect directory path: {error}",
                    current.display()
                ));
            }
        }
    }

    fs::create_dir_all(path)
        .map_err(|error| format!("{}: cannot create directory: {error}", path.display()))?;
    for directory in missing.iter().rev() {
        if let Some(parent) = directory.parent() {
            sync_directory(parent)?;
        }
    }
    Ok(())
}

#[cfg(unix)]
pub(crate) fn sync_directory(path: &Path) -> Result<(), String> {
    File::open(path)
        .and_then(|directory| directory.sync_all())
        .map_err(|error| format!("{}: cannot sync directory: {error}", path.display()))
}

#[cfg(not(unix))]
pub(crate) fn sync_directory(_path: &Path) -> Result<(), String> {
    // Directory syncing is not portable through the standard library.
    Ok(())
}

pub fn atomic_write(path: &Path, contents: &[u8], overwrite: bool) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| format!("{}: destination has no parent directory", path.display()))?;
    create_dir_all_durable(parent)?;
    let mut temp = NamedTempFile::new_in(parent).map_err(|e| {
        format!(
            "{}: cannot create temporary file for atomic write: {e}",
            path.display()
        )
    })?;
    temp.write_all(contents)
        .map_err(|e| format!("{}: cannot write temporary file: {e}", path.display()))?;
    temp.as_file()
        .sync_all()
        .map_err(|e| format!("{}: cannot sync temporary file: {e}", path.display()))?;
    if overwrite {
        temp.persist(path)
            .map_err(|e| format!("{}: atomic replacement failed: {}", path.display(), e.error))?;
    } else {
        temp.persist_noclobber(path).map_err(|e| {
            format!(
                "{}: destination already exists or cannot be created: {}",
                path.display(),
                e.error
            )
        })?;
    }
    sync_directory(parent).map_err(|error| {
        format!(
            "{}: file was published but its parent directory could not be synced: {error}",
            path.display()
        )
    })?;
    Ok(())
}

pub fn marker_path(root: &Path) -> PathBuf {
    root.join(".engcrate").join("instance.json")
}

const MAX_INSTANCE_MARKER_BYTES: u64 = 64 * 1024;

fn read_utf8_limited(path: &Path, maximum: u64, label: &str) -> Result<String, String> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC | libc::O_NONBLOCK);
    }
    let mut file = options
        .open(path)
        .map_err(|error| format!("{}: cannot open {label}: {error}", path.display()))?;
    let before = file
        .metadata()
        .map_err(|error| format!("{}: cannot inspect {label}: {error}", path.display()))?;
    if before.len() > maximum {
        return Err(format!(
            "{}: {label} exceeds the {maximum}-byte read limit",
            path.display()
        ));
    }
    let mut bytes = Vec::new();
    std::io::Read::by_ref(&mut file)
        .take(maximum.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|error| format!("{}: cannot read {label}: {error}", path.display()))?;
    let after = file
        .metadata()
        .map_err(|error| format!("{}: cannot recheck {label}: {error}", path.display()))?;
    if bytes.len() as u64 > maximum || after.len() > maximum {
        return Err(format!(
            "{}: {label} changed beyond the {maximum}-byte read limit",
            path.display()
        ));
    }
    String::from_utf8(bytes).map_err(|_| format!("{}: {label} is not valid UTF-8", path.display()))
}

pub fn load_marker(root: &Path) -> Result<InstanceMarker, String> {
    let path = marker_path(root);
    let canonical_root = root
        .canonicalize()
        .map_err(|e| format!("{}: cannot resolve instance root: {e}", root.display()))?;
    let metadata_dir = canonical_root.join(".engcrate");
    let metadata = fs::symlink_metadata(&metadata_dir).map_err(|error| {
        format!(
            "{}: cannot inspect generated metadata directory: {error}",
            metadata_dir.display()
        )
    })?;
    if metadata.file_type().is_symlink() {
        return Err(format!(
            "{}: generated metadata directory must not be a symlink; restore a real .engcrate directory inside the instance",
            metadata_dir.display()
        ));
    }
    if !metadata.is_dir() {
        return Err(format!(
            "{}: generated metadata path is not a directory; restore .engcrate",
            metadata_dir.display()
        ));
    }
    let canonical_marker = path.canonicalize()
        .map_err(|e| format!("{}: cannot resolve instance marker: {e}; run engcrate init or register the correct instance", path.display()))?;
    if !canonical_marker.starts_with(&canonical_root) {
        return Err(format!("{}: instance marker resolves outside its root; remove the escaping symlink and restore a regular marker file", path.display()));
    }
    let marker_type = fs::symlink_metadata(&path)
        .map_err(|e| format!("{}: cannot inspect instance marker: {e}", path.display()))?;
    if marker_type.file_type().is_symlink() {
        return Err(format!(
            "{}: instance marker must not be a symlink; replace it with a regular JSON file",
            path.display()
        ));
    }
    let text = read_utf8_limited(&path, MAX_INSTANCE_MARKER_BYTES, "instance marker")
        .map_err(|error| format!("{error}; run engcrate init or register the correct instance"))?;
    let value: Value = serde_json::from_str(&text).map_err(|e| {
        format!(
            "{}: invalid JSON: {e}; restore a valid instance marker",
            path.display()
        )
    })?;
    validate_json_schema(&value, INSTANCE_SCHEMA, &path.display().to_string()).map_err(|e| {
        format!(
            "{}; correct the marker to match schemas/instance.schema.json",
            e.join("\n")
        )
    })?;
    serde_json::from_value(value).map_err(|e| format!("{}: invalid marker: {e}", path.display()))
}

pub fn registry_path() -> Result<PathBuf, String> {
    #[cfg(target_os = "windows")]
    {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .ok_or_else(|| "APPDATA is not set; cannot locate the Engcrate registry".to_string())?;
        return Ok(base.join("Engcrate").join("instances.json"));
    }
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .ok_or_else(|| "HOME is not set; cannot locate the Engcrate registry".to_string())?;
        return Ok(home
            .join("Library")
            .join("Application Support")
            .join("Engcrate")
            .join("instances.json"));
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .ok_or_else(|| {
                "neither XDG_CONFIG_HOME nor HOME is set; cannot locate the Engcrate registry"
                    .to_string()
            })?;
        Ok(base.join("engcrate").join("instances.json"))
    }
}

fn parse_registry_bytes(bytes: &[u8], path: &Path) -> Result<Registry, String> {
    let text = std::str::from_utf8(bytes).map_err(|error| {
        format!(
            "{}: registry is not valid UTF-8: {error}; recover with engcrate instance recover <PATH> after validating an instance",
            path.display()
        )
    })?;
    let value: Value = serde_json::from_str(text).map_err(|error| {
        format!(
            "{}: invalid registry JSON: {error}; recover with engcrate instance recover <PATH> after validating an instance",
            path.display()
        )
    })?;
    validate_json_schema(&value, REGISTRY_SCHEMA, &path.display().to_string()).map_err(
        |errors| {
            format!(
                "{}; recover with engcrate instance recover <PATH> after validating an instance",
                errors.join("\n")
            )
        },
    )?;
    let registry: Registry = serde_json::from_value(value)
        .map_err(|error| format!("{}: invalid registry structure: {error}", path.display()))?;
    let mut ids = std::collections::HashSet::new();
    let mut paths = std::collections::HashSet::new();
    for entry in &registry.instances {
        if !Path::new(&entry.path).is_absolute() {
            return Err(format!("{}: registry path '{}' is not absolute; re-register the instance from its current location or recover it with engcrate instance recover <PATH>", path.display(), entry.path));
        }
        if !ids.insert(entry.instance_id.clone()) {
            return Err(format!(
                "{}: duplicate instance UUID {}; remove the duplicate registry entry or recover with engcrate instance recover <PATH>",
                path.display(),
                entry.instance_id
            ));
        }
        if !paths.insert(entry.path.clone()) {
            return Err(format!(
                "{}: duplicate instance path {}; keep only one registry entry or recover with engcrate instance recover <PATH>",
                path.display(),
                entry.path
            ));
        }
    }
    if let Some(active) = &registry.active_instance_id {
        if !ids.contains(active) {
            return Err(format!(
                "{}: active_instance_id does not exist in instances; select a registered instance or recover with engcrate instance recover <PATH>",
                path.display()
            ));
        }
    }
    Ok(registry)
}

pub fn load_registry() -> Result<Registry, String> {
    let path = registry_path()?;
    match fs::symlink_metadata(&path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(Registry {
                registry_version: 1,
                active_instance_id: None,
                instances: Vec::new(),
            });
        }
        Err(error) => {
            return Err(format!(
                "{}: cannot inspect registry: {error}",
                path.display()
            ));
        }
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => {
            return Err(format!(
                "{}: registry must be a regular file, not a symlink or directory",
                path.display()
            ));
        }
        Ok(_) => {}
    }
    let bytes = fs::read(&path)
        .map_err(|error| format!("{}: cannot read registry: {error}", path.display()))?;
    parse_registry_bytes(&bytes, &path)
}

struct RegistryLock {
    // The OS releases the advisory lock when this file handle is dropped.
    _file: File,
}

fn lock_registry() -> Result<RegistryLock, String> {
    let registry = registry_path()?;
    let parent = registry.parent().ok_or_else(|| {
        format!(
            "{}: registry path has no parent directory",
            registry.display()
        )
    })?;
    fs::create_dir_all(parent).map_err(|error| {
        format!(
            "{}: cannot create registry directory: {error}",
            parent.display()
        )
    })?;
    let filename = registry
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("instances.json");
    let lock_parent = parent.parent().unwrap_or(parent);
    let lock_path = lock_parent.join(format!(".{filename}.lock"));
    let mut options = OpenOptions::new();
    options.read(true).write(true).create(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC | libc::O_NONBLOCK);
    }
    let file = options.open(&lock_path).map_err(|error| {
        format!(
            "{}: cannot open registry lock: {error}",
            lock_path.display()
        )
    })?;
    if !file
        .metadata()
        .map_err(|error| {
            format!(
                "{}: cannot inspect registry lock: {error}",
                lock_path.display()
            )
        })?
        .is_file()
    {
        return Err(format!(
            "{}: registry lock is not a regular file",
            lock_path.display()
        ));
    }
    file.lock().map_err(|error| {
        format!(
            "{}: cannot acquire registry lock: {error}",
            lock_path.display()
        )
    })?;
    Ok(RegistryLock { _file: file })
}

fn save_registry_unlocked(registry: &Registry) -> Result<(), String> {
    let path = registry_path()?;
    let value =
        serde_json::to_value(registry).map_err(|e| format!("cannot serialize registry: {e}"))?;
    validate_json_schema(&value, REGISTRY_SCHEMA, &path.display().to_string())
        .map_err(|e| e.join("\n"))?;
    let bytes =
        serde_json::to_vec_pretty(&value).map_err(|e| format!("cannot serialize registry: {e}"))?;
    atomic_write(&path, &bytes, true)
}

pub fn save_registry(registry: &Registry) -> Result<(), String> {
    let _lock = lock_registry()?;
    save_registry_unlocked(registry)
}

fn create_registry_backup_at(
    registry_path: &Path,
    contents: &[u8],
    backup_path: &Path,
) -> Result<(), std::io::Error> {
    let parent = registry_path.parent().ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "registry path has no parent",
        )
    })?;
    let mut temporary = NamedTempFile::new_in(parent)?;
    temporary.write_all(contents)?;
    temporary.as_file().sync_all()?;
    temporary
        .persist_noclobber(backup_path)
        .map_err(|error| error.error)?;
    File::open(parent)?.sync_all()?;
    Ok(())
}

fn preserve_registry_backup(registry_path: &Path, contents: &[u8]) -> Result<PathBuf, String> {
    let parent = registry_path.parent().ok_or_else(|| {
        format!(
            "{}: registry path has no parent directory",
            registry_path.display()
        )
    })?;
    let filename = registry_path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("instances.json");

    for _ in 0..16 {
        let backup_path = parent.join(format!("{filename}.corrupt-{}.bak", Uuid::new_v4()));
        match create_registry_backup_at(registry_path, contents, &backup_path) {
            Ok(()) => return Ok(backup_path),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => {
                return Err(format!(
                    "{}: cannot preserve corrupt registry backup: {error}",
                    backup_path.display()
                ))
            }
        }
    }

    Err(format!(
        "{}: could not allocate a unique registry backup name after 16 attempts",
        registry_path.display()
    ))
}

pub fn recover_instance_registry(
    root: &Path,
    label: Option<String>,
) -> Result<(InstanceMarker, PathBuf), String> {
    let root = root
        .canonicalize()
        .map_err(|error| format!("{}: cannot resolve instance path: {error}", root.display()))?;
    let marker = load_marker(&root)?;
    let path_string = registry_path_string(&root)?;
    let _lock = lock_registry()?;
    let registry_file = registry_path()?;

    let metadata = fs::symlink_metadata(&registry_file).map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            format!(
                "{}: registry does not exist; use engcrate instance register <PATH> instead",
                registry_file.display()
            )
        } else {
            format!(
                "{}: cannot inspect registry: {error}",
                registry_file.display()
            )
        }
    })?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(format!(
            "{}: registry must be a regular file, not a symlink or directory",
            registry_file.display()
        ));
    }

    let original_bytes = fs::read(&registry_file).map_err(|error| {
        format!(
            "{}: cannot read corrupt registry: {error}",
            registry_file.display()
        )
    })?;
    if parse_registry_bytes(&original_bytes, &registry_file).is_ok() {
        return Err(format!(
            "{}: registry is valid; use engcrate instance register <PATH> instead of recovery",
            registry_file.display()
        ));
    }

    let recovered = Registry {
        registry_version: 1,
        active_instance_id: Some(marker.instance_id.clone()),
        instances: vec![RegistryEntry {
            instance_id: marker.instance_id.clone(),
            path: path_string,
            label,
        }],
    };
    let value = serde_json::to_value(&recovered)
        .map_err(|error| format!("cannot serialize recovered registry: {error}"))?;
    validate_json_schema(&value, REGISTRY_SCHEMA, "recovered registry")
        .map_err(|errors| errors.join("\n"))?;
    let replacement = serde_json::to_vec_pretty(&value)
        .map_err(|error| format!("cannot serialize recovered registry: {error}"))?;

    let backup_path = preserve_registry_backup(&registry_file, &original_bytes)?;
    let current_bytes = fs::read(&registry_file).map_err(|error| {
        format!(
            "{}: cannot recheck registry after backup; backup preserved at {}: {error}",
            registry_file.display(),
            backup_path.display()
        )
    })?;
    if current_bytes != original_bytes {
        return Err(format!(
            "{}: registry changed during recovery; no replacement was made and the original bytes were preserved at {}",
            registry_file.display(),
            backup_path.display()
        ));
    }

    atomic_write(&registry_file, &replacement, true).map_err(|error| {
        format!(
            "{error}; corrupt registry backup preserved at {}",
            backup_path.display()
        )
    })?;

    Ok((marker, backup_path))
}

pub fn register_instance(root: &Path, label: Option<String>) -> Result<InstanceMarker, String> {
    let root = root
        .canonicalize()
        .map_err(|e| format!("{}: cannot resolve instance path: {e}", root.display()))?;
    let marker = load_marker(&root)?;
    let path_string = registry_path_string(&root)?;
    let _lock = lock_registry()?;
    let mut registry = load_registry()?;
    if let Some(other) = registry
        .instances
        .iter()
        .find(|entry| entry.path == path_string && entry.instance_id != marker.instance_id)
    {
        return Err(format!("{}: this path is already registered under UUID {}; verify the marker and resolve the stale registry entry before registering again", root.display(), other.instance_id));
    }
    if let Some(entry) = registry
        .instances
        .iter_mut()
        .find(|e| e.instance_id == marker.instance_id)
    {
        entry.path = path_string;
        if label.is_some() {
            entry.label = label;
        }
    } else {
        registry.instances.push(RegistryEntry {
            instance_id: marker.instance_id.clone(),
            path: path_string,
            label,
        });
    }
    save_registry_unlocked(&registry)?;
    Ok(marker)
}

pub fn set_active_instance(instance_id: &str) -> Result<(), String> {
    let _lock = lock_registry()?;
    let mut registry = load_registry()?;
    if !registry
        .instances
        .iter()
        .any(|entry| entry.instance_id == instance_id)
    {
        return Err(format!(
            "instance UUID {instance_id} is not registered; run engcrate instance register <PATH>"
        ));
    }
    registry.active_instance_id = Some(instance_id.to_string());
    save_registry_unlocked(&registry)
}

fn resolve_registered(value: &str) -> Result<ResolvedInstance, String> {
    let registry = load_registry()?;
    let entry = registry
        .instances
        .iter()
        .find(|e| e.instance_id == value)
        .ok_or_else(|| {
            format!(
                "instance UUID {value} is not registered; run engcrate instance register <PATH>"
            )
        })?;
    let root = PathBuf::from(&entry.path).canonicalize().map_err(|e| {
        format!(
            "registered instance path {} is unavailable: {e}; re-register the moved instance",
            entry.path
        )
    })?;
    let marker = load_marker(&root)?;
    if marker.instance_id != value {
        return Err(format!(
            "{}: marker UUID {} does not match registry UUID {}; re-register this instance",
            root.display(),
            marker.instance_id,
            value
        ));
    }
    Ok(ResolvedInstance {
        root,
        marker,
        source: "registry UUID",
    })
}

fn resolve_path(path: &Path, source: &'static str) -> Result<ResolvedInstance, String> {
    let root = path.canonicalize()
        .map_err(|e| format!("{}: selected instance path is unavailable: {e}; correct the path or register the instance again", path.display()))?;
    let marker = load_marker(&root)?;
    Ok(ResolvedInstance {
        root,
        marker,
        source,
    })
}

pub fn resolve_instance(explicit: Option<&str>, cwd: &Path) -> Result<ResolvedInstance, String> {
    if let Some(value) = explicit {
        return if Uuid::parse_str(value).is_ok() {
            resolve_registered(value)
        } else {
            resolve_path(Path::new(value), "explicit --instance")
        };
    }
    if let Some(value) = std::env::var_os("ENGCRATE_INSTANCE") {
        if let Some(value_text) = value.to_str() {
            if Uuid::parse_str(value_text).is_ok() {
                let mut found = resolve_registered(value_text)?;
                found.source = "ENGCRATE_INSTANCE UUID";
                return Ok(found);
            }
        }
        return resolve_path(Path::new(&value), "ENGCRATE_INSTANCE path");
    }
    let mut current = Some(cwd);
    while let Some(dir) = current {
        if marker_path(dir).is_file() {
            return resolve_path(dir, "nearest ancestor marker");
        }
        current = dir.parent();
    }
    let registry = load_registry()?;
    if let Some(active) = registry.active_instance_id {
        let mut found = resolve_registered(&active)?;
        found.source = "registry active_instance_id";
        return Ok(found);
    }
    Err("no active Engcrate instance found; run engcrate init <PATH>, or engcrate instance register <PATH> followed by engcrate instance use <UUID>".to_string())
}

pub fn safe_relative_target(
    root: &Path,
    source: &Path,
    target: &str,
) -> Result<Option<PathBuf>, String> {
    let trimmed = target.trim();
    if trimmed.is_empty()
        || trimmed.starts_with('#')
        || trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("mailto:")
        || trimmed.starts_with("data:")
    {
        return Ok(None);
    }
    if trimmed.starts_with("file:") {
        return Err(format!("{}: file URI '{}' is machine-specific; replace it with a relative link inside the instance", source.display(), target));
    }
    let link = trimmed.trim_matches('<').trim_matches('>');
    let link = link
        .split('#')
        .next()
        .unwrap_or(link)
        .split('?')
        .next()
        .unwrap_or(link);
    if link.is_empty() {
        return Ok(None);
    }
    let bytes = link.as_bytes();
    let has_windows_drive = bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':';
    let is_unc_path = link.starts_with("\\\\");

    if has_windows_drive || is_unc_path {
        return Err(format!(
            "{}: absolute Markdown link '{}' is not portable; use a relative path inside the instance",
            source.display(),
            target
        ));
    }

    if link.contains('\\') {
        return Err(format!(
            "{}: Markdown link '{}' uses a backslash separator; use portable forward slashes in a relative path",
            source.display(),
            target
        ));
    }
    let relative = Path::new(link);
    if relative.components().any(|component| match component {
        Component::Normal(part) => matches!(
            part.to_str(),
            Some(".engcrate") | Some(".obsidian") | Some(".git")
        ),
        _ => false,
    }) {
        return Err(format!(
            "{}: Markdown link '{}' targets a reserved internal path; link to user-managed content instead",
            source.display(),
            target
        ));
    }
    if relative.is_absolute()
        || has_windows_drive
        || is_unc_path
        || relative
            .components()
            .any(|c| matches!(c, Component::Prefix(_) | Component::RootDir))
    {
        return Err(format!("{}: absolute Markdown link '{}' is not portable; use a relative path inside the instance", source.display(), target));
    }
    let canonical_root = root
        .canonicalize()
        .map_err(|e| format!("{}: cannot canonicalize instance root: {e}", root.display()))?;
    let source_parent = source
        .parent()
        .unwrap_or(root)
        .canonicalize()
        .map_err(|e| format!("{}: cannot resolve source directory: {e}", source.display()))?;
    if !source_parent.starts_with(&canonical_root) {
        return Err(format!(
            "{}: source file is outside the instance root",
            source.display()
        ));
    }
    let mut candidate = source_parent;
    let components: Vec<_> = relative.components().collect();
    for (index, component) in components.iter().enumerate() {
        match component {
            Component::Normal(part) => {
                candidate.push(part);
                if candidate.exists() {
                    let resolved = candidate.canonicalize().map_err(|e| {
                        format!(
                            "{}: cannot resolve link component: {e}",
                            candidate.display()
                        )
                    })?;
                    if !resolved.starts_with(&canonical_root) {
                        return Err(format!("{}: Markdown link '{}' escapes the instance root through a symlink; keep linked files inside the instance", source.display(), target));
                    }
                    if index + 1 < components.len() && !resolved.is_dir() {
                        return Err(format!("{}: Markdown link '{}' traverses through a non-directory component; correct the relative path", source.display(), target));
                    }
                    candidate = resolved;
                }
            }
            Component::CurDir => {}
            Component::ParentDir => {
                if candidate == canonical_root
                    || !candidate.pop()
                    || !candidate.starts_with(&canonical_root)
                {
                    return Err(format!("{}: Markdown link '{}' escapes the instance root; keep linked files inside the instance", source.display(), target));
                }
            }
            Component::Prefix(_) | Component::RootDir => unreachable!(),
        }
    }
    let mut existing = candidate.as_path();
    while !existing.exists() {
        existing = existing
            .parent()
            .ok_or_else(|| format!("{}: cannot resolve relative link", source.display()))?;
    }
    let canonical_existing = existing
        .canonicalize()
        .map_err(|e| format!("{}: cannot resolve link target: {e}", candidate.display()))?;
    if !canonical_existing.starts_with(&canonical_root) {
        return Err(format!("{}: Markdown link '{}' escapes the instance root through a symlink; keep linked files inside the instance", source.display(), target));
    }
    if candidate.exists() {
        let canonical_target = candidate
            .canonicalize()
            .map_err(|e| format!("{}: cannot resolve link target: {e}", candidate.display()))?;
        if !canonical_target.starts_with(&canonical_root) {
            return Err(format!("{}: Markdown link '{}' escapes the instance root through a symlink; keep linked files inside the instance", source.display(), target));
        }
        Ok(Some(canonical_target))
    } else {
        Ok(Some(candidate))
    }
}

fn markdown_targets(text: &str) -> Vec<(String, usize)> {
    let ranges = import::markdown_outside_code_ranges(text);
    let mut targets = Vec::new();

    for range in &ranges {
        let segment = &text[range.clone()];
        let first_line = text[..range.start]
            .bytes()
            .filter(|byte| *byte == b'\n')
            .count()
            + 1;
        for (line_index, line) in segment.lines().enumerate() {
            let line_number = first_line + line_index;
            let mut rest = line;
            while let Some(start) = rest.find("](") {
                rest = &rest[start + 2..];
                if let Some(after_open) = rest.strip_prefix('<') {
                    if let Some(end) = after_open.find('>') {
                        targets.push((after_open[..end].to_string(), line_number));
                        rest = &after_open[end + 1..];
                        continue;
                    }
                }
                if let Some(end) = rest.find(')') {
                    let raw = rest[..end].trim();
                    targets.push((
                        raw.split_whitespace().next().unwrap_or("").to_string(),
                        line_number,
                    ));
                    rest = &rest[end + 1..];
                } else {
                    break;
                }
            }
        }
    }

    let mut line_start = 0;
    for (line_index, line) in text.split_inclusive('\n').enumerate() {
        let line_end = line_start + line.trim_end_matches('\n').len();
        if ranges
            .iter()
            .any(|range| range.start <= line_start && range.end >= line_end)
        {
            if let Some((_, destination)) = line.split_once("]: ") {
                let destination = destination.trim();
                if destination.starts_with('<') {
                    if let Some(end) = destination[1..].find('>') {
                        targets.push((destination[1..end + 1].to_string(), line_index + 1));
                    }
                } else {
                    targets.push((
                        destination
                            .split_whitespace()
                            .next()
                            .unwrap_or("")
                            .to_string(),
                        line_index + 1,
                    ));
                }
            }
        }
        line_start += line.len();
    }
    targets
}
fn is_markdown_file(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| extension.eq_ignore_ascii_case("md"))
        .unwrap_or(false)
}

pub(crate) fn is_windows_reserved_component(value: &str) -> bool {
    let base = value.split('.').next().unwrap_or("");
    let uppercase = base.to_ascii_uppercase();
    matches!(
        uppercase.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || ["COM", "LPT"].iter().any(|prefix| {
        uppercase
            .strip_prefix(prefix)
            .map(|suffix| {
                matches!(
                    suffix,
                    "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                )
            })
            .unwrap_or(false)
    })
}

fn is_kebab_component(value: &str) -> bool {
    !value.is_empty()
        && value.is_ascii()
        && slugify(value) == value
        && !is_windows_reserved_component(value)
}

fn registry_path_string(path: &Path) -> Result<String, String> {
    path.to_str().map(str::to_owned).ok_or_else(|| {
        format!(
            "{}: instance path is not valid UTF-8 and cannot be stored in the instance registry; choose a UTF-8 path",
            path.display()
        )
    })
}

fn validate_managed_path(root: &Path, path: &Path) -> Vec<String> {
    let mut errors = Vec::new();
    let relative = match path.strip_prefix(root) {
        Ok(relative) => relative,
        Err(_) => {
            return vec![format!(
                "{}: path is outside the instance root",
                path.display()
            )]
        }
    };
    let components: Vec<&str> = relative
        .components()
        .filter_map(|component| match component {
            Component::Normal(value) => value.to_str(),
            _ => None,
        })
        .collect();

    if components
        .iter()
        .any(|part| matches!(*part, ".engcrate" | ".obsidian" | ".git"))
    {
        errors.push(format!(
            "{}: content uses a reserved internal path; move it to inbox/, projects/, reference/ or archive/",
            path.display()
        ));
        return errors;
    }
    if !is_markdown_file(path) || path.extension().and_then(|ext| ext.to_str()) != Some("md") {
        errors.push(format!(
            "{}: managed document must use the lowercase .md extension",
            path.display()
        ));
        return errors;
    }
    if path.file_name().and_then(|name| name.to_str()).is_none() {
        errors.push(format!(
            "{}: filename is not valid UTF-8; rename it to lowercase ASCII kebab-case",
            path.display()
        ));
        return errors;
    }
    let stem = path
        .file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or("");
    let is_project_state = matches!(components.as_slice(), ["projects", _, "state.md"]);
    if !is_project_state && !is_kebab_component(stem) {
        errors.push(format!(
            "{}: filename must be lowercase ASCII kebab-case; rename it without spaces, uppercase or accents",
            path.display()
        ));
    }
    if components.is_empty() {
        errors.push(format!(
            "{}: document is not inside a managed directory",
            path.display()
        ));
        return errors;
    }

    let valid_location = match components.as_slice() {
        ["inbox", _] | ["reference", _] | ["archive", _] => true,
        ["reference", "maps", _] => true,
        ["projects", project, "state.md"] => is_kebab_component(project),
        ["projects", project, "decisions", _] | ["projects", project, "notes", _] => {
            is_kebab_component(project)
        }
        ["archive", ..] => components.len() >= 2,
        _ => false,
    };
    if !valid_location {
        errors.push(format!(
            "{}: file is outside the approved content layout; use inbox/, projects/<slug>/state.md, projects/<slug>/decisions/, projects/<slug>/notes/, reference/, reference/maps/ or archive/",
            path.display()
        ));
    }
    if components.first().copied() == Some("archive") {
        for directory in components
            .iter()
            .skip(1)
            .take(components.len().saturating_sub(2))
        {
            if !is_kebab_component(directory) {
                errors.push(format!(
                    "{}: archive directory '{}' must be lowercase ASCII kebab-case",
                    path.display(),
                    directory
                ));
            }
        }
    }
    errors
}

pub(crate) fn document_type_matches_location(
    actual_type: Option<&str>,
    expected_type: &str,
) -> bool {
    actual_type == Some(expected_type)
        || (matches!(actual_type, Some("runbook") | Some("postmortem"))
            && matches!(expected_type, "reference" | "project-note"))
}

fn expected_document_type(root: &Path, path: &Path) -> Option<&'static str> {
    let relative = path.strip_prefix(root).ok()?;
    let parts: Vec<&str> = relative
        .components()
        .filter_map(|component| match component {
            Component::Normal(value) => value.to_str(),
            _ => None,
        })
        .collect();
    match parts.as_slice() {
        ["inbox", _] => Some("capture"),
        ["projects", _, "state.md"] => Some("project-state"),
        ["projects", _, "decisions", _] => Some("decision"),
        ["projects", _, "notes", _] => Some("project-note"),
        ["reference", "maps", _] => Some("map"),
        ["reference", _] => Some("reference"),
        _ => None,
    }
}

fn secret_category(line: &str) -> Option<&'static str> {
    let lower = line.to_ascii_lowercase();
    if lower.contains("-----begin ") && lower.contains(" private key-----") {
        return Some("private-key material");
    }
    for key in [
        "password",
        "passwd",
        "api_key",
        "api-key",
        "apikey",
        "client_secret",
        "client-secret",
        "access_token",
        "access-token",
        "refresh_token",
        "refresh-token",
        "secret_key",
        "secret-key",
        "private_key",
        "private-key",
        "authorization",
        "token",
        "secret",
    ] {
        let rest = match lower.find(key) {
            Some(index) => &lower[index + key.len()..],
            None => continue,
        };
        let rest = rest.trim_start();
        if rest.starts_with('=') || rest.starts_with(':') {
            return Some("credential assignment");
        }
    }
    if ["ghp_", "github_pat_", "glpat-", "xoxb-", "xoxp-"]
        .iter()
        .any(|prefix| lower.contains(prefix))
    {
        return Some("access-token pattern");
    }
    if let Some(index) = lower.find("akia") {
        if lower[index..].chars().take(20).count() >= 20 {
            return Some("cloud access-key pattern");
        }
    }
    None
}

fn scan_secret_warnings(path: &Path, text: &str, report: &mut ValidationReport) {
    for (index, line) in text.lines().enumerate() {
        if let Some(category) = secret_category(line) {
            report.warnings.push(format!(
                "{}:{}: possible {} detected; matched value suppressed, remove or rotate the credential and use a secret manager",
                path.display(),
                index + 1,
                category
            ));
        }
    }
}

fn validate_managed_directory(root: &Path, directory: &Path, report: &mut ValidationReport) {
    let relative = match directory.strip_prefix(root) {
        Ok(relative) => relative,
        Err(_) => {
            report.errors.push(format!(
                "{}: directory is outside the instance root",
                directory.display()
            ));
            return;
        }
    };
    let components: Vec<&str> = relative
        .components()
        .filter_map(|component| match component {
            Component::Normal(value) => value.to_str(),
            _ => None,
        })
        .collect();

    if components
        .iter()
        .any(|part| matches!(*part, ".engcrate" | ".obsidian" | ".git" | "templates"))
    {
        report.errors.push(format!(
            "{}: reserved internal directory exists inside managed content; move user files to an approved content directory",
            directory.display()
        ));
        return;
    }

    match components.as_slice() {
        ["inbox"] | ["projects"] | ["reference"] | ["archive"] => {}
        ["projects", project] => {
            if !is_kebab_component(project) {
                report.errors.push(format!(
                    "{}: project directory name must be lowercase ASCII kebab-case",
                    directory.display()
                ));
            }
            let state_path = directory.join("state.md");
            match fs::symlink_metadata(&state_path) {
                Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => {
                    report.errors.push(format!(
                        "{}: project state must be a regular state.md file; replace the symlink or restore the file",
                        state_path.display()
                    ));
                }
                Ok(_) => {}
                Err(error) => report.errors.push(format!(
                    "{}: project directory is missing state.md ({error}); create or restore the project state",
                    state_path.display()
                )),
            }
        }
        ["projects", project, "decisions"] | ["projects", project, "notes"] => {
            if !is_kebab_component(project) {
                report.errors.push(format!(
                    "{}: project directory name must be lowercase ASCII kebab-case",
                    directory.display()
                ));
            }
        }
        ["reference", "maps"] => {}
        ["archive", ..] => {
            for component in components.iter().skip(1) {
                if !is_kebab_component(component) {
                    report.errors.push(format!(
                        "{}: archive directory '{}' must be lowercase ASCII kebab-case",
                        directory.display(),
                        component
                    ));
                }
            }
        }
        _ => report.errors.push(format!(
            "{}: directory is outside the approved content layout; use inbox/, projects/<slug>/decisions/, projects/<slug>/notes/, reference/maps/ or archive/",
            directory.display()
        )),
    }
}

pub const MCP_MAX_SCAN_ENTRIES: usize = 4096;
pub const MCP_MAX_SCAN_DEPTH: usize = 32;

pub(crate) struct ScanBudget {
    entries: usize,
    bytes_read: u64,
}

impl ScanBudget {
    pub(crate) fn mcp() -> Self {
        Self {
            entries: 0,
            bytes_read: 0,
        }
    }

    pub(crate) fn consume_bytes(&mut self, bytes: u64, path: &Path) -> Result<(), String> {
        let total = self.bytes_read.saturating_add(bytes);
        if total > crate::knowledge::MAX_SCAN_BYTES {
            return Err(format!(
                "{}: MCP filesystem scan exceeds the {}-byte total read limit",
                path.display(),
                crate::knowledge::MAX_SCAN_BYTES
            ));
        }
        self.bytes_read = total;
        Ok(())
    }

    fn visit(&mut self, depth: usize, path: &Path) -> Result<(), String> {
        self.entries = self.entries.saturating_add(1);
        if self.entries > MCP_MAX_SCAN_ENTRIES {
            return Err(format!(
                "MCP filesystem scan exceeds the {MCP_MAX_SCAN_ENTRIES}-entry limit"
            ));
        }
        if depth > MCP_MAX_SCAN_DEPTH {
            return Err(format!(
                "{}: MCP filesystem scan exceeds the {MCP_MAX_SCAN_DEPTH}-level depth limit",
                path.display()
            ));
        }
        Ok(())
    }
}

fn walk_markdown(
    root: &Path,
    dir: &Path,
    files: &mut Vec<PathBuf>,
    report: &mut ValidationReport,
) -> Result<(), String> {
    walk_markdown_inner(root, dir, files, report, None, 0)
}

pub(crate) fn walk_markdown_bounded(
    root: &Path,
    dir: &Path,
    files: &mut Vec<PathBuf>,
    report: &mut ValidationReport,
    budget: &mut ScanBudget,
) -> Result<(), String> {
    walk_markdown_inner(root, dir, files, report, Some(budget), 0)
}

fn walk_markdown_inner(
    root: &Path,
    dir: &Path,
    files: &mut Vec<PathBuf>,
    report: &mut ValidationReport,
    mut budget: Option<&mut ScanBudget>,
    depth: usize,
) -> Result<(), String> {
    let mut pending = vec![(dir.to_path_buf(), depth)];
    while let Some((current_dir, current_depth)) = pending.pop() {
        let entries = fs::read_dir(&current_dir).map_err(|error| {
            format!("{}: cannot list directory: {error}", current_dir.display())
        })?;
        for entry in entries {
            let entry = entry.map_err(|error| {
                format!(
                    "{}: cannot read directory entry: {error}",
                    current_dir.display()
                )
            })?;
            let path = entry.path();
            if current_dir == root {
                let name = path
                    .file_name()
                    .and_then(|value| value.to_str())
                    .unwrap_or("");
                if !matches!(name, "inbox" | "projects" | "reference" | "archive") {
                    continue;
                }
            }
            let file_type = entry
                .file_type()
                .map_err(|error| format!("{}: cannot inspect entry: {error}", path.display()))?;
            if let Some(current) = budget.as_deref_mut() {
                let entry_depth = if file_type.is_dir() {
                    current_depth + 1
                } else {
                    current_depth
                };
                current.visit(entry_depth, &path)?;
            }
            if file_type.is_symlink() {
                match path.canonicalize() {
                    Ok(target) if !target.starts_with(root) => report.errors.push(format!(
                        "{}: symlink escapes the instance root; replace it with a regular in-instance file or link",
                        path.display()
                    )),
                    Ok(_) => report.warnings.push(format!(
                        "{}: symlink was not traversed; replace it with a regular file if it must be validated",
                        path.display()
                    )),
                    Err(error) => report.errors.push(format!(
                        "{}: symlink target cannot be resolved ({error}); repair or remove the broken link",
                        path.display()
                    )),
                }
                continue;
            }
            if file_type.is_dir() {
                let name = path
                    .file_name()
                    .and_then(|value| value.to_str())
                    .unwrap_or("");
                if current_dir == root
                    && !matches!(name, "inbox" | "projects" | "reference" | "archive")
                {
                    continue;
                }
                validate_managed_directory(root, &path, report);
                pending.push((path, current_depth + 1));
            } else if current_dir != root && file_type.is_file() {
                let name = path
                    .file_name()
                    .and_then(|value| value.to_str())
                    .unwrap_or("");
                if name == ".gitkeep" {
                    let placeholder = fs::symlink_metadata(&path).map_err(|error| {
                        format!("{}: cannot inspect placeholder: {error}", path.display())
                    })?;
                    if placeholder.is_file() && placeholder.len() == 0 {
                        continue;
                    }
                    report.errors.push(format!(
                        "{}: .gitkeep is reserved for empty directory placeholders; remove its content or rename it",
                        path.display()
                    ));
                    continue;
                }
                if is_markdown_file(&path) {
                    files.push(path);
                } else {
                    report.errors.push(format!(
                        "{}: managed content must be a Markdown .md file; move binary attachments to attachments/",
                        path.display()
                    ));
                }
            }
        }
    }
    Ok(())
}

fn scan_attachments(root: &Path, report: &mut ValidationReport) -> Result<(), String> {
    scan_attachments_inner(root, report, None)
}

pub(crate) fn scan_attachments_bounded(
    root: &Path,
    report: &mut ValidationReport,
    budget: &mut ScanBudget,
) -> Result<(), String> {
    scan_attachments_inner(root, report, Some(budget))
}

fn scan_attachments_inner(
    root: &Path,
    report: &mut ValidationReport,
    mut budget: Option<&mut ScanBudget>,
) -> Result<(), String> {
    let attachments = root.join("attachments");
    let metadata = match fs::symlink_metadata(&attachments) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            report.errors.push(format!(
                "{}: cannot inspect attachments path ({error}); repair filesystem permissions or restore the directory",
                attachments.display()
            ));
            return Ok(());
        }
    };
    let canonical_root = match root.canonicalize() {
        Ok(path) => path,
        Err(error) => {
            report.errors.push(format!(
                "{}: cannot resolve instance root ({error}); use an existing instance directory",
                root.display()
            ));
            return Ok(());
        }
    };
    if metadata.file_type().is_symlink() {
        report.errors.push(format!(
            "{}: attachments directory must be a real directory inside the instance; replace the symlink",
            attachments.display()
        ));
        return Ok(());
    }
    if !metadata.is_dir() {
        report.errors.push(format!(
            "{}: attachments path is reserved for a directory; move or rename this file",
            attachments.display()
        ));
        return Ok(());
    }
    let mut attachment_total_bytes = 0u64;
    let mut pending = vec![(attachments.clone(), 0usize)];
    while let Some((directory, depth)) = pending.pop() {
        let entries = match fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(error) => {
                report.errors.push(format!(
                    "{}: cannot list attachments ({error}); check the directory and permissions",
                    directory.display()
                ));
                continue;
            }
        };
        for entry in entries {
            let entry = match entry {
                Ok(entry) => entry,
                Err(error) => {
                    report.errors.push(format!(
                        "{}: cannot read attachment directory entry ({error}); inspect the directory",
                        directory.display()
                    ));
                    continue;
                }
            };
            let path = entry.path();
            let kind = match entry.file_type() {
                Ok(kind) => kind,
                Err(error) => {
                    report.errors.push(format!(
                        "{}: cannot inspect attachment ({error}); inspect the filesystem entry",
                        path.display()
                    ));
                    continue;
                }
            };
            if let Some(current) = budget.as_deref_mut() {
                let entry_depth = if kind.is_dir() { depth + 1 } else { depth };
                current.visit(entry_depth, &path)?;
            }
            if kind.is_symlink() {
                match path.canonicalize() {
                    Ok(target) if !target.starts_with(&canonical_root) => report.errors.push(format!(
                        "{}: attachment symlink escapes the instance root; replace it with an in-instance file",
                        path.display()
                    )),
                    Ok(_) => report.warnings.push(format!(
                        "{}: attachment symlink was not traversed; use a regular file inside attachments/",
                        path.display()
                    )),
                    Err(error) => report.errors.push(format!(
                        "{}: attachment symlink cannot be resolved ({error}); repair or remove it",
                        path.display()
                    )),
                }
                continue;
            }
            if kind.is_dir() {
                let directory_name = path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("");
                if !is_kebab_component(directory_name) {
                    report.errors.push(format!(
                        "{}: attachment directory must use lowercase ASCII kebab-case",
                        path.display()
                    ));
                }
                pending.push((path, depth + 1));
                continue;
            }
            if kind.is_file() {
                let name = path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("");
                if name == ".gitkeep" {
                    let placeholder = fs::symlink_metadata(&path).map_err(|error| {
                        format!("{}: cannot inspect placeholder: {error}", path.display())
                    })?;
                    if placeholder.is_file() && placeholder.len() == 0 {
                        continue;
                    }
                    report.errors.push(format!(
                        "{}: .gitkeep is reserved for empty directory placeholders; remove its content or rename it",
                        path.display()
                    ));
                    continue;
                }
                let stem = path
                    .file_stem()
                    .and_then(|name| name.to_str())
                    .unwrap_or("");
                let extension = path
                    .extension()
                    .and_then(|name| name.to_str())
                    .unwrap_or("");
                if !is_kebab_component(stem)
                    || extension.is_empty()
                    || !extension.is_ascii()
                    || extension != extension.to_ascii_lowercase()
                {
                    report.errors.push(format!(
                        "{}: attachment filename must use a lowercase ASCII kebab-case name and lowercase extension",
                        path.display()
                    ));
                }
                if name.starts_with('.') {
                    report.errors.push(format!(
                        "{}: hidden/reserved attachment filenames are not allowed; rename the file",
                        path.display()
                    ));
                }

                match inspect_stored_attachment(
                    &path,
                    budget.as_deref().map(|current| {
                        crate::knowledge::MAX_SCAN_BYTES.saturating_sub(current.bytes_read)
                    }),
                ) {
                    Ok((size, content, bytes_read, text)) => {
                        if let Some(current) = budget.as_deref_mut() {
                            current.consume_bytes(bytes_read, &path)?;
                        }
                        attachment_total_bytes = attachment_total_bytes.saturating_add(size);
                        if let Some(text) = text.as_deref() {
                            scan_secret_warnings(&path, text, report);
                        }
                        if size > crate::attachment::MAX_ATTACHMENT_BYTES {
                            report.errors.push(format!(
                                "{}: attachment is {} bytes, exceeding the 10 MiB per-file limit",
                                path.display(),
                                size
                            ));
                        } else {
                            match content {
                                Some((kind, expected_extension)) => {
                                    if extension != expected_extension {
                                        report.warnings.push(format!(
                                            "{}: attachment content is {kind}, but its extension is '.{}'; rename it to '.{}'",
                                            path.display(),
                                            extension,
                                            expected_extension
                                        ));
                                    }
                                }
                                None => report.errors.push(format!(
                                    "{}: attachment content is not an allowed JPEG, PNG, GIF, WebP, PDF or UTF-8 plain-text payload",
                                    path.display()
                                )),
                            }
                        }
                    }
                    Err(error) => {
                        if budget.is_some() && error.contains("MCP filesystem scan exceeds the") {
                            return Err(error);
                        }
                        report.errors.push(error);
                    }
                }
            }
        }
    }
    if attachment_total_bytes > crate::attachment::WARN_ATTACHMENT_TOTAL_BYTES {
        report.warnings.push(format!(
            "stored attachments total {} bytes, exceeding the 100 MiB repository-growth warning threshold",
            attachment_total_bytes
        ));
    }
    Ok(())
}

fn inspect_stored_attachment(
    path: &Path,
    read_budget: Option<u64>,
) -> Result<
    (
        u64,
        Option<(&'static str, &'static str)>,
        u64,
        Option<String>,
    ),
    String,
> {
    let before = fs::symlink_metadata(path).map_err(|error| {
        format!(
            "{}: cannot inspect attachment metadata: {error}",
            path.display()
        )
    })?;
    if before.file_type().is_symlink() || !before.is_file() {
        return Err(format!(
            "{}: attachment changed to a non-regular file during validation",
            path.display()
        ));
    }
    if before.len() > crate::attachment::MAX_ATTACHMENT_BYTES {
        return Ok((before.len(), None, 0, None));
    }

    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC | libc::O_NONBLOCK);
    }
    let file = options
        .open(path)
        .map_err(|error| format!("{}: cannot safely open attachment: {error}", path.display()))?;
    let opened = file.metadata().map_err(|error| {
        format!(
            "{}: cannot inspect opened attachment: {error}",
            path.display()
        )
    })?;
    if !opened.is_file() || opened.len() != before.len() {
        return Err(format!(
            "{}: attachment changed during validation; retry after filesystem activity stops",
            path.display()
        ));
    }
    let read_limit = opened
        .len()
        .min(crate::attachment::MAX_ATTACHMENT_BYTES + 1);
    if let Some(remaining) = read_budget {
        if read_limit > remaining {
            return Err(format!(
                "{}: MCP filesystem scan exceeds the {}-byte total read limit",
                path.display(),
                crate::knowledge::MAX_SCAN_BYTES
            ));
        }
    }
    let mut bytes = Vec::new();
    file.take(read_limit)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("{}: cannot read attachment: {error}", path.display()))?;
    if bytes.len() as u64 != opened.len() {
        if bytes.len() as u64 > crate::attachment::MAX_ATTACHMENT_BYTES {
            return Ok((
                opened.len().max(bytes.len() as u64),
                None,
                bytes.len() as u64,
                None,
            ));
        }
        return Err(format!(
            "{}: attachment changed during validation; retry after filesystem activity stops",
            path.display()
        ));
    }
    if bytes.len() as u64 > crate::attachment::MAX_ATTACHMENT_BYTES {
        return Ok((opened.len(), None, bytes.len() as u64, None));
    }
    let bytes_read = bytes.len() as u64;
    let content = crate::attachment::sniff(&bytes);
    let text = if content.is_some_and(|(kind, _)| kind == "plain text") {
        // The content sniffer has already verified UTF-8 and rejected binary
        // and active content, so reuse these bytes for secret scanning.
        Some(String::from_utf8(bytes).expect("plain-text attachment must be valid UTF-8"))
    } else {
        None
    };
    Ok((opened.len(), content, bytes_read, text))
}

fn is_attachment_target(root: &Path, resolved: &Path) -> bool {
    root.join("attachments")
        .canonicalize()
        .map(|attachments| resolved.starts_with(attachments))
        .unwrap_or_else(|_| resolved.starts_with(root.join("attachments")))
}

/// Refuse content writes unless every managed Markdown document can be inspected
/// and declares the currently supported content schema.
pub fn ensure_supported_content_format(root: &Path) -> Result<(), String> {
    const CURRENT_DOCUMENT_SCHEMA_VERSION: u64 = 1;

    let mut files = Vec::new();
    let mut report = ValidationReport::default();
    walk_markdown(root, root, &mut files, &mut report)?;

    if let Some(issue) = report.errors.first().or(report.warnings.first()) {
        return Err(format!(
            "cannot safely write because the managed content tree could not be fully inspected: {issue}"
        ));
    }

    for path in files {
        let metadata = fs::symlink_metadata(&path).map_err(|error| {
            format!(
                "{}: cannot inspect Markdown before writing: {error}",
                path.display()
            )
        })?;
        if metadata.file_type().is_symlink() || !metadata.is_file() {
            return Err(format!(
                "{}: Markdown changed to a non-regular file during the content-format check; refusing to write",
                path.display()
            ));
        }

        let text = fs::read_to_string(&path).map_err(|error| {
            format!(
                "{}: cannot read Markdown before writing: {error}",
                path.display()
            )
        })?;
        let parsed = parse_frontmatter(&text, &path).map_err(|error| {
            format!("{error}; refusing to write until the managed Markdown can be inspected safely")
        })?;
        let version = parsed
            .metadata
            .get("schema_version")
            .and_then(Value::as_u64);
        if version != Some(CURRENT_DOCUMENT_SCHEMA_VERSION) {
            return Err(format!(
                "{}: unsupported or missing content schema_version {:?}; this Engcrate build supports schema version {}; writing is blocked to preserve the document. Use a compatible Engcrate version or a future explicit migration.",
                path.display(),
                parsed.metadata.get("schema_version"),
                CURRENT_DOCUMENT_SCHEMA_VERSION
            ));
        }
    }

    Ok(())
}

pub fn validate_instance(root: &Path, strict: bool) -> Result<ValidationReport, String> {
    validate_instance_with_limits(root, strict, None)
}

fn read_limited_markdown(path: &Path, maximum: u64) -> Result<String, String> {
    read_utf8_limited(path, maximum, "Markdown")
}

pub fn validate_instance_with_limits(
    root: &Path,
    strict: bool,
    limits: Option<(usize, u64, u64)>,
) -> Result<ValidationReport, String> {
    let mut report = ValidationReport::default();
    let marker = load_marker(root)?;
    if let Err(error) = import::ensure_no_pending_import(root, "validation") {
        report.errors.push(error);
    }
    let marker_value =
        serde_json::to_value(marker).map_err(|e| format!("cannot serialize marker: {e}"))?;
    if let Err(errors) = validate_json_schema(&marker_value, INSTANCE_SCHEMA, "instance marker") {
        report.errors.extend(errors);
    }
    let mut files = Vec::new();
    let mut scan_budget = limits.map(|_| ScanBudget::mcp());
    if let Some(budget) = scan_budget.as_mut() {
        walk_markdown_bounded(root, root, &mut files, &mut report, budget)?;
    } else {
        walk_markdown(root, root, &mut files, &mut report)?;
    }
    if let Some((maximum_files, _, _)) = limits {
        if files.len() > maximum_files {
            return Err(format!("instance exceeds the bounded validation scan limit of {maximum_files} Markdown files"));
        }
    }
    let mut total_bytes_read = 0u64;
    for path in files {
        report.checked_files += 1;
        for error in validate_managed_path(root, &path) {
            report.errors.push(error);
        }
        let text = if let Some((_, maximum_total, maximum_file)) = limits {
            let metadata = fs::symlink_metadata(&path).map_err(|error| {
                format!(
                    "{}: cannot inspect Markdown before bounded validation: {error}",
                    path.display()
                )
            })?;
            if metadata.file_type().is_symlink() || !metadata.is_file() {
                return Err(format!(
                    "{}: Markdown changed to a non-regular file during bounded validation",
                    path.display()
                ));
            }
            let remaining = maximum_total.saturating_sub(total_bytes_read);
            let read_limit = maximum_file.min(remaining);
            if metadata.len() > read_limit {
                return Err(format!(
                    "{}: bounded validation read budget exceeded",
                    path.display()
                ));
            }
            if let Some(budget) = scan_budget.as_mut() {
                budget.consume_bytes(metadata.len(), &path)?;
            }
            let text = read_limited_markdown(&path, read_limit)?;
            total_bytes_read = total_bytes_read.saturating_add(text.len() as u64);
            text
        } else {
            fs::read_to_string(&path)
                .map_err(|e| format!("{}: cannot read Markdown: {e}", path.display()))?
        };
        scan_secret_warnings(&path, &text, &mut report);
        for (index, line) in text.lines().enumerate() {
            if line.contains("[[") && line.contains("]]") {
                report.errors.push(format!(
                    "{}:{}: Obsidian wikilink syntax is not canonical; replace it with a relative Markdown link",
                    path.display(),
                    index + 1
                ));
            }
        }
        match parse_frontmatter(&text, &path) {
            Ok(parsed) => {
                report.errors.extend(validate_document(&parsed, &path));
                if let Some(expected_type) = expected_document_type(root, &path) {
                    let actual_type = parsed.metadata["type"].as_str();
                    if !document_type_matches_location(actual_type, expected_type) {
                        report.errors.push(format!(
                            "{}: document type does not match its location; expected '{}', correct the type or move the file",
                            path.display(),
                            expected_type
                        ));
                    }
                }
                if let Ok(relative) = path.strip_prefix(root) {
                    let parts: Vec<&str> = relative
                        .components()
                        .filter_map(|component| match component {
                            Component::Normal(value) => value.to_str(),
                            _ => None,
                        })
                        .collect();
                    if parts.first() == Some(&"projects") && parts.len() >= 2 {
                        if parsed.metadata["project"].as_str() != Some(parts[1]) {
                            report.errors.push(format!(
                                "{}: frontmatter project does not match the containing project directory; correct the project field",
                                path.display()
                            ));
                        }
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
                                .and_then(|ext| ext.to_str())
                                .unwrap_or("");
                            if !extension.eq_ignore_ascii_case("md")
                                && !is_attachment_target(root, &resolved)
                            {
                                report.errors.push(format!(
                                    "{}:{}: non-Markdown attachment '{}' must be stored under attachments/; move it there and update the relative link",
                                    path.display(),
                                    line_number,
                                    target
                                ));
                            } else if !resolved.exists() {
                                report.warnings.push(format!(
                                    "{}:{}: Markdown link '{}' does not exist; correct the relative path or add the target",
                                    path.display(), line_number, target
                                ));
                            }
                        }
                        Ok(None) => {}
                        Err(error) => {
                            let prefix = format!("{}: ", path.display());
                            let detail = error.strip_prefix(&prefix).unwrap_or(&error);
                            report.errors.push(format!(
                                "{}:{}: {}",
                                path.display(),
                                line_number,
                                detail
                            ));
                        }
                    }
                }
            }
            Err(error) => report.errors.push(error),
        }
    }
    if let Some(budget) = scan_budget.as_mut() {
        scan_attachments_bounded(root, &mut report, budget)?;
    } else {
        scan_attachments(root, &mut report)?;
    }
    if strict && !report.warnings.is_empty() {
        report.errors.extend(
            report
                .warnings
                .drain(..)
                .map(|warning| format!("strict: {warning}")),
        );
    }
    report.errors.sort();
    report.errors.dedup();
    report.warnings.sort();
    report.warnings.dedup();
    Ok(report)
}

pub fn title_from_slug(slug: &str) -> String {
    slug.split('-')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn parses_rfc3339_timestamps_as_absolute_instants() {
        let later = rfc3339_timestamp_nanos("2026-12-25T09:00:00-02:00").unwrap();
        let middle = rfc3339_timestamp_nanos("2026-12-25T10:00:00Z").unwrap();
        let earlier = rfc3339_timestamp_nanos("2026-12-25T12:00:00+03:00").unwrap();
        let equivalent = rfc3339_timestamp_nanos("2026-12-25T12:00:00+02:00").unwrap();

        assert!(later > middle);
        assert!(middle > earlier);
        assert_eq!(middle, equivalent);
        assert!(rfc3339_timestamp_nanos("not-a-timestamp").is_none());
    }

    #[test]
    fn extracts_inline_and_reference_style_markdown_targets() {
        let targets = markdown_targets(
            "[inline](docs/one.md)\n[space](<docs/two file.md>)\n[ref]: docs/three.md",
        );
        assert_eq!(
            targets,
            vec![
                ("docs/one.md".to_string(), 1),
                ("docs/two file.md".to_string(), 2),
                ("docs/three.md".to_string(), 3),
            ]
        );
    }

    #[test]
    fn markdown_target_scanner_ignores_inline_and_fenced_code() {
        let input = r#"Code `[inline-fake](missing-inline.pdf)` and [real](docs/real.md)
```md
[block-fake](missing-block.pdf)
[block-ref]: missing-block-ref.pdf
```
~~~text
[tilde-fake](missing-tilde.pdf)
~~~
[real-ref]: docs/reference.md
"#;

        assert_eq!(
            markdown_targets(input),
            vec![
                ("docs/real.md".to_string(), 1),
                ("docs/reference.md".to_string(), 9),
            ]
        );
    }

    #[test]
    fn parses_frontmatter_and_preserves_body() {
        let input = "---\nschema_version: 1\ntype: capture\ntitle: Test\ncreated_at: '2026-01-01T00:00:00Z'\nupdated_at: '2026-01-01T00:00:00Z'\n---\n\nBody\nSecond line\n";
        let parsed = parse_frontmatter(input, &PathBuf::from("fixture.md")).unwrap();
        assert_eq!(parsed.metadata["type"], "capture");
        assert_eq!(parsed.body, "Body\nSecond line\n");
    }

    #[test]
    fn frontmatter_preserves_json_scalar_interpretation() {
        let input = "---\ntitle: off\nidentifier: 0012\nenabled: true\n---\nBody\n";
        let parsed = parse_frontmatter(input, &PathBuf::from("scalars.md")).unwrap();

        assert_eq!(parsed.metadata["title"], "off");
        assert_eq!(parsed.metadata["identifier"], "0012");
        assert_eq!(parsed.metadata["enabled"], true);
    }

    #[test]
    fn yaml_scalar_strings_survive_render_parse_roundtrip() {
        let metadata = json!({
            "title": "off",
            "identifier": "0012",
            "enabled": true
        });
        let rendered = render_document(&metadata, "Body").unwrap();
        let parsed = parse_frontmatter(&rendered, &PathBuf::from("roundtrip.md")).unwrap();

        assert_eq!(parsed.metadata["title"], "off");
        assert_eq!(parsed.metadata["identifier"], "0012");
        assert_eq!(parsed.metadata["enabled"], true);
    }

    #[test]
    fn frontmatter_resolves_yaml_aliases_and_merge_keys() {
        let input = "---\ndefaults: &defaults\n  custom_field: preserved\n  enabled: true\nmetadata:\n  <<: *defaults\n  title: Test\n---\nBody\n";
        let parsed = parse_frontmatter(input, &PathBuf::from("aliases.md")).unwrap();

        assert_eq!(parsed.metadata["metadata"]["custom_field"], "preserved");
        assert_eq!(parsed.metadata["metadata"]["enabled"], true);
        assert_eq!(parsed.metadata["metadata"]["title"], "Test");
    }

    #[test]
    fn frontmatter_rejects_duplicate_keys_and_unsupported_tags() {
        let duplicate = "---\ntitle: first\ntitle: second\n---\nBody\n";
        let duplicate_error =
            parse_frontmatter(duplicate, &PathBuf::from("duplicate.md")).unwrap_err();
        assert!(duplicate_error.contains("invalid YAML frontmatter"));

        let tagged = "---\ntitle: !custom value\n---\nBody\n";
        let tagged_error = parse_frontmatter(tagged, &PathBuf::from("tagged.md")).unwrap_err();
        assert!(tagged_error.contains("invalid YAML frontmatter"));
    }

    #[test]
    fn rejects_missing_frontmatter_delimiter() {
        let error = parse_frontmatter("No frontmatter\n", &PathBuf::from("bad.md")).unwrap_err();
        assert!(error.contains("bad.md:1"));
    }

    #[test]
    fn slugifies_portuguese_and_stabilizes_separators() {
        assert_eq!(slugify("Reunião   da API / v2"), "reuniao-da-api-v2");
        assert_eq!(slugify("  --Olá-- "), "ola");
    }

    #[test]
    fn schema_accepts_capture_and_rejects_unknown_fields() {
        let valid = json!({
            "schema_version":1,"type":"capture","title":"Test",
            "created_at":"2026-01-01T00:00:00Z","updated_at":"2026-01-01T00:00:00Z"
        });
        assert!(validate_json_schema(&valid, DOCUMENT_SCHEMA, "test").is_ok());
        let invalid_timestamp = json!({
            "schema_version":1,"type":"capture","title":"Test",
            "created_at":"yesterday","updated_at":"2026-01-01T00:00:00Z"
        });
        assert!(validate_json_schema(&invalid_timestamp, DOCUMENT_SCHEMA, "test").is_err());
        let invalid_uuid = json!({
            "schema_version":1,"type":"capture","title":"Test","id":"not-a-uuid",
            "created_at":"2026-01-01T00:00:00Z","updated_at":"2026-01-01T00:00:00Z"
        });
        assert!(validate_json_schema(&invalid_uuid, DOCUMENT_SCHEMA, "test").is_err());
        let noncanonical_uuid = json!({
            "schema_version":1,"type":"capture","title":"Test",
            "id":"123e4567e89b12d3a456426614174000",
            "created_at":"2026-01-01T00:00:00Z","updated_at":"2026-01-01T00:00:00Z"
        });
        assert!(validate_json_schema(&noncanonical_uuid, DOCUMENT_SCHEMA, "test").is_err());
        let invalid = json!({
            "schema_version":1,"type":"capture","title":"Test",
            "created_at":"2026-01-01T00:00:00Z","updated_at":"2026-01-01T00:00:00Z",
            "unexpected":true
        });
        assert!(validate_json_schema(&invalid, DOCUMENT_SCHEMA, "test").is_err());
    }

    #[test]
    fn document_validation_rejects_whitespace_only_titles() {
        let parsed = ParsedDocument {
            metadata: json!({
                "schema_version": 1,
                "type": "capture",
                "title": "   ",
                "created_at": "2026-01-01T00:00:00Z",
                "updated_at": "2026-01-01T00:00:00Z"
            }),
            body: String::new(),
        };

        assert!(!validate_document(&parsed, Path::new("inbox/blank-title.md")).is_empty());
    }

    #[test]
    fn rejects_backslash_separators_as_nonportable_markdown_links() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("root");
        fs::create_dir_all(root.join("inbox")).unwrap();
        let source = root.join("inbox/note.md");
        let error = safe_relative_target(&root, &source, r"..\\outside.pdf").unwrap_err();
        assert!(error.contains("backslash separator"));
    }

    #[test]
    fn rejects_windows_absolute_paths_on_every_platform() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("root");
        fs::create_dir_all(root.join("inbox")).unwrap();
        let source = root.join("inbox/note.md");
        let error =
            safe_relative_target(&root, &source, r"C:\Users\someone\secret.md").unwrap_err();
        assert!(error.contains("absolute Markdown link"));
    }

    #[test]
    fn rejects_parent_traversal_even_when_target_does_not_exist() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("root");
        fs::create_dir_all(root.join("inbox")).unwrap();
        let source = root.join("inbox/note.md");
        let error = safe_relative_target(&root, &source, "../../outside.md").unwrap_err();
        assert!(error.contains("escapes the instance root"));
    }

    #[test]
    fn atomic_write_durably_creates_nested_parent_directories() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("one/two/note.md");
        atomic_write(&path, b"durable", false).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"durable");
    }

    #[test]
    fn directory_sync_succeeds_for_existing_directory() {
        let temp = tempfile::tempdir().unwrap();
        sync_directory(temp.path()).unwrap();
    }

    #[test]
    fn atomic_write_refuses_to_overwrite_user_content() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("note.md");
        atomic_write(&path, b"original", false).unwrap();
        assert!(atomic_write(&path, b"replacement", false).is_err());
        assert_eq!(fs::read_to_string(path).unwrap(), "original");
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlink_that_escapes_instance() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("root");
        fs::create_dir_all(root.join("notes")).unwrap();
        let outside = temp.path().join("outside.md");
        fs::write(&outside, "outside").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(&outside, root.join("notes/escape.md")).unwrap();
        #[cfg(windows)]
        std::os::windows::fs::symlink_file(&outside, root.join("notes/escape.md")).unwrap();
        let error =
            safe_relative_target(&root, &root.join("notes/source.md"), "escape.md").unwrap_err();
        assert!(error.contains("escapes the instance root"));
    }
}
#[test]
fn parses_configured_editor_arguments_without_a_shell() {
    assert_eq!(
        split_editor_command("code --wait 'file with spaces'").unwrap(),
        vec!["code", "--wait", "file with spaces"]
    );
    assert_eq!(
        split_editor_command(r#""C:\Program Files\Editor\editor.exe" --wait"#).unwrap(),
        vec![r"C:\Program Files\Editor\editor.exe", "--wait"]
    );
    assert!(split_editor_command("editor 'unfinished").is_err());
}

#[cfg(test)]
mod phase2_validation_tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn validates_exact_managed_document_locations_and_types() {
        let root = PathBuf::from("vault");
        assert!(validate_managed_path(&root, &root.join("inbox/capture.md")).is_empty());
        assert!(validate_managed_path(&root, &root.join("projects/demo/state.md")).is_empty());
        assert!(
            validate_managed_path(&root, &root.join("projects/demo/notes/context.md")).is_empty()
        );
        assert!(
            !validate_managed_path(&root, &root.join("projects/demo/other/context.md")).is_empty()
        );
        assert!(!validate_managed_path(&root, &root.join("projects/demo/state.MD")).is_empty());
        assert!(!validate_managed_path(&root, &root.join("inbox/nested/capture.md")).is_empty());
    }

    #[test]
    fn windows_reserved_device_names_are_rejected_as_managed_components() {
        for name in ["con", "prn", "aux", "nul", "com1", "com9", "lpt1", "lpt9"] {
            assert!(!is_kebab_component(name), "{name}");
        }
        for name in ["CON", "NUL.md", "COM1", "LPT9", "CONIN$", "CONOUT$"] {
            assert!(is_windows_reserved_component(name), "{name}");
        }

        let root = PathBuf::from("vault");
        for name in ["con.md", "nul.md", "com1.md", "lpt9.md"] {
            assert!(
                !validate_managed_path(&root, &root.join("reference").join(name)).is_empty(),
                "{name}"
            );
        }
        assert!(!validate_managed_path(&root, &root.join("projects/con/state.md")).is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn registry_paths_reject_non_utf8_without_lossy_conversion() {
        use std::os::unix::ffi::OsStringExt;

        let path = PathBuf::from(std::ffi::OsString::from_vec(b"/tmp/engcrate-\xff".to_vec()));
        let error = registry_path_string(&path).unwrap_err();

        assert!(error.contains("not valid UTF-8"));
    }

    #[test]
    fn secret_scanner_returns_categories_without_values() {
        assert_eq!(
            secret_category("api_key = FICTITIOUS-NEVER-PRINT"),
            Some("credential assignment")
        );
        assert_eq!(
            secret_category("Authorization: Bearer FICTITIOUS-TOKEN"),
            Some("credential assignment")
        );
        assert_eq!(
            secret_category("ordinary project status without credentials"),
            None
        );
    }
}

#[cfg(test)]
mod registry_recovery_backup_tests {
    use super::*;

    #[test]
    fn registry_backup_preserves_exact_bytes() {
        let temporary = tempfile::tempdir().unwrap();
        let registry = temporary.path().join("instances.json");
        let backup = temporary.path().join("instances.json.corrupt-test.bak");
        let original = b"\xff{ malformed registry bytes \x00";
        fs::write(&registry, b"current registry").unwrap();

        create_registry_backup_at(&registry, original, &backup).unwrap();

        assert_eq!(fs::read(&backup).unwrap(), original);
        assert_eq!(fs::read(&registry).unwrap(), b"current registry");
    }

    #[test]
    fn registry_backup_never_overwrites_a_collision() {
        let temporary = tempfile::tempdir().unwrap();
        let registry = temporary.path().join("instances.json");
        let backup = temporary.path().join("instances.json.corrupt-test.bak");
        let existing = b"existing backup must survive";
        fs::write(&registry, b"corrupt registry").unwrap();
        fs::write(&backup, existing).unwrap();

        let error = create_registry_backup_at(&registry, b"replacement", &backup).unwrap_err();

        assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(&backup).unwrap(), existing);
        assert_eq!(fs::read(&registry).unwrap(), b"corrupt registry");
    }
}

#[cfg(test)]
mod attachment_validation_tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn only_empty_gitkeep_files_are_ignored_by_validation() {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path();
        let attachments = root.join("attachments");
        fs::create_dir_all(&attachments).unwrap();
        fs::write(attachments.join(".gitkeep"), b"").unwrap();

        let mut report = ValidationReport::default();
        scan_attachments(root, &mut report).unwrap();
        assert!(report.errors.is_empty());

        fs::write(
            attachments.join(".gitkeep"),
            b"credential = FICTITIOUS-SECRET",
        )
        .unwrap();
        let mut report = ValidationReport::default();
        scan_attachments(root, &mut report).unwrap();

        assert!(report.errors.iter().any(|error| {
            error.contains(".gitkeep is reserved for empty directory placeholders")
        }));
    }

    #[test]
    fn managed_directory_walk_handles_deep_trees_iteratively() {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path();
        let mut nested = root.join("inbox");
        for _ in 0..80 {
            nested.push("d");
        }
        fs::create_dir_all(&nested).unwrap();
        fs::write(nested.join("note.md"), b"deep note").unwrap();

        let mut files = Vec::new();
        let mut report = ValidationReport::default();
        walk_markdown(root, root, &mut files, &mut report).unwrap();

        assert_eq!(files.len(), 1);
        assert!(files[0].ends_with("note.md"));
    }

    #[test]
    fn managed_content_ignores_only_empty_gitkeep_files() {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path();
        fs::create_dir_all(root.join("inbox")).unwrap();
        fs::write(root.join("inbox/.gitkeep"), b"").unwrap();

        let mut files = Vec::new();
        let mut report = ValidationReport::default();
        walk_markdown(root, root, &mut files, &mut report).unwrap();
        assert!(report.errors.is_empty());

        fs::write(root.join("inbox/.gitkeep"), b"not an empty placeholder").unwrap();
        let mut files = Vec::new();
        let mut report = ValidationReport::default();
        walk_markdown(root, root, &mut files, &mut report).unwrap();

        assert!(report.errors.iter().any(|error| error.contains(".gitkeep")));
    }

    #[test]
    fn validates_attachment_content_extension_and_per_file_size() {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path();
        let attachments = root.join("attachments");
        fs::create_dir_all(&attachments).unwrap();

        fs::write(attachments.join("plain-note.txt"), b"valid UTF-8 text\n").unwrap();
        fs::write(
            attachments.join("mismatched.txt"),
            b"\x89PNG\r\n\x1a\nnot-a-complete-image-but-a-recognized-signature",
        )
        .unwrap();
        fs::write(attachments.join("active.svg"), b"<svg><script/></svg>").unwrap();

        let mut exact_limit = fs::File::create(attachments.join("maximum-size.txt")).unwrap();
        exact_limit
            .write_all(&vec![
                b'a';
                crate::attachment::MAX_ATTACHMENT_BYTES as usize
            ])
            .unwrap();

        let mut report = ValidationReport::default();
        scan_attachments(root, &mut report).unwrap();

        assert!(report
            .errors
            .iter()
            .any(|error| error.contains("active.svg") && error.contains("not an allowed")));
        assert!(report
            .warnings
            .iter()
            .any(|warning| warning.contains("mismatched.txt") && warning.contains("extension")));
        assert!(!report
            .errors
            .iter()
            .any(|error| error.contains("maximum-size.txt")));
        assert!(!report
            .warnings
            .iter()
            .any(|warning| warning.contains("maximum-size.txt")));
    }

    #[test]
    fn rejects_oversized_attachment_and_warns_on_aggregate_growth() {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path();
        let attachments = root.join("attachments");
        fs::create_dir_all(&attachments).unwrap();

        let oversized = attachments.join("oversized.txt");
        let file = fs::File::create(&oversized).unwrap();
        file.set_len(crate::attachment::WARN_ATTACHMENT_TOTAL_BYTES + 1)
            .unwrap();

        let mut report = ValidationReport::default();
        scan_attachments(root, &mut report).unwrap();

        assert!(report
            .errors
            .iter()
            .any(|error| error.contains("oversized.txt") && error.contains("10 MiB")));
        assert!(report
            .warnings
            .iter()
            .any(|warning| warning.contains("100 MiB") && warning.contains("bytes")));
    }

    #[test]
    fn scans_plain_text_attachments_for_secrets_without_exposing_values() {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path();
        let attachments = root.join("attachments");
        fs::create_dir_all(&attachments).unwrap();
        fs::write(
            attachments.join("credentials.txt"),
            "service: example\napi_key = FICTITIOUS-SECRET-VALUE\npassword: FICTITIOUS-PASSWORD\n",
        )
        .unwrap();
        fs::write(
            attachments.join("private-key.txt"),
            "-----BEGIN PRIVATE KEY-----\nFICTITIOUS-PRIVATE-KEY-MATERIAL\n-----END PRIVATE KEY-----\n",
        )
        .unwrap();
        fs::write(
            attachments.join("ordinary.txt"),
            "ordinary project notes without credentials\n",
        )
        .unwrap();

        let mut report = ValidationReport::default();
        scan_attachments(root, &mut report).unwrap();

        assert!(report.warnings.iter().any(|warning| {
            warning.contains("credentials.txt:2") && warning.contains("credential assignment")
        }));
        assert!(report.warnings.iter().any(|warning| {
            warning.contains("credentials.txt:3") && warning.contains("credential assignment")
        }));
        assert!(report.warnings.iter().any(|warning| {
            warning.contains("private-key.txt:1") && warning.contains("private-key material")
        }));
        let warnings = report.warnings.join("\n");
        for secret in [
            "FICTITIOUS-SECRET-VALUE",
            "FICTITIOUS-PASSWORD",
            "FICTITIOUS-PRIVATE-KEY-MATERIAL",
        ] {
            assert!(!warnings.contains(secret), "secret value leaked in warning");
        }
        assert!(!report
            .warnings
            .iter()
            .any(|warning| warning.contains("ordinary.txt")));
    }

    #[cfg(unix)]
    #[test]
    fn attachment_validation_does_not_follow_symlinks_or_count_their_targets() {
        use std::os::unix::fs::symlink;

        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path().join("root");
        let outside = temporary.path().join("outside.txt");
        fs::create_dir_all(root.join("attachments")).unwrap();
        fs::write(&outside, vec![b'x'; 1024]).unwrap();
        symlink(&outside, root.join("attachments/external.txt")).unwrap();

        let mut report = ValidationReport::default();
        scan_attachments(&root, &mut report).unwrap();

        assert!(report
            .errors
            .iter()
            .any(|error| error.contains("external.txt")
                && error.contains("symlink escapes the instance root")));
        assert!(!report.errors.iter().any(|error| {
            error.contains("external.txt") && error.contains("attachment content is not an allowed")
        }));
        assert!(!report
            .warnings
            .iter()
            .any(|warning| { warning.contains("external.txt") && warning.contains("extension") }));
    }
}
