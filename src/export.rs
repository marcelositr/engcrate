use serde::Serialize;
use std::{
    fs,
    path::{Component, Path, PathBuf},
};

#[cfg(unix)]
use std::os::fd::{AsRawFd, FromRawFd};
#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;

const MAX_EXPORT_ENTRIES: usize = 4096;
const MAX_EXPORT_DEPTH: usize = 32;

#[derive(Default)]
struct ExportScanBudget {
    entries: usize,
}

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
    pub applied: bool,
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
    crate::import::ensure_no_pending_import(&root, "export")?;

    let destination = resolve_destination(destination)?;
    if destination.starts_with(&root) || root.starts_with(&destination) {
        return Err("export source and destination trees must not overlap".to_string());
    }

    let mut files = Vec::new();
    let mut budget = ExportScanBudget::default();
    for name in ["README.md", "AGENTS.md"] {
        let path = root.join(name);
        collect_file(&root, &path, &mut files, &mut budget)?;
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
            Ok(_) => {
                count_export_entry(&mut budget, &path)?;
                collect_directory(&root, &path, &mut files, &mut budget, 1)?;
            }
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
        let portable_path = portable_relative_path(&relative)?;
        items.push(ExportItem {
            source: portable_path.clone(),
            destination: portable_path,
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
        applied: false,
        files: items.len(),
        total_bytes,
        warnings,
        items,
    })
}

/// Build an export report and optionally publish the complete tree.
///
/// Publication is staged beside the destination and made visible with one
/// same-filesystem directory rename. The source tree is never modified.
pub fn export_path(source: &Path, destination: &Path, apply: bool) -> Result<ExportReport, String> {
    let mut report = plan_export(source, destination)?;
    report.dry_run = !apply;

    if apply {
        publish_export(&report)?;
        report.applied = true;
    }

    Ok(report)
}

fn publish_export(report: &ExportReport) -> Result<(), String> {
    let source_root = Path::new(&report.source);
    let destination = Path::new(&report.destination);
    let parent = destination.parent().ok_or_else(|| {
        format!(
            "{}: destination has no parent directory",
            destination.display()
        )
    })?;

    #[cfg(unix)]
    let source_directory =
        open_directory_tree_without_following_symlinks(source_root).map_err(|error| {
            format!(
                "{}: cannot safely open export source: {error}",
                source_root.display()
            )
        })?;

    // On Linux, retain a handle to the destination parent and create staging
    // through /proc/self/fd. This pins both staging and final publication to
    // the same directory even if its pathname is replaced concurrently.
    #[cfg(target_os = "linux")]
    let parent_directory =
        open_directory_tree_without_following_symlinks(parent).map_err(|error| {
            format!(
                "{}: cannot safely open destination parent: {error}",
                parent.display()
            )
        })?;

    #[cfg(target_os = "linux")]
    let staging_parent = PathBuf::from(format!("/proc/self/fd/{}", parent_directory.as_raw_fd()));
    #[cfg(not(target_os = "linux"))]
    let staging_parent = parent.to_path_buf();

    let staging = tempfile::Builder::new()
        .prefix(".engcrate-export-")
        .tempdir_in(&staging_parent)
        .map_err(|error| {
            format!(
                "{}: cannot create export staging directory: {error}",
                parent.display()
            )
        })?;

    for item in &report.items {
        let source = source_root.join(&item.source);
        let target = staging.path().join(&item.destination);
        let target_parent = target
            .parent()
            .ok_or_else(|| format!("{}: export item has no parent directory", target.display()))?;
        fs::create_dir_all(target_parent).map_err(|error| {
            format!(
                "{}: cannot create staged export directory: {error}",
                target_parent.display()
            )
        })?;

        #[cfg(unix)]
        let copied = copy_relative_file_without_following_symlinks(
            &source_directory,
            &item.source,
            &target,
            item.bytes,
        )
        .map_err(|error| {
            format!(
                "{}: cannot safely copy source into export staging: {error}",
                source.display()
            )
        })?;

        #[cfg(not(unix))]
        let copied = copy_source_file_without_following_symlinks(&source, &target, item.bytes)
            .map_err(|error| {
                format!(
                    "{}: cannot safely copy source into export staging: {error}",
                    source.display()
                )
            })?;
        if copied != item.bytes {
            return Err(format!(
                "{}: source changed during export copy; expected {} bytes, copied {}",
                source.display(),
                item.bytes,
                copied
            ));
        }
    }

    sync_directory_tree(staging.path())?;

    #[cfg(target_os = "linux")]
    {
        let staging_name = staging
            .path()
            .file_name()
            .ok_or_else(|| "staging directory has no filename".to_string())?;
        let destination_name = destination
            .file_name()
            .ok_or_else(|| "destination has no filename".to_string())?;
        publish_staging_directory_at(&parent_directory, staging_name, destination_name).map_err(
            |error| {
                format!(
                    "{}: cannot publish complete export directory: {error}",
                    destination.display()
                )
            },
        )?;
        // The TempDir guard now points at a name that was moved by renameat.
        // Its drop is harmless and remains anchored to the retained parent fd.
    }

    #[cfg(not(target_os = "linux"))]
    {
        // Recheck immediately before publication. Non-Linux Unix platforms
        // retain path-based publication and its documented race limitation.
        resolve_destination(destination)?;
        let staging_path = staging.keep();
        if let Err(error) = fs::rename(&staging_path, destination) {
            let cleanup = fs::remove_dir_all(&staging_path);
            let cleanup_note = cleanup
                .err()
                .map(|cleanup_error| format!("; staging cleanup also failed: {cleanup_error}"))
                .unwrap_or_default();
            return Err(format!(
                "{}: cannot publish complete export directory: {error}{cleanup_note}",
                destination.display()
            ));
        }
        crate::sync_directory(parent).map_err(|error| {
            format!(
                "{}: export was published, but its parent directory could not be synchronized: {error}",
                destination.display()
            )
        })?;
    }

    Ok(())
}

