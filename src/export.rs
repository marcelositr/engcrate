use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, Serialize)]
pub struct ExportItem {
    pub source: String,
    pub destination: String,
    pub bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExportReport {
    pub source: String,
    pub destination: String,
    pub dry_run: bool,
    pub files: usize,
    pub total_bytes: u64,
    pub warnings: Vec<String>,
    pub items: Vec<ExportItem>,
}

/// Build a read-only export inventory. No destination or source files are changed.
pub fn plan_export(source: &Path, destination: &Path) -> Result<ExportReport, String> {
    let root = source.canonicalize().map_err(|error| {
        format!(
            "{}: cannot resolve export source: {error}",
            source.display()
        )
    })?;
    if !root.is_dir() {
        return Err(format!(
            "{}: export source must be an instance directory",
            root.display()
        ));
    }
    crate::load_marker(&root)?;

    let destination = resolve_destination(destination)?;
    if destination.starts_with(&root) || root.starts_with(&destination) {
        return Err("export source and destination trees must not overlap".to_string());
    }

    let mut files = Vec::new();
    for name in ["README.md", "AGENTS.md"] {
        let path = root.join(name);
        collect_file(&root, &path, &mut files)?;
    }
    for name in ["inbox", "projects", "reference", "archive", "attachments"] {
        let path = root.join(name);
        match fs::symlink_metadata(&path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(format!(
                    "{}: cannot inspect export path: {error}",
                    path.display()
                ))
            }
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Err(format!(
                    "{}: symlinks are not followed during export",
                    path.display()
                ));
            }
            Ok(metadata) if !metadata.is_dir() => {
                return Err(format!("{}: expected a regular directory", path.display()));
            }
            Ok(_) => collect_directory(&root, &path, &mut files)?,
        }
    }

    files.sort();
    let mut items = Vec::with_capacity(files.len());
    let mut total_bytes = 0_u64;
    for relative in files {
        let path = root.join(&relative);
        let metadata = fs::symlink_metadata(&path)
            .map_err(|error| format!("{}: cannot inspect export file: {error}", path.display()))?;
        if metadata.file_type().is_symlink() || !metadata.is_file() {
            return Err(format!(
                "{}: export accepts regular files only; symlinks and special files are rejected",
                path.display()
            ));
        }
        let bytes = metadata.len();
        total_bytes = total_bytes.saturating_add(bytes);
        items.push(ExportItem {
            source: relative.to_string_lossy().replace('\\', "/"),
            destination: relative.to_string_lossy().replace('\\', "/"),
            bytes,
        });
    }

    let mut warnings = Vec::new();
    let attachment_bytes = items
        .iter()
        .filter(|item| item.source.starts_with("attachments/"))
        .fold(0_u64, |sum, item| sum.saturating_add(item.bytes));
    if attachment_bytes > 100 * 1024 * 1024 {
        warnings.push(format!(
            "stored attachments total {} bytes, exceeding the 100 MiB repository-growth warning threshold",
            attachment_bytes
        ));
    }

    Ok(ExportReport {
        source: root.display().to_string(),
        destination: destination.display().to_string(),
        dry_run: true,
        files: items.len(),
        total_bytes,
        warnings,
        items,
    })
}

fn resolve_destination(path: &Path) -> Result<PathBuf, String> {
    let name = path
        .file_name()
        .ok_or_else(|| format!("{}: destination must name a directory", path.display()))?;
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
        .canonicalize()
        .map_err(|error| {
            format!(
                "{}: cannot resolve destination parent: {error}",
                path.display()
            )
        })?;
    let destination = parent.join(name);
    match fs::symlink_metadata(&destination) {
        Ok(metadata) if metadata.file_type().is_symlink() => Err(format!(
            "{}: export destination must not be a symlink",
            destination.display()
        )),
        Ok(metadata) if !metadata.is_dir() => Err(format!(
            "{}: export destination exists and is not a directory",
            destination.display()
        )),
        Ok(_) => {
            let mut entries = fs::read_dir(&destination).map_err(|error| {
                format!(
                    "{}: cannot inspect destination: {error}",
                    destination.display()
                )
            })?;
            if entries.next().is_some() {
                Err(format!(
                    "{}: export destination is not empty; refusing to overwrite existing content",
                    destination.display()
                ))
            } else {
                Ok(destination)
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(destination),
        Err(error) => Err(format!(
            "{}: cannot inspect destination: {error}",
            destination.display()
        )),
    }
}

fn collect_file(root: &Path, path: &Path, files: &mut Vec<PathBuf>) -> Result<(), String> {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!(
            "{}: cannot inspect export file: {error}",
            path.display()
        )),
        Ok(metadata) if metadata.file_type().is_symlink() => Err(format!(
            "{}: symlinks are not followed during export",
            path.display()
        )),
        Ok(metadata) if metadata.is_file() => {
            let relative = path
                .strip_prefix(root)
                .map_err(|_| "export path escaped instance root".to_string())?;
            files.push(relative.to_path_buf());
            Ok(())
        }
        Ok(_) => Err(format!("{}: expected a regular file", path.display())),
    }
}

fn collect_directory(
    root: &Path,
    directory: &Path,
    files: &mut Vec<PathBuf>,
) -> Result<(), String> {
    let mut entries = fs::read_dir(directory)
        .map_err(|error| {
            format!(
                "{}: cannot read export directory: {error}",
                directory.display()
            )
        })?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| {
            format!(
                "{}: cannot read directory entry: {error}",
                directory.display()
            )
        })?;
    entries.sort_by_key(|entry| entry.file_name());

    for entry in entries {
        let path = entry.path();
        let name = entry.file_name();
        if name == ".git" || name == ".obsidian" {
            continue;
        }
        let metadata = fs::symlink_metadata(&path)
            .map_err(|error| format!("{}: cannot inspect export entry: {error}", path.display()))?;
        if metadata.file_type().is_symlink() {
            return Err(format!(
                "{}: symlinks are not followed during export",
                path.display()
            ));
        }
        if metadata.is_dir() {
            collect_directory(root, &path, files)?;
        } else if metadata.is_file() {
            let relative = path
                .strip_prefix(root)
                .map_err(|_| "export path escaped instance root".to_string())?;
            files.push(relative.to_path_buf());
        } else {
            return Err(format!(
                "{}: special filesystem entries are not exportable",
                path.display()
            ));
        }
    }
    Ok(())
}
