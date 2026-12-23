use std::process::Command;
use tempfile::tempdir;

fn run(
    bin: &std::path::Path,
    cwd: &std::path::Path,
    config: &std::path::Path,
    args: &[&str],
) -> std::process::Output {
    let mut command = Command::new(bin);
    command
        .current_dir(cwd)
        .env("XDG_CONFIG_HOME", config)
        .env("HOME", config)
        .env("APPDATA", config)
        .env_remove("ENGCRATE_INSTANCE");
    command
        .args(args)
        .output()
        .expect("engcrate process should start")
}

#[test]
fn new_user_can_init_capture_project_decision_and_validate() {
    let started = std::time::Instant::now();
    let temp = tempdir().unwrap();
    let vault = temp.path().join("knowledge");
    let config = temp.path().join("config");
    let bin = std::env::var_os("ENGCRATE_TEST_INSTALLED_BIN")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(env!("CARGO_BIN_EXE_engcrate")));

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
    assert!(vault.join("AGENTS.md").is_file());
    assert!(vault.join("README.md").is_file());
    assert!(vault.join(".engcrate/instance.json").is_file());
    assert!(vault.join("inbox/.gitkeep").is_file());
    assert!(vault.join("projects/.gitkeep").is_file());
    assert!(vault.join("reference/maps/.gitkeep").is_file());
    assert!(vault.join("archive/.gitkeep").is_file());
    assert!(vault.join("attachments/.gitkeep").is_file());
    let initial_registry = run(&bin, temp.path(), &config, &["instance", "list", "--json"]);
    assert!(initial_registry.status.success());
    assert!(!String::from_utf8_lossy(&initial_registry.stdout).contains("active_instance_id"));
    assert!(std::fs::read_to_string(vault.join(".gitignore"))
        .unwrap()
        .contains(".obsidian/"));
    for name in [
        "capture",
        "project-state",
        "decision",
        "project-note",
        "reference",
        "map",
        "runbook",
        "postmortem",
    ] {
        assert!(
            vault.join(format!("templates/{name}.md")).is_file(),
            "missing template {name}"
        );
    }

    let capture = run(
        &bin,
        &vault,
        &config,
        &["capture", "First note from a new user"],
    );
    assert!(
        capture.status.success(),
        "{}",
        String::from_utf8_lossy(&capture.stderr)
    );
    let capture_path = vault
        .join("inbox")
        .read_dir()
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| path.extension().and_then(|ext| ext.to_str()) == Some("md"))
        .unwrap();
    let capture_text = std::fs::read_to_string(&capture_path).unwrap();
    let parsed = engcrate::parse_frontmatter(&capture_text, &capture_path).unwrap();
    assert_eq!(parsed.metadata["type"], "capture");
    assert_eq!(parsed.metadata["title"], "First note from a new user");
    assert!(parsed.metadata.get("project").is_none());
    assert!(parsed.metadata.get("tags").is_none());
    assert_eq!(parsed.body, "First note from a new user");
    assert!(engcrate::validate_document(&parsed, &capture_path).is_empty());
    let second_capture = run(
        &bin,
        &vault,
        &config,
        &["capture", "First note from a new user"],
    );
    assert!(
        second_capture.status.success(),
        "{}",
        String::from_utf8_lossy(&second_capture.stderr)
    );
    let markdown_capture_count = vault
        .join("inbox")
        .read_dir()
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().extension().and_then(|ext| ext.to_str()) == Some("md"))
        .count();
    assert_eq!(markdown_capture_count, 2);

    let project = run(&bin, &vault, &config, &["project", "new", "orbit-ledger"]);
    assert!(
        project.status.success(),
        "{}",
        String::from_utf8_lossy(&project.stderr)
    );
    assert!(vault.join("projects/orbit-ledger/state.md").is_file());
    assert!(vault
        .join("projects/orbit-ledger/decisions/.gitkeep")
        .is_file());
    assert!(vault.join("projects/orbit-ledger/notes/.gitkeep").is_file());

    let decision = run(
        &bin,
        &vault,
        &config,
        &["decision", "new", "orbit-ledger", "use-postgresql"],
    );
    assert!(
        decision.status.success(),
        "{}",
        String::from_utf8_lossy(&decision.stderr)
    );

    let validate = run(&bin, &vault, &config, &["validate"]);
    assert!(
        validate.status.success(),
        "{}",
        String::from_utf8_lossy(&validate.stdout)
    );
    assert!(String::from_utf8_lossy(&validate.stdout).contains("Validation passed"));

    let doctor = run(&bin, &vault, &config, &["doctor", "--json"]);
    assert!(doctor.status.success());
    assert!(String::from_utf8_lossy(&doctor.stdout).contains("nearest ancestor marker"));
    assert!(
        started.elapsed() < std::time::Duration::from_secs(60),
        "new-user CLI flow exceeded one minute"
    );
}

#[test]
fn init_refuses_non_empty_destination() {
    let temp = tempdir().unwrap();
    let vault = temp.path().join("not-empty");
    std::fs::create_dir_all(&vault).unwrap();
    std::fs::write(vault.join("keep.txt"), "user data").unwrap();
    let bin = std::path::PathBuf::from(env!("CARGO_BIN_EXE_engcrate"));
    let output = run(
        &bin,
        temp.path(),
        &temp.path().join("config"),
        &["init", vault.to_str().unwrap()],
    );
    assert!(!output.status.success());
    assert_eq!(
        std::fs::read_to_string(vault.join("keep.txt")).unwrap(),
        "user data"
    );
}

#[test]
fn instance_commands_register_list_use_and_show_current() {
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
    let marker: serde_json::Value =
        serde_json::from_slice(&std::fs::read(vault.join(".engcrate/instance.json")).unwrap())
            .unwrap();
    let id = marker["instance_id"].as_str().unwrap();

    let register = run(
        &bin,
        temp.path(),
        &config,
        &[
            "instance",
            "register",
            vault.to_str().unwrap(),
            "--label",
            "Test vault",
        ],
    );
    assert!(
        register.status.success(),
        "{}",
        String::from_utf8_lossy(&register.stderr)
    );
    let list = run(&bin, temp.path(), &config, &["instance", "list", "--json"]);
    assert!(list.status.success());
    assert!(String::from_utf8_lossy(&list.stdout).contains(id));
    let use_default = run(&bin, temp.path(), &config, &["instance", "use", id]);
    assert!(
        use_default.status.success(),
        "{}",
        String::from_utf8_lossy(&use_default.stderr)
    );
    let current = run(
        &bin,
        temp.path(),
        &config,
        &["instance", "current", "--json"],
    );
    assert!(
        current.status.success(),
        "{}",
        String::from_utf8_lossy(&current.stderr)
    );
    assert!(String::from_utf8_lossy(&current.stdout).contains(id));
    assert!(String::from_utf8_lossy(&current.stdout).contains("registry active_instance_id"));
}