#[cfg(target_os = "linux")]
fn publish_staging_directory_at(
    parent: &fs::File,
    staging_name: &std::ffi::OsStr,
    destination_name: &std::ffi::OsStr,
) -> std::io::Result<()> {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;

    let staging_name = CString::new(staging_name.as_bytes()).map_err(|_| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "staging name contains NUL",
        )
    })?;
    let destination_name = CString::new(destination_name.as_bytes()).map_err(|_| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "destination name contains NUL",
        )
    })?;

    // Inspect the destination relative to the pinned parent. Opening an
    // existing directory with O_NOFOLLOW prevents a symlink swap from being
    // followed while checking whether the allowed empty directory is empty.
    let mut metadata: libc::stat = unsafe { std::mem::zeroed() };
    let result = unsafe {
        libc::fstatat(
            parent.as_raw_fd(),
            destination_name.as_ptr(),
            &mut metadata,
            libc::AT_SYMLINK_NOFOLLOW,
        )
    };
    if result == 0 {
        if (metadata.st_mode & libc::S_IFMT) == libc::S_IFLNK {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "export destination must not be a symlink",
            ));
        }
        if (metadata.st_mode & libc::S_IFMT) != libc::S_IFDIR {
            return Err(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                "export destination exists and is not a directory",
            ));
        }

        let fd = unsafe {
            libc::openat(
                parent.as_raw_fd(),
                destination_name.as_ptr(),
                libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC,
            )
        };
        if fd < 0 {
            return Err(std::io::Error::last_os_error());
        }
        let destination_directory = unsafe { fs::File::from_raw_fd(fd) };
        let entries = fs::read_dir(format!(
            "/proc/self/fd/{}",
            destination_directory.as_raw_fd()
        ))?;
        if entries.into_iter().next().is_some() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::DirectoryNotEmpty,
                "export destination is not empty; refusing to overwrite existing content",
            ));
        }
    } else {
        let error = std::io::Error::last_os_error();
        if error.kind() != std::io::ErrorKind::NotFound {
            return Err(error);
        }
    }

    let result = unsafe {
        libc::renameat(
            parent.as_raw_fd(),
            staging_name.as_ptr(),
            parent.as_raw_fd(),
            destination_name.as_ptr(),
        )
    };
    if result < 0 {
        return Err(std::io::Error::last_os_error());
    }
    parent.sync_all().map_err(|error| {
        std::io::Error::new(
            error.kind(),
            format!(
                "export was published, but its parent directory could not be synchronized: {error}"
            ),
        )
    })?;
    Ok(())
}

