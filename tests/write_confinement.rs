#[cfg(unix)]
use std::os::unix::fs::symlink;

#[cfg(unix)]
use std::process::Command;

#[cfg(unix)]
use tempfile::tempdir;

#[cfg(unix)]
fn run(
    bin: &std::path::Path,
    cwd: &std::path::Path,
    config: &std::path::Path,
    args: &[&str],
) -> std::process::Output {
    Command::new(bin)
        .current_dir(cwd)
        .env("XDG_CONFIG_HOME", config)
        .env("HOME", config)
        .env("APPDATA", config)
        .env_remove("ENGCRATE_INSTANCE")
        .args(args)
        .output()
        .expect("engcrate process should start")
}

#[cfg(unix)]
fn run_with_stdin(
    bin: &std::path::Path,
    cwd: &std::path::Path,
    config: &std::path::Path,
    args: &[&str],
    input: &str,
) -> std::process::Output {
    use std::io::Write;
    use std::process::Stdio;

    let mut child = Command::new(bin)
        .current_dir(cwd)
        .env("XDG_CONFIG_HOME", config)
        .env("HOME", config)
        .env("APPDATA", config)
        .env_remove("ENGCRATE_INSTANCE")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("engcrate process should start");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().expect("wait for engcrate process")
}

#[cfg(unix)]
#[test]
fn write_commands_refuse_managed_directory_symlinks() {
    let temp = tempdir().unwrap();
    let vault = temp.path().join("knowledge");
    let config = temp.path().join("config");
    let bin = std::path::PathBuf::from(env!("CARGO_BIN_EXE_engcrate"));

    let init = run(
        &bin,
        temp.path(),
        &config,
        &["init", vault.to_str().unwrap()],
    );
    assert!(
        init.status.success(),
        "{}",
        String::from_utf8_lossy(&init.stderr)
    );

    let outside_inbox = temp.path().join("outside-inbox");
    std::fs::create_dir(&outside_inbox).unwrap();
    std::fs::remove_dir_all(vault.join("inbox")).unwrap();
    symlink(&outside_inbox, vault.join("inbox")).unwrap();

    let capture = run(&bin, &vault, &config, &["capture", "Must stay inside"]);
    assert!(!capture.status.success());
    assert!(std::fs::read_dir(&outside_inbox).unwrap().next().is_none());

    std::fs::remove_file(vault.join("inbox")).unwrap();
    std::fs::create_dir(vault.join("inbox")).unwrap();

    let outside_projects = temp.path().join("outside-projects");
    std::fs::create_dir(&outside_projects).unwrap();
    std::fs::remove_dir_all(vault.join("projects")).unwrap();
    symlink(&outside_projects, vault.join("projects")).unwrap();

    let project = run(&bin, &vault, &config, &["project", "new", "orbit-ledger"]);
    assert!(!project.status.success());
    assert!(!outside_projects.join("orbit-ledger").exists());

    std::fs::remove_file(vault.join("projects")).unwrap();
    std::fs::create_dir(vault.join("projects")).unwrap();

    let project = run(&bin, &vault, &config, &["project", "new", "orbit-ledger"]);
    assert!(
        project.status.success(),
        "{}",
        String::from_utf8_lossy(&project.stderr)
    );

    let project_dir = vault.join("projects/orbit-ledger");
    let project_backup = vault.join("projects/orbit-ledger-backup");
    let outside_project = temp.path().join("outside-project");
    std::fs::rename(&project_dir, &project_backup).unwrap();
    std::fs::create_dir(&outside_project).unwrap();
    symlink(&outside_project, &project_dir).unwrap();

    let decision = run(
        &bin,
        &vault,
        &config,
        &["decision", "new", "orbit-ledger", "symlinked-project"],
    );
    assert!(!decision.status.success());
    let note = run_with_stdin(
        &bin,
        &vault,
        &config,
        &["note", "new", "orbit-ledger", "symlinked-project"],
        "Must not escape through the project symlink.\n",
    );
    assert!(!note.status.success());
    assert!(std::fs::read_dir(&outside_project)
        .unwrap()
        .next()
        .is_none());

    std::fs::remove_file(&project_dir).unwrap();
    std::fs::rename(&project_backup, &project_dir).unwrap();

    let outside_decisions = temp.path().join("outside-decisions");
    std::fs::create_dir(&outside_decisions).unwrap();
    std::fs::remove_dir_all(project_dir.join("decisions")).unwrap();
    symlink(&outside_decisions, project_dir.join("decisions")).unwrap();

    let decision = run(
        &bin,
        &vault,
        &config,
        &["decision", "new", "orbit-ledger", "external-decision"],
    );
    assert!(!decision.status.success());
    assert!(!outside_decisions.join("external-decision.md").exists());

    std::fs::remove_dir_all(project_dir.join("decisions")).unwrap();
    std::fs::create_dir(project_dir.join("decisions")).unwrap();

    let outside_notes = temp.path().join("outside-notes");
    std::fs::create_dir(&outside_notes).unwrap();
    std::fs::remove_dir_all(project_dir.join("notes")).unwrap();
    symlink(&outside_notes, project_dir.join("notes")).unwrap();

    let note = run_with_stdin(
        &bin,
        &vault,
        &config,
        &["note", "new", "orbit-ledger", "external-note"],
        "This note must remain inside the instance.\n",
    );
    assert!(!note.status.success());
    assert!(!outside_notes.join("external-note.md").exists());
}