/// Open an absolute directory path one component at a time without following symlinks.
#[cfg(unix)]
fn open_directory_tree_without_following_symlinks(path: &Path) -> std::io::Result<fs::File> {
    use std::ffi::CString;

    let mut current = fs::File::open("/")?;
    for component in path.components() {
        let name = match component {
            Component::RootDir => continue,
            Component::Normal(name) => name,
            _ => {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    "source root contains a non-normal path component",
                ));
            }
        };
        let name = CString::new(name.as_bytes()).map_err(|_| {
            std::io::Error::new(std::io::ErrorKind::InvalidInput, "source path contains NUL")
        })?;
        let fd = unsafe {
            libc::openat(
                current.as_raw_fd(),
                name.as_ptr(),
                libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC,
            )
        };
        if fd < 0 {
            return Err(std::io::Error::last_os_error());
        }
        current = unsafe { fs::File::from_raw_fd(fd) };
    }
    Ok(current)
}

/// Traverse every source component relative to validated directory handles.
#[cfg(unix)]
fn copy_relative_file_without_following_symlinks(
    source_root: &fs::File,
    relative: &str,
    target: &Path,
    expected_bytes: u64,
) -> std::io::Result<u64> {
    use std::ffi::CString;

    let components: Vec<_> = relative.split('/').collect();
    let (filename, directories) = components.split_last().ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, "source path is empty")
    })?;
    let mut current = source_root.try_clone()?;

    for component in directories {
        let name = CString::new(component.as_bytes()).map_err(|_| {
            std::io::Error::new(std::io::ErrorKind::InvalidInput, "source path contains NUL")
        })?;
        let fd = unsafe {
            libc::openat(
                current.as_raw_fd(),
                name.as_ptr(),
                libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC,
            )
        };
        if fd < 0 {
            return Err(std::io::Error::last_os_error());
        }
        current = unsafe { fs::File::from_raw_fd(fd) };
    }

    let filename = CString::new(filename.as_bytes()).map_err(|_| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "source filename contains NUL",
        )
    })?;
    let fd = unsafe {
        libc::openat(
            current.as_raw_fd(),
            filename.as_ptr(),
            libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_CLOEXEC | libc::O_NONBLOCK,
        )
    };
    if fd < 0 {
        return Err(std::io::Error::last_os_error());
    }
    let mut input = unsafe { fs::File::from_raw_fd(fd) };
    let metadata_before = input.metadata()?;
    if !metadata_before.is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "source is not a regular file",
        ));
    }
    if metadata_before.len() != expected_bytes {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!(
                "source changed after export planning; expected {expected_bytes} bytes, found {}",
                metadata_before.len()
            ),
        ));
    }

    let mut output = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(target)?;
    let copied = std::io::copy(&mut input, &mut output)?;
    ensure_source_metadata_unchanged(&metadata_before, &input.metadata()?)?;
    Ok(copied)
}

#[cfg(unix)]
fn ensure_source_metadata_unchanged(
    before: &fs::Metadata,
    after: &fs::Metadata,
) -> std::io::Result<()> {
    use std::os::unix::fs::MetadataExt;

    if before.dev() != after.dev()
        || before.ino() != after.ino()
        || before.len() != after.len()
        || before.mtime() != after.mtime()
        || before.mtime_nsec() != after.mtime_nsec()
        || before.ctime() != after.ctime()
        || before.ctime_nsec() != after.ctime_nsec()
    {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "source changed while being copied",
        ));
    }
    Ok(())
}

#[cfg(not(unix))]
fn ensure_source_metadata_unchanged(
    before: &fs::Metadata,
    after: &fs::Metadata,
) -> std::io::Result<()> {
    if before.len() != after.len() || before.modified()? != after.modified()? {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "source changed while being copied",
        ));
    }
    Ok(())
}

/// Non-Unix fallback. Path-based source opening does not provide the
/// descriptor-relative symlink and directory-race protections used on Unix.
#[cfg(not(unix))]
fn copy_source_file_without_following_symlinks(
    source: &Path,
    target: &Path,
    expected_bytes: u64,
) -> std::io::Result<u64> {
    let mut input = fs::OpenOptions::new().read(true).open(source)?;
    let metadata_before = input.metadata()?;
    if !metadata_before.is_file() || metadata_before.len() != expected_bytes {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "source is not a regular file or changed after export planning",
        ));
    }
    let mut output = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(target)?;
    let copied = std::io::copy(&mut input, &mut output)?;
    ensure_source_metadata_unchanged(&metadata_before, &input.metadata()?)?;
    Ok(copied)
}

fn sync_directory_tree(directory: &Path) -> Result<(), String> {
    let metadata = fs::symlink_metadata(directory).map_err(|error| {
        format!(
            "{}: cannot inspect staged directory: {error}",
            directory.display()
        )
    })?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err(format!(
            "{}: staged export contains a non-directory path where a directory was expected",
            directory.display()
        ));
    }

    for entry in fs::read_dir(directory).map_err(|error| {
        format!(
            "{}: cannot list staged directory: {error}",
            directory.display()
        )
    })? {
        let entry = entry.map_err(|error| {
            format!(
                "{}: cannot inspect staged directory entry: {error}",
                directory.display()
            )
        })?;
        let path = entry.path();
        let metadata = fs::symlink_metadata(&path)
            .map_err(|error| format!("{}: cannot inspect staged entry: {error}", path.display()))?;
        if metadata.file_type().is_symlink() {
            return Err(format!(
                "{}: staged export unexpectedly contains a symlink",
                path.display()
            ));
        }
        if metadata.is_dir() {
            sync_directory_tree(&path)?;
        } else if metadata.is_file() {
            fs::File::open(&path)
                .and_then(|file| file.sync_all())
                .map_err(|error| {
                    format!(
                        "{}: cannot sync staged export file: {error}",
                        path.display()
                    )
                })?;
        } else {
            return Err(format!(
                "{}: staged export contains a special filesystem entry",
                path.display()
            ));
        }
    }
    crate::sync_directory(directory)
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

fn portable_relative_path(path: &Path) -> Result<String, String> {
    let mut components = Vec::new();
    for component in path.components() {
        let Component::Normal(name) = component else {
            return Err(format!(
                "{}: export path contains a non-normal component",
                path.display()
            ));
        };
        let name = name.to_str().ok_or_else(|| {
            format!(
                "{}: export path contains a non-UTF-8 filename",
                path.display()
            )
        })?;
        if name.contains('\\') {
            return Err(format!(
                "{}: export path contains a backslash and is not portable",
                path.display()
            ));
        }
        components.push(name);
    }
    if components.is_empty() {
        return Err("export path must not be empty".to_string());
    }
    Ok(components.join("/"))
}

fn count_export_entry(budget: &mut ExportScanBudget, path: &Path) -> Result<(), String> {
    budget.entries = budget.entries.saturating_add(1);
    if budget.entries > MAX_EXPORT_ENTRIES {
        return Err(format!(
            "{}: export source exceeds the {MAX_EXPORT_ENTRIES}-entry inspection limit",
            path.display()
        ));
    }
    Ok(())
}

fn collect_file(
    root: &Path,
    path: &Path,
    files: &mut Vec<PathBuf>,
    budget: &mut ExportScanBudget,
) -> Result<(), String> {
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
            count_export_entry(budget, path)?;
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
    budget: &mut ExportScanBudget,
    initial_depth: usize,
) -> Result<(), String> {
    let mut stack = vec![(directory.to_path_buf(), initial_depth)];
    while let Some((current, depth)) = stack.pop() {
        if depth > MAX_EXPORT_DEPTH {
            return Err(format!(
                "{}: export source exceeds the {MAX_EXPORT_DEPTH}-level directory depth limit",
                current.display()
            ));
        }
        let mut entries = fs::read_dir(&current)
            .map_err(|error| {
                format!(
                    "{}: cannot read export directory: {error}",
                    current.display()
                )
            })?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| {
                format!(
                    "{}: cannot read directory entry: {error}",
                    current.display()
                )
            })?;
        entries.sort_by_key(|entry| entry.file_name());

        for entry in entries {
            let path = entry.path();
            let name = entry.file_name();
            if name == ".git" || name == ".obsidian" {
                continue;
            }
            count_export_entry(budget, &path)?;
            let metadata = fs::symlink_metadata(&path).map_err(|error| {
                format!("{}: cannot inspect export entry: {error}", path.display())
            })?;
            if metadata.file_type().is_symlink() {
                return Err(format!(
                    "{}: symlinks are not followed during export",
                    path.display()
                ));
            }
            if metadata.is_file() && name == ".gitkeep" && metadata.len() == 0 {
                continue;
            }
            if metadata.is_dir() {
                stack.push((path, depth + 1));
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
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use tempfile::tempdir;

    fn instance(root: &Path) {
        fs::create_dir_all(root.join(".engcrate")).unwrap();
        fs::write(
            root.join(".engcrate/instance.json"),
            serde_json::to_vec(&json!({
                "format_version": 1,
                "instance_id": "123e4567-e89b-12d3-a456-426614174000",
                "created_at": "2026-01-01T00:00:00Z"
            }))
            .unwrap(),
        )
        .unwrap();
        for directory in ["inbox", "projects", "reference", "archive", "attachments"] {
            fs::create_dir_all(root.join(directory)).unwrap();
        }
    }

    #[test]
    fn export_rejects_excessive_source_entry_count() {
        let temporary = tempdir().unwrap();
        let root = temporary.path().join("instance");
        instance(&root);
        let attachments = root.join("attachments");
        for index in 0..=MAX_EXPORT_ENTRIES {
            fs::write(attachments.join(format!("file-{index}.txt")), b"x").unwrap();
        }

        let error = plan_export(&root, &temporary.path().join("export")).unwrap_err();
        assert!(error.contains("export source"));
        assert!(error.contains("entry inspection limit"));
    }

    #[test]
    fn export_rejects_excessive_source_directory_depth() {
        let temporary = tempdir().unwrap();
        let root = temporary.path().join("instance");
        instance(&root);
        let mut nested = root.join("attachments");
        for index in 0..=MAX_EXPORT_DEPTH {
            nested.push(format!("d{index}"));
        }
        fs::create_dir_all(&nested).unwrap();

        let error = plan_export(&root, &temporary.path().join("export")).unwrap_err();
        assert!(error.contains("directory depth limit"));
    }

    #[test]
    fn empty_instance_has_an_empty_export_inventory() {
        let temporary = tempdir().unwrap();
        let root = temporary.path().join("instance");
        instance(&root);

        let report = plan_export(&root, &temporary.path().join("export")).unwrap();

        assert!(report.dry_run);
        assert_eq!(report.files, 0);
        assert_eq!(report.total_bytes, 0);
        assert!(report.items.is_empty());
        assert!(!temporary.path().join("export").exists());
    }

    #[test]
    fn inventory_ignores_empty_gitkeep_and_preserves_non_empty_files() {
        let temporary = tempdir().unwrap();
        let root = temporary.path().join("instance");
        instance(&root);
        let files = [
            ("README.md", b"readme".as_slice()),
            ("AGENTS.md", b"agents".as_slice()),
            ("inbox/.gitkeep", b"keep".as_slice()),
            ("reference/.gitkeep", b"".as_slice()),
            ("inbox/capture.md", b"capture".as_slice()),
            ("projects/demo/state.md", b"state".as_slice()),
            ("reference/manual.md", b"reference".as_slice()),
            ("archive/old.md", b"archive".as_slice()),
            (
                "attachments/unknown.bin",
                b"preserve these bytes".as_slice(),
            ),
            ("templates/example.md", b"template".as_slice()),
            (".engcrate/private.json", b"private".as_slice()),
            ("inbox/.git/config", b"git metadata".as_slice()),
            (
                "reference/.obsidian/workspace.json",
                b"obsidian metadata".as_slice(),
            ),
        ];
        for (relative, bytes) in files {
            let path = root.join(relative);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, bytes).unwrap();
        }

        let report = plan_export(&root, &temporary.path().join("export")).unwrap();
        let paths: Vec<_> = report
            .items
            .iter()
            .map(|item| item.source.as_str())
            .collect();

        assert_eq!(
            paths,
            vec![
                "AGENTS.md",
                "README.md",
                "archive/old.md",
                "attachments/unknown.bin",
                "inbox/.gitkeep",
                "inbox/capture.md",
                "projects/demo/state.md",
                "reference/manual.md",
            ]
        );
        assert_eq!(report.files, 8);
        let expected_bytes: u64 = [
            b"readme".len(),
            b"agents".len(),
            b"keep".len(),
            b"capture".len(),
            b"state".len(),
            b"reference".len(),
            b"archive".len(),
            b"preserve these bytes".len(),
        ]
        .iter()
        .map(|bytes| *bytes as u64)
        .sum();

        assert_eq!(report.total_bytes, expected_bytes);
        let attachment = report
            .items
            .iter()
            .find(|item| item.source == "attachments/unknown.bin")
            .unwrap();
        assert_eq!(attachment.bytes, b"preserve these bytes".len() as u64);
        assert_eq!(attachment.destination, attachment.source);
    }

    #[cfg(unix)]
    #[test]
    fn detects_same_size_source_rewrite_during_copy_window() {
        let temporary = tempdir().unwrap();
        let source = temporary.path().join("source.md");
        fs::write(&source, b"original bytes").unwrap();

        let before = fs::metadata(&source).unwrap();

        // Some filesystems expose coarse timestamp resolution. Ensure the
        // rewrite crosses a timestamp boundary before comparing metadata.
        std::thread::sleep(std::time::Duration::from_millis(1100));
        fs::write(&source, b"rewritten data").unwrap();
        let after = fs::metadata(&source).unwrap();

        let error = ensure_source_metadata_unchanged(&before, &after).unwrap_err();

        assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
        assert!(error
            .to_string()
            .contains("source changed while being copied"));
    }

    #[test]
    fn dry_run_export_does_not_create_destination() {
        let temporary = tempdir().unwrap();
        let root = temporary.path().join("instance");
        let destination = temporary.path().join("export");
        instance(&root);
        fs::write(root.join("README.md"), b"unchanged source").unwrap();

        let report = export_path(&root, &destination, false).unwrap();

        assert!(report.dry_run);
        assert!(!report.applied);
        assert!(!destination.exists());
        assert_eq!(
            fs::read(root.join("README.md")).unwrap(),
            b"unchanged source"
        );
    }

    #[test]
    fn apply_publishes_exact_bytes_and_leaves_source_unchanged() {
        let temporary = tempdir().unwrap();
        let root = temporary.path().join("instance");
        let destination = temporary.path().join("export");
        instance(&root);
        let files = [
            ("README.md", b"readme bytes".as_slice()),
            ("inbox/note.md", b"markdown bytes".as_slice()),
            ("attachments/data.bin", b"\x00\x01binary\xff".as_slice()),
            (".engcrate/private.json", b"private metadata".as_slice()),
        ];
        for (relative, bytes) in files {
            let path = root.join(relative);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, bytes).unwrap();
        }

        let source_readme = fs::read(root.join("README.md")).unwrap();
        let source_note = fs::read(root.join("inbox/note.md")).unwrap();
        let source_attachment = fs::read(root.join("attachments/data.bin")).unwrap();

        let report = export_path(&root, &destination, true).unwrap();

        assert!(!report.dry_run);
        assert!(report.applied);
        assert_eq!(
            fs::read(destination.join("README.md")).unwrap(),
            source_readme
        );
        assert_eq!(
            fs::read(destination.join("inbox/note.md")).unwrap(),
            source_note
        );
        assert_eq!(
            fs::read(destination.join("attachments/data.bin")).unwrap(),
            source_attachment
        );
        assert!(!destination.join(".engcrate").exists());
        assert_eq!(fs::read(root.join("README.md")).unwrap(), source_readme);
        assert_eq!(fs::read(root.join("inbox/note.md")).unwrap(), source_note);
        assert_eq!(
            fs::read(root.join("attachments/data.bin")).unwrap(),
            source_attachment
        );
    }

    #[test]
    fn apply_preserves_relative_markdown_links_and_their_targets() {
        let temporary = tempdir().unwrap();
        let root = temporary.path().join("instance");
        let destination = temporary.path().join("export");
        instance(&root);

        let note = b"---\\ntitle: Linked note\\n---\\n\\nSee [project state](../projects/demo/state.md).\\n";
        let target = b"# Project state\\n\\nPreserved target.\\n";
        fs::write(root.join("inbox/linked.md"), note).unwrap();
        fs::create_dir_all(root.join("projects/demo")).unwrap();
        fs::write(root.join("projects/demo/state.md"), target).unwrap();

        let report = export_path(&root, &destination, true).unwrap();

        assert!(report.applied);
        assert_eq!(fs::read(destination.join("inbox/linked.md")).unwrap(), note);
        assert_eq!(
            fs::read(destination.join("projects/demo/state.md")).unwrap(),
            target
        );
        let exported_note = fs::read_to_string(destination.join("inbox/linked.md")).unwrap();
        assert!(exported_note.contains("[project state](../projects/demo/state.md)"));
    }

    #[test]
    fn apply_publishes_into_an_existing_empty_destination() {
        let temporary = tempdir().unwrap();
        let root = temporary.path().join("instance");
        let destination = temporary.path().join("export");
        instance(&root);
        fs::write(root.join("README.md"), b"readme").unwrap();
        fs::create_dir(&destination).unwrap();

        let report = export_path(&root, &destination, true).unwrap();

        assert!(report.applied);
        assert_eq!(fs::read(destination.join("README.md")).unwrap(), b"readme");
    }

    #[test]
    fn failed_staging_does_not_publish_a_partial_destination() {
        let temporary = tempdir().unwrap();
        let root = temporary.path().join("instance");
        let destination = temporary.path().join("export");
        instance(&root);
        fs::write(root.join("README.md"), b"readme").unwrap();
        fs::write(root.join("inbox/note.md"), b"note").unwrap();

        let report = plan_export(&root, &destination).unwrap();
        fs::remove_file(root.join("inbox/note.md")).unwrap();

        let error = publish_export(&report).unwrap_err();

        assert!(error.contains("cannot safely copy source into export staging"));
        assert!(!destination.exists());
        let staging_remains = fs::read_dir(temporary.path()).unwrap().any(|entry| {
            entry
                .unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with(".engcrate-export-")
        });
        assert!(!staging_remains);
    }

    #[test]
    fn refuses_source_and_destination_overlap() {
        let temporary = tempdir().unwrap();
        let root = temporary.path().join("instance");
        instance(&root);

        let error = plan_export(&root, &root.join("export")).unwrap_err();

        assert!(error.contains("must not overlap"));
    }

    #[test]
    fn refuses_non_empty_destination_without_changing_it() {
        let temporary = tempdir().unwrap();
        let root = temporary.path().join("instance");
        let destination = temporary.path().join("export");
        instance(&root);
        fs::create_dir(&destination).unwrap();
        fs::write(destination.join("owned.txt"), b"user data").unwrap();

        let error = plan_export(&root, &destination).unwrap_err();

        assert!(error.contains("not empty"));
        assert_eq!(
            fs::read(destination.join("owned.txt")).unwrap(),
            b"user data"
        );
    }

    #[test]
    fn accepts_an_existing_empty_destination_without_writing_to_it() {
        let temporary = tempdir().unwrap();
        let root = temporary.path().join("instance");
        let destination = temporary.path().join("export");
        instance(&root);
        fs::create_dir(&destination).unwrap();

        let report = plan_export(&root, &destination).unwrap();

        assert!(report.dry_run);
        assert!(fs::read_dir(destination).unwrap().next().is_none());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn publication_stays_in_pinned_parent_if_parent_path_is_replaced() {
        use std::os::unix::fs::symlink;

        let temporary = tempdir().unwrap();
        let parent_path = temporary.path().join("destination-parent");
        let moved_parent = temporary.path().join("original-parent");
        let outside = temporary.path().join("outside");
        fs::create_dir(&parent_path).unwrap();
        fs::create_dir(&outside).unwrap();

        let parent = open_directory_tree_without_following_symlinks(&parent_path).unwrap();
        let staging_parent = PathBuf::from(format!("/proc/self/fd/{}", parent.as_raw_fd()));
        let staging = tempfile::Builder::new()
            .prefix(".engcrate-export-")
            .tempdir_in(staging_parent)
            .unwrap();
        fs::write(staging.path().join("note.md"), b"exported note").unwrap();
        let staging_name = staging.path().file_name().unwrap().to_os_string();

        fs::rename(&parent_path, &moved_parent).unwrap();
        symlink(&outside, &parent_path).unwrap();

        publish_staging_directory_at(&parent, &staging_name, std::ffi::OsStr::new("export"))
            .unwrap();

        assert_eq!(
            fs::read(moved_parent.join("export/note.md")).unwrap(),
            b"exported note"
        );
        assert!(!outside.join("export").exists());
    }

    #[cfg(unix)]
    #[test]
    fn refuses_source_replaced_by_symlink_after_planning() {
        use std::os::unix::fs::symlink;

        let temporary = tempdir().unwrap();
        let root = temporary.path().join("instance");
        let outside = temporary.path().join("outside-secret.txt");
        let destination = temporary.path().join("export");
        instance(&root);
        fs::write(root.join("inbox/note.md"), b"original note").unwrap();
        fs::write(&outside, b"external secret").unwrap();

        let report = plan_export(&root, &destination).unwrap();
        fs::remove_file(root.join("inbox/note.md")).unwrap();
        symlink(&outside, root.join("inbox/note.md")).unwrap();

        let error = publish_export(&report).unwrap_err();

        assert!(error.contains("cannot safely copy source"));
        assert_eq!(fs::read(&outside).unwrap(), b"external secret");
        assert!(!destination.exists());
        let staging_remains = fs::read_dir(temporary.path()).unwrap().any(|entry| {
            entry
                .unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with(".engcrate-export-")
        });
        assert!(!staging_remains);
    }

    #[cfg(unix)]
    #[test]
    fn refuses_parent_directory_replaced_by_symlink_after_planning() {
        use std::os::unix::fs::symlink;

        let temporary = tempdir().unwrap();
        let root = temporary.path().join("instance");
        let outside = temporary.path().join("outside");
        let destination = temporary.path().join("export");
        instance(&root);
        fs::write(root.join("inbox/note.md"), b"original note").unwrap();
        fs::create_dir(&outside).unwrap();
        fs::write(outside.join("note.md"), b"external secret").unwrap();

        let report = plan_export(&root, &destination).unwrap();
        fs::rename(root.join("inbox"), root.join("inbox-original")).unwrap();
        symlink(&outside, root.join("inbox")).unwrap();

        let error = publish_export(&report).unwrap_err();

        assert!(error.contains("cannot safely copy source into export staging"));
        assert_eq!(
            fs::read(outside.join("note.md")).unwrap(),
            b"external secret"
        );
        assert_eq!(
            fs::read(root.join("inbox-original/note.md")).unwrap(),
            b"original note"
        );
        assert!(!destination.exists());
        let staging_remains = fs::read_dir(temporary.path()).unwrap().any(|entry| {
            entry
                .unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with(".engcrate-export-")
        });
        assert!(!staging_remains);
    }

    #[cfg(unix)]
    #[test]
    fn refuses_backslash_filenames_that_could_escape_the_source_tree() {
        let temporary = tempdir().unwrap();
        let root = temporary.path().join("instance");
        let outside = temporary.path().join("outside");
        instance(&root);
        fs::write(&outside, b"external secret").unwrap();
        fs::write(root.join("inbox/..\\..\\outside"), b"attacker file").unwrap();

        let error = plan_export(&root, &temporary.path().join("export")).unwrap_err();

        assert!(error.contains("backslash"));
        assert_eq!(fs::read(&outside).unwrap(), b"external secret");
        assert!(!temporary.path().join("export").exists());
    }

    #[cfg(unix)]
    #[test]
    fn refuses_non_utf8_filenames_without_lossy_conversion() {
        use std::os::unix::ffi::OsStrExt;

        let temporary = tempdir().unwrap();
        let root = temporary.path().join("instance");
        instance(&root);
        let filename = std::ffi::OsStr::from_bytes(b"invalid-\xff.md");
        fs::write(root.join("inbox").join(filename), b"content").unwrap();

        let error = plan_export(&root, &temporary.path().join("export")).unwrap_err();

        assert!(error.contains("non-UTF-8 filename"));
        assert!(!temporary.path().join("export").exists());
    }

    #[cfg(unix)]
    #[test]
    fn refuses_symlinks_inside_exported_directories() {
        use std::os::unix::fs::symlink;

        let temporary = tempdir().unwrap();
        let root = temporary.path().join("instance");
        let outside = temporary.path().join("outside.txt");
        instance(&root);
        fs::write(&outside, b"outside").unwrap();
        symlink(&outside, root.join("inbox/escape.txt")).unwrap();

        let error = plan_export(&root, &temporary.path().join("export")).unwrap_err();

        assert!(error.contains("symlinks are not followed"));
    }

    #[cfg(unix)]
    #[test]
    fn refuses_symlink_destination() {
        use std::os::unix::fs::symlink;

        let temporary = tempdir().unwrap();
        let root = temporary.path().join("instance");
        let outside = temporary.path().join("outside");
        let destination = temporary.path().join("export");
        instance(&root);
        fs::create_dir(&outside).unwrap();
        symlink(&outside, &destination).unwrap();

        let error = plan_export(&root, &destination).unwrap_err();

        assert!(error.contains("destination must not be a symlink"));
        assert!(fs::read_dir(outside).unwrap().next().is_none());
    }

    #[cfg(unix)]
    #[test]
    fn refuses_special_files_inside_exported_directories() {
        use std::os::unix::net::UnixListener;

        let temporary = tempdir().unwrap();
        let root = temporary.path().join("instance");
        instance(&root);
        let socket_path = root.join("inbox/local.sock");
        let _socket = UnixListener::bind(&socket_path).unwrap();

        let error = plan_export(&root, &temporary.path().join("export")).unwrap_err();

        assert!(error.contains("special filesystem entries are not exportable"));
        assert!(!temporary.path().join("export").exists());
    }
}
