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

fn run_with_stdin(
    bin: &std::path::Path,
    cwd: &std::path::Path,
    config: &std::path::Path,
    args: &[&str],
    input: &str,
) -> std::process::Output {
    use std::io::Write;
    use std::process::Stdio;

    let mut command = Command::new(bin);
    command
        .current_dir(cwd)
        .env("XDG_CONFIG_HOME", config)
        .env("HOME", config)
        .env("APPDATA", config)
        .env_remove("ENGCRATE_INSTANCE")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn().expect("engcrate process should start");
    child
        .stdin
        .take()
        .expect("stdin is piped")
        .write_all(input.as_bytes())
        .expect("write test note body");
    child.wait_with_output().expect("wait for engcrate process")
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
fn init_publishes_into_an_existing_empty_directory() {
    let temp = tempdir().unwrap();
    let vault = temp.path().join("knowledge");
    let config = temp.path().join("config");
    std::fs::create_dir(&vault).unwrap();
    let bin = std::path::PathBuf::from(env!("CARGO_BIN_EXE_engcrate"));

    let output = run(
        &bin,
        temp.path(),
        &config,
        &["init", vault.to_str().unwrap()],
    );

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(vault.join(".engcrate/instance.json").is_file());
    assert!(vault.join("README.md").is_file());
    assert!(vault.join("templates/postmortem.md").is_file());
}

#[test]
fn init_leaves_a_complete_instance_when_registry_registration_fails() {
    let temp = tempdir().unwrap();
    let vault = temp.path().join("knowledge");
    let config = temp.path().join("config");
    std::fs::create_dir_all(config.join("engcrate/instances.json")).unwrap();
    let bin = std::path::PathBuf::from(env!("CARGO_BIN_EXE_engcrate"));

    let output = run(
        &bin,
        temp.path(),
        &config,
        &["init", vault.to_str().unwrap()],
    );

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("instance was fully created but could not be registered"));
    assert!(stderr.contains("engcrate instance register <PATH>"));
    assert!(vault.join(".engcrate/instance.json").is_file());
    assert!(vault.join("README.md").is_file());
    assert!(vault.join("AGENTS.md").is_file());
    assert!(vault.join("templates/capture.md").is_file());
    assert!(vault.join("templates/postmortem.md").is_file());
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

#[test]
fn instance_register_rejects_blank_labels_and_extra_arguments() {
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

    let registry_path = config.join("engcrate").join("instances.json");
    let original_registry = std::fs::read(&registry_path).unwrap();

    for label in ["", "   "] {
        let rejected = run(
            &bin,
            temp.path(),
            &config,
            &[
                "instance",
                "register",
                vault.to_str().unwrap(),
                "--label",
                label,
            ],
        );
        assert!(!rejected.status.success());
        assert!(String::from_utf8_lossy(&rejected.stderr)
            .contains("--label requires a non-empty label value"));
        assert_eq!(std::fs::read(&registry_path).unwrap(), original_registry);
    }

    let extra_argument = run(
        &bin,
        temp.path(),
        &config,
        &[
            "instance",
            "register",
            vault.to_str().unwrap(),
            "--label",
            "Must not be stored",
            "unexpected",
        ],
    );
    assert!(!extra_argument.status.success());
    assert!(String::from_utf8_lossy(&extra_argument.stderr)
        .contains("usage: engcrate instance register <PATH> [--label LABEL]"));
    assert_eq!(std::fs::read(&registry_path).unwrap(), original_registry);
}

#[cfg(unix)]
#[test]
fn concurrent_instance_registrations_preserve_every_entry() {
    use std::sync::{Arc, Barrier};
    use std::thread;

    let temp = tempdir().unwrap();
    let bin = std::path::PathBuf::from(env!("CARGO_BIN_EXE_engcrate"));
    let shared_config = temp.path().join("shared-config");
    let mut vaults = Vec::new();

    for index in 0..8 {
        let vault = temp.path().join(format!("vault-{index}"));
        let isolated_config = temp.path().join(format!("isolated-config-{index}"));
        let init = run(
            &bin,
            temp.path(),
            &isolated_config,
            &["init", vault.to_str().unwrap()],
        );
        assert!(
            init.status.success(),
            "{}",
            String::from_utf8_lossy(&init.stderr)
        );
        vaults.push(vault);
    }

    let barrier = Arc::new(Barrier::new(vaults.len()));
    thread::scope(|scope| {
        let mut handles = Vec::new();
        for vault in &vaults {
            let barrier = Arc::clone(&barrier);
            let bin = bin.clone();
            let config = shared_config.clone();
            let path = vault.clone();
            handles.push(scope.spawn(move || {
                barrier.wait();
                run(
                    &bin,
                    path.parent().unwrap(),
                    &config,
                    &["instance", "register", path.to_str().unwrap()],
                )
            }));
        }
        for handle in handles {
            let output = handle.join().expect("registration thread should not panic");
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
    });

    let listed = run(
        &bin,
        temp.path(),
        &shared_config,
        &["instance", "list", "--json"],
    );
    assert!(
        listed.status.success(),
        "{}",
        String::from_utf8_lossy(&listed.stderr)
    );
    let registry: serde_json::Value = serde_json::from_slice(&listed.stdout).unwrap();
    assert_eq!(
        registry["instances"].as_array().unwrap().len(),
        vaults.len()
    );
}

#[test]
fn cli_rejects_ignored_extra_arguments_before_side_effects() {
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

    let project = run(&bin, &vault, &config, &["project", "new", "orbit-ledger"]);
    assert!(
        project.status.success(),
        "{}",
        String::from_utf8_lossy(&project.stderr)
    );
    let marker: serde_json::Value =
        serde_json::from_slice(&std::fs::read(vault.join(".engcrate/instance.json")).unwrap())
            .unwrap();
    let instance_id = marker["instance_id"].as_str().unwrap();

    let cases: Vec<Vec<&str>> = vec![
        vec!["today", "unexpected"],
        vec!["doctor", "unexpected"],
        vec!["version", "unexpected"],
        vec!["instance", "list", "unexpected"],
        vec!["instance", "current", "unexpected"],
        vec!["project", "new", "must-not-exist", "unexpected"],
        vec!["project", "status", "orbit-ledger", "unexpected"],
        vec![
            "decision",
            "new",
            "orbit-ledger",
            "must-not-exist",
            "unexpected",
        ],
        vec!["validate", "unexpected"],
    ];
    for args in cases {
        let output = run(&bin, &vault, &config, &args);
        assert!(
            !output.status.success(),
            "command unexpectedly accepted extra arguments: {args:?}"
        );
    }

    let use_with_extra = run(
        &bin,
        &vault,
        &config,
        &["instance", "use", instance_id, "unexpected"],
    );
    assert!(!use_with_extra.status.success());

    let extra_init_path = temp.path().join("must-not-be-created");
    let init_with_extra = run(
        &bin,
        temp.path(),
        &config,
        &["init", extra_init_path.to_str().unwrap(), "unexpected"],
    );
    assert!(!init_with_extra.status.success());
    assert!(!extra_init_path.exists());

    assert!(!vault.join("projects/must-not-exist").exists());
    assert!(!vault
        .join("projects/orbit-ledger/decisions/must-not-exist.md")
        .exists());
}

#[test]
fn today_project_status_note_new_doctor_and_version_work_end_to_end() {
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

    let capture = run(
        &bin,
        &vault,
        &config,
        &["capture", "A fictitious daily capture"],
    );
    assert!(
        capture.status.success(),
        "{}",
        String::from_utf8_lossy(&capture.stderr)
    );
    for index in 0..11 {
        let title = format!("Additional fictitious capture {index}");
        let additional = run(&bin, &vault, &config, &["capture", title.as_str()]);
        assert!(
            additional.status.success(),
            "{}",
            String::from_utf8_lossy(&additional.stderr)
        );
    }

    let project = run(&bin, &vault, &config, &["project", "new", "orbit-ledger"]);
    assert!(
        project.status.success(),
        "{}",
        String::from_utf8_lossy(&project.stderr)
    );
    let state_path = vault.join("projects").join("orbit-ledger").join("state.md");
    let original_state = std::fs::read(&state_path).unwrap();

    let status = run(
        &bin,
        &vault,
        &config,
        &["project", "status", "orbit-ledger", "--json"],
    );
    assert!(
        status.status.success(),
        "{}",
        String::from_utf8_lossy(&status.stderr)
    );
    let status_json: serde_json::Value = serde_json::from_slice(&status.stdout).unwrap();
    assert_eq!(status_json["project"], "orbit-ledger");
    assert_eq!(status_json["title"], "Orbit Ledger");
    assert!(status_json["body"]
        .as_str()
        .unwrap()
        .contains("Current status"));
    assert_eq!(std::fs::read(&state_path).unwrap(), original_state);

    let note = run_with_stdin(
        &bin,
        &vault,
        &config,
        &["note", "new", "orbit-ledger", "fictitious-meeting"],
        "Context recorded for a fictional project.\nA second line.\n",
    );
    assert!(
        note.status.success(),
        "{}",
        String::from_utf8_lossy(&note.stderr)
    );
    let note_path = vault
        .join("projects")
        .join("orbit-ledger")
        .join("notes")
        .join("fictitious-meeting.md");
    let note_text = std::fs::read_to_string(&note_path).unwrap();
    let parsed_note = engcrate::parse_frontmatter(&note_text, &note_path).unwrap();
    assert_eq!(parsed_note.metadata["type"], "project-note");
    assert_eq!(parsed_note.metadata["project"], "orbit-ledger");
    assert_eq!(
        parsed_note.metadata["title"],
        "Context recorded for a fictional project."
    );
    assert_eq!(
        parsed_note.body,
        "Context recorded for a fictional project.\nA second line.\n"
    );

    let duplicate = run_with_stdin(
        &bin,
        &vault,
        &config,
        &["note", "new", "orbit-ledger", "fictitious-meeting"],
        "This must not overwrite the original note.",
    );
    assert!(!duplicate.status.success());
    assert_eq!(std::fs::read(&note_path).unwrap(), note_text.as_bytes());

    let today = run(&bin, &vault, &config, &["today", "--json"]);
    assert!(
        today.status.success(),
        "{}",
        String::from_utf8_lossy(&today.stderr)
    );
    let today_json: serde_json::Value = serde_json::from_slice(&today.stdout).unwrap();
    assert_eq!(today_json["captures"].as_array().unwrap().len(), 12);
    assert!(today_json["captures"]
        .as_array()
        .unwrap()
        .iter()
        .any(|capture| capture["title"] == "A fictitious daily capture"));
    assert_eq!(today_json["active_projects"].as_array().unwrap().len(), 1);
    assert_eq!(today_json["active_projects"][0]["slug"], "orbit-ledger");

    let doctor = run(&bin, &vault, &config, &["doctor", "--json"]);
    assert!(doctor.status.success());
    let doctor_json: serde_json::Value = serde_json::from_slice(&doctor.stdout).unwrap();
    assert_eq!(doctor_json["healthy"], true);
    assert_eq!(doctor_json["registry"]["valid"], true);
    assert_eq!(doctor_json["resolution"]["resolved"], true);
    assert_eq!(
        doctor_json["resolution"]["source"],
        "nearest ancestor marker"
    );

    let today_human = run(&bin, &vault, &config, &["today"]);
    assert!(today_human.status.success());
    assert!(String::from_utf8_lossy(&today_human.stdout).contains("Recent captures"));
    assert!(String::from_utf8_lossy(&today_human.stdout).contains("Active projects"));

    let status_human = run(
        &bin,
        &vault,
        &config,
        &["project", "status", "orbit-ledger"],
    );
    assert!(status_human.status.success());
    assert!(String::from_utf8_lossy(&status_human.stdout).contains("Orbit Ledger"));

    let doctor_human = run(&bin, &vault, &config, &["doctor"]);
    assert!(doctor_human.status.success());
    assert!(String::from_utf8_lossy(&doctor_human.stdout)
        .contains("Selected by: nearest ancestor marker"));

    let version_human = run(&bin, &vault, &config, &["version"]);
    assert!(version_human.status.success());
    assert!(String::from_utf8_lossy(&version_human.stdout).contains("Content format: 1"));

    let version = run(&bin, &vault, &config, &["version", "--json"]);
    assert!(version.status.success());
    let version_json: serde_json::Value = serde_json::from_slice(&version.stdout).unwrap();
    assert_eq!(version_json["product_version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(version_json["content_format_version"], 1);
    assert_eq!(version_json["index_schema_version"], 2);
}

#[test]
fn doctor_reports_corrupt_registry_without_hiding_resolution_source() {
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
    let registry_path = config.join("engcrate").join("instances.json");
    std::fs::write(&registry_path, "{ invalid JSON").unwrap();

    let doctor = run(&bin, &vault, &config, &["doctor", "--json"]);
    assert!(doctor.status.success());
    let report: serde_json::Value = serde_json::from_slice(&doctor.stdout).unwrap();
    assert_eq!(report["healthy"], false);
    assert_eq!(report["registry"]["state"], "invalid");
    assert!(report["registry"]["error"]
        .as_str()
        .unwrap()
        .contains("invalid registry JSON"));
    assert_eq!(report["resolution"]["resolved"], true);
    assert_eq!(report["resolution"]["source"], "nearest ancestor marker");
    assert!(report["registry"]["suggested_action"]
        .as_str()
        .unwrap()
        .contains("instance recover"));
}

#[cfg(unix)]
#[test]
fn doctor_rejects_registry_symlink_even_when_target_is_valid() {
    use std::os::unix::fs::symlink;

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

    let registry_path = config.join("engcrate").join("instances.json");
    let target_path = config.join("engcrate").join("registry-target.json");
    let valid_registry = std::fs::read(&registry_path).unwrap();
    std::fs::write(&target_path, valid_registry).unwrap();
    std::fs::remove_file(&registry_path).unwrap();
    symlink(&target_path, &registry_path).unwrap();

    let doctor = run(&bin, &vault, &config, &["doctor", "--json"]);
    assert!(doctor.status.success());
    let report: serde_json::Value = serde_json::from_slice(&doctor.stdout).unwrap();

    assert_eq!(report["healthy"], false);
    assert_eq!(report["registry"]["exists"], true);
    assert_eq!(report["registry"]["state"], "invalid");
    assert!(report["registry"]["error"]
        .as_str()
        .unwrap()
        .contains("registry must be a regular file"));
    let action = report["registry"]["suggested_action"].as_str().unwrap();
    assert!(action.contains("regular non-symlink file"));
    assert!(action.contains("bytes are readable"));
    assert!(action.contains("Do not run engcrate instance recover"));
    assert!(action.contains("symlink or directory"));
}

#[test]
fn validate_rejects_bad_names_attachments_and_reserved_paths_and_hides_secret_values() {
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
    let project = run(&bin, &vault, &config, &["project", "new", "orbit-ledger"]);
    assert!(
        project.status.success(),
        "{}",
        String::from_utf8_lossy(&project.stderr)
    );

    let attachments = vault.join("attachments");
    std::fs::write(attachments.join("demo-image.png"), b"fictional image bytes").unwrap();
    let notes = vault.join("projects").join("orbit-ledger").join("notes");
    let invalid_note = notes.join("Bad Name.md");
    std::fs::write(notes.join("raw-file.txt"), "not a managed Markdown note").unwrap();
    std::fs::write(
        &invalid_note,
        "---\nschema_version: 1\ntype: project-note\ntitle: Invalid Name\nproject: orbit-ledger\ncreated_at: 2026-01-01T00:00:00Z\nupdated_at: 2026-01-01T00:00:00Z\n---\n\napi_key = fake-value-DO-NOT-PRINT-123\n![outside](../../outside.pdf)\n[reserved](../../../.engcrate/instance.json)\n![good](../../../attachments/demo-image.png)\n"
    )
    .unwrap();

    let output = run(&bin, &vault, &config, &["validate", "--json"]);
    assert!(!output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let report: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(report["valid"], false);
    assert!(stdout.contains("kebab-case"));
    assert!(stdout.contains("managed content must be a Markdown .md file"));
    assert!(stdout.contains("must be stored under attachments"));
    assert!(stdout.contains("reserved internal path"));
    assert!(stdout.contains("credential assignment"));
    assert!(!stdout.contains("fake-value-DO-NOT-PRINT-123"));
    assert!(!String::from_utf8_lossy(&output.stderr).contains("fake-value-DO-NOT-PRINT-123"));
}

#[test]
fn secret_scan_warns_without_disclosing_value_and_strict_promotes_warning() {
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

    let capture = run(
        &bin,
        &vault,
        &config,
        &[
            "capture",
            "Fictitious secret scan note\napi_key = FAKE-SECRET-NEVER-PRINT-987654",
        ],
    );
    assert!(
        capture.status.success(),
        "{}",
        String::from_utf8_lossy(&capture.stderr)
    );

    let warning = run(&bin, &vault, &config, &["validate", "--json"]);
    assert!(
        warning.status.success(),
        "{}",
        String::from_utf8_lossy(&warning.stderr)
    );
    let warning_text = String::from_utf8_lossy(&warning.stdout);
    let warning_report: serde_json::Value = serde_json::from_str(&warning_text).unwrap();
    assert_eq!(warning_report["valid"], true);
    assert!(warning_text.contains("credential assignment"));
    assert!(warning_text.contains("matched value suppressed"));
    assert!(!warning_text.contains("FAKE-SECRET-NEVER-PRINT-987654"));

    let strict = run(&bin, &vault, &config, &["validate", "--strict", "--json"]);
    assert!(!strict.status.success());
    let strict_text = String::from_utf8_lossy(&strict.stdout);
    let strict_report: serde_json::Value = serde_json::from_str(&strict_text).unwrap();
    assert_eq!(strict_report["valid"], false);
    assert!(strict_text.contains("strict:"));
    assert!(!strict_text.contains("FAKE-SECRET-NEVER-PRINT-987654"));
    assert!(!String::from_utf8_lossy(&strict.stderr).contains("FAKE-SECRET-NEVER-PRINT-987654"));
}

#[cfg(unix)]
#[test]
fn validate_detects_symlink_that_escapes_instance() {
    use std::os::unix::fs::symlink;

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
    let project = run(&bin, &vault, &config, &["project", "new", "orbit-ledger"]);
    assert!(
        project.status.success(),
        "{}",
        String::from_utf8_lossy(&project.stderr)
    );

    let outside = temp.path().join("outside.md");
    std::fs::write(&outside, "outside the instance").unwrap();
    let link = vault
        .join("projects")
        .join("orbit-ledger")
        .join("notes")
        .join("escape.md");
    symlink(&outside, &link).unwrap();

    let output = run(&bin, &vault, &config, &["validate", "--json"]);
    assert!(!output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("symlink escapes the instance root"));
}

#[cfg(unix)]
#[test]
fn marker_loader_rejects_internal_and_external_metadata_directory_symlinks() {
    use std::os::unix::fs::symlink;

    let temporary = tempdir().unwrap();
    let config = temporary.path().join("config");
    let bin = std::env::var_os("ENGCRATE_TEST_INSTALLED_BIN")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(env!("CARGO_BIN_EXE_engcrate")));

    for name in ["internal", "external"] {
        let vault = temporary.path().join(format!("{name}-instance"));
        let target = if name == "internal" {
            vault.join(".engcrate-real")
        } else {
            temporary.path().join("external-metadata")
        };
        let init = run(
            &bin,
            temporary.path(),
            &config,
            &["init", vault.to_str().unwrap()],
        );
        assert!(
            init.status.success(),
            "{}",
            String::from_utf8_lossy(&init.stderr)
        );

        std::fs::rename(vault.join(".engcrate"), &target).unwrap();
        symlink(&target, vault.join(".engcrate")).unwrap();

        for args in [vec!["validate", "--json"], vec!["doctor", "--json"]] {
            let output = run(&bin, &vault, &config, &args);
            let combined = format!(
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            assert!(
                combined.contains("generated metadata directory must not be a symlink"),
                "{name} metadata symlink was not rejected by {:?}: {combined}",
                args
            );
        }
    }
}

#[test]
fn doctor_detects_stale_registered_instance_entry() {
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

    let registry_path = config.join("engcrate").join("instances.json");
    let mut registry: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&registry_path).unwrap()).unwrap();
    let missing_path = temp.path().join("moved-instance-does-not-exist");
    registry["instances"][0]["path"] =
        serde_json::Value::String(missing_path.to_string_lossy().to_string());
    std::fs::write(
        &registry_path,
        serde_json::to_vec_pretty(&registry).unwrap(),
    )
    .unwrap();

    let doctor = run(&bin, &vault, &config, &["doctor", "--json"]);
    assert!(doctor.status.success());
    let report: serde_json::Value = serde_json::from_slice(&doctor.stdout).unwrap();
    assert_eq!(report["healthy"], false);
    assert_eq!(report["registry"]["valid"], true);
    assert_eq!(report["registry"]["entries"][0]["state"], "problem");
    assert_eq!(report["registry"]["problems"].as_array().unwrap().len(), 1);
    assert_eq!(report["resolution"]["resolved"], true);
    assert_eq!(report["resolution"]["source"], "nearest ancestor marker");
}

#[test]
fn read_commands_keep_json_parseable_when_instance_or_project_resolution_fails() {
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

    let missing_today = run(&bin, temp.path(), &config, &["today", "--json"]);
    assert!(!missing_today.status.success());
    let today_json: serde_json::Value = serde_json::from_slice(&missing_today.stdout).unwrap();
    assert!(today_json["error"]
        .as_str()
        .unwrap()
        .contains("no active Engcrate instance"));

    let missing_project = run(
        &bin,
        &vault,
        &config,
        &["project", "status", "does-not-exist", "--json"],
    );
    assert!(!missing_project.status.success());
    let project_json: serde_json::Value = serde_json::from_slice(&missing_project.stdout).unwrap();
    assert_eq!(project_json["project"], "does-not-exist");
    assert!(project_json["error"]
        .as_str()
        .unwrap()
        .contains("does not exist"));
    assert!(project_json["suggested_action"].as_str().is_some());

    let missing_instance = run(
        &bin,
        temp.path(),
        &config,
        &[
            "--instance",
            temp.path().join("missing-root").to_str().unwrap(),
            "instance",
            "current",
            "--json",
        ],
    );
    assert!(!missing_instance.status.success());
    let instance_json: serde_json::Value =
        serde_json::from_slice(&missing_instance.stdout).unwrap();
    assert!(instance_json["error"].as_str().is_some());
    assert!(instance_json["suggested_action"].as_str().is_some());
}

#[test]
fn validate_rejects_project_directory_without_state_file() {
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
    std::fs::create_dir_all(vault.join("projects").join("orphan-project")).unwrap();

    let output = run(&bin, &vault, &config, &["validate", "--json"]);
    assert!(!output.status.success());
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["valid"], false);
    assert!(String::from_utf8_lossy(&output.stdout).contains("missing state.md"));
}

#[test]
fn today_sorts_captures_by_absolute_rfc3339_time() {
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

    for (name, title, timestamp) in [
        ("offset-later", "Offset later", "2026-12-25T09:00:00-02:00"),
        ("utc-middle", "UTC middle", "2026-12-25T10:00:00Z"),
        (
            "offset-earlier",
            "Offset earlier",
            "2026-12-25T12:00:00+03:00",
        ),
    ] {
        let note = format!(
            "---\nschema_version: 1\ntype: capture\ntitle: \"{title}\"\ncreated_at: \"{timestamp}\"\nupdated_at: \"{timestamp}\"\n---\n\n{title}\n"
        );
        std::fs::write(vault.join("inbox").join(format!("{name}.md")), note).unwrap();
    }

    let output = run(&bin, &vault, &config, &["today", "--json"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let paths: Vec<&str> = report["captures"]
        .as_array()
        .unwrap()
        .iter()
        .map(|capture| capture["path"].as_str().unwrap())
        .collect();
    assert_eq!(
        paths,
        [
            "inbox/offset-later.md",
            "inbox/utc-middle.md",
            "inbox/offset-earlier.md"
        ]
    );
}

#[cfg(unix)]
#[test]
fn today_does_not_follow_a_symlinked_inbox_outside_the_instance() {
    use std::os::unix::fs::symlink;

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

    std::fs::remove_file(vault.join("inbox").join(".gitkeep")).unwrap();
    std::fs::remove_dir(vault.join("inbox")).unwrap();
    let outside_inbox = temp.path().join("outside-inbox");
    std::fs::create_dir_all(&outside_inbox).unwrap();
    std::fs::write(
        outside_inbox.join("outside-note.md"),
        "---\nschema_version: 1\ntype: capture\ntitle: Outside Secret Note\ncreated_at: 2026-01-01T00:00:00Z\nupdated_at: 2026-01-01T00:00:00Z\n---\n\nThis file is outside the instance.\n",
    )
    .unwrap();
    symlink(&outside_inbox, vault.join("inbox")).unwrap();

    let output = run(&bin, &vault, &config, &["today", "--json"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let report: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert!(report["captures"].as_array().unwrap().is_empty());
    assert!(stdout.contains("managed directory is a symlink"));
    assert!(!stdout.contains("Outside Secret Note"));
}

#[cfg(unix)]
#[test]
fn project_status_and_note_new_reject_project_symlink_outside_instance() {
    use std::os::unix::fs::symlink;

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

    std::fs::remove_file(vault.join("projects").join(".gitkeep")).unwrap();
    std::fs::remove_dir(vault.join("projects")).unwrap();
    let outside_projects = temp.path().join("outside-projects");
    let outside_project = outside_projects.join("orbit-ledger");
    std::fs::create_dir_all(outside_project.join("notes")).unwrap();
    std::fs::write(
        outside_project.join("state.md"),
        "---\nschema_version: 1\ntype: project-state\ntitle: Orbit Ledger\nproject: orbit-ledger\ncreated_at: 2026-01-01T00:00:00Z\nupdated_at: 2026-01-01T00:00:00Z\n---\n\nOutside state.\n",
    )
    .unwrap();
    symlink(&outside_projects, vault.join("projects")).unwrap();

    let status = run(
        &bin,
        &vault,
        &config,
        &["project", "status", "orbit-ledger", "--json"],
    );
    assert!(!status.status.success());
    let status_json: serde_json::Value = serde_json::from_slice(&status.stdout).unwrap();
    assert!(status_json["error"]
        .as_str()
        .unwrap()
        .contains("resolves outside the active instance"));

    let note = run(
        &bin,
        &vault,
        &config,
        &["note", "new", "orbit-ledger", "outside-write"],
    );
    assert!(!note.status.success());
    assert!(!outside_project
        .join("notes")
        .join("outside-write.md")
        .exists());
}

#[cfg(unix)]
#[test]
fn validate_rejects_attachment_symlink_that_escapes_instance() {
    use std::os::unix::fs::symlink;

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

    let attachment_placeholder = vault.join("attachments").join(".gitkeep");
    std::fs::remove_file(attachment_placeholder).unwrap();
    let outside = temp.path().join("outside-attachment.bin");
    std::fs::write(&outside, b"fictional bytes outside the instance").unwrap();
    symlink(&outside, vault.join("attachments").join("outside-file.bin")).unwrap();

    let output = run(&bin, &vault, &config, &["validate", "--json"]);
    assert!(!output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("attachment symlink escapes the instance root"));
}

#[test]
fn instance_recover_preserves_corrupt_registry_and_allows_reregistering_other_instances() {
    let temporary = tempdir().unwrap();
    let first = temporary.path().join("first-instance");
    let second = temporary.path().join("second-instance");
    let config = temporary.path().join("config");
    let bin = std::env::var_os("ENGCRATE_TEST_INSTALLED_BIN")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(env!("CARGO_BIN_EXE_engcrate")));

    for instance in [&first, &second] {
        let initialized = run(
            &bin,
            temporary.path(),
            &config,
            &["init", instance.to_str().unwrap()],
        );
        assert!(
            initialized.status.success(),
            "{}",
            String::from_utf8_lossy(&initialized.stderr)
        );
    }

    let capture = run(
        &bin,
        &first,
        &config,
        &["capture", "Preserved user content"],
    );
    assert!(capture.status.success());
    let marker_before = std::fs::read(first.join(".engcrate/instance.json")).unwrap();
    let readme_before = std::fs::read(first.join("README.md")).unwrap();
    let first_marker: serde_json::Value = serde_json::from_slice(&marker_before).unwrap();
    let second_marker: serde_json::Value =
        serde_json::from_slice(&std::fs::read(second.join(".engcrate/instance.json")).unwrap())
            .unwrap();

    let registry_path = config.join("engcrate").join("instances.json");
    let valid_registry_before_recovery = std::fs::read(&registry_path).unwrap();
    for empty_label in ["", "   "] {
        let rejected = run(
            &bin,
            &first,
            &config,
            &[
                "instance",
                "recover",
                first.to_str().unwrap(),
                "--label",
                empty_label,
            ],
        );
        assert!(!rejected.status.success());
        assert!(String::from_utf8_lossy(&rejected.stderr)
            .contains("--label requires a non-empty label value"));
        assert_eq!(
            std::fs::read(&registry_path).unwrap(),
            valid_registry_before_recovery
        );
    }

    let corrupt_bytes = b"\xff{ malformed registry bytes \x00".to_vec();
    std::fs::write(&registry_path, &corrupt_bytes).unwrap();

    let recovered = run(
        &bin,
        temporary.path(),
        &config,
        &[
            "instance",
            "recover",
            first.to_str().unwrap(),
            "--label",
            "Recovered primary",
        ],
    );
    assert!(
        recovered.status.success(),
        "{}",
        String::from_utf8_lossy(&recovered.stderr)
    );
    let output = String::from_utf8_lossy(&recovered.stdout);
    let backup_line = output
        .lines()
        .find_map(|line| line.strip_prefix("Preserved corrupt registry: "))
        .expect("recovery reports the backup path");
    let backup_path = std::path::PathBuf::from(backup_line);
    assert_eq!(std::fs::read(&backup_path).unwrap(), corrupt_bytes);
    assert_eq!(
        std::fs::read(first.join(".engcrate/instance.json")).unwrap(),
        marker_before
    );
    assert_eq!(
        std::fs::read(first.join("README.md")).unwrap(),
        readme_before
    );
    assert!(first.join("inbox").read_dir().unwrap().any(|entry| {
        entry
            .unwrap()
            .path()
            .file_name()
            .and_then(|name| name.to_str())
            .map(|name| name.starts_with("20") && name.ends_with(".md"))
            .unwrap_or(false)
    }));

    let registry: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&registry_path).unwrap()).unwrap();
    assert_eq!(registry["registry_version"], 1);
    assert_eq!(registry["active_instance_id"], first_marker["instance_id"]);
    assert_eq!(registry["instances"].as_array().unwrap().len(), 1);
    let expected_first_path = first.canonicalize().unwrap().to_string_lossy().to_string();
    assert_eq!(registry["instances"][0]["path"], expected_first_path);
    assert_eq!(registry["instances"][0]["label"], "Recovered primary");

    let register_second = run(
        &bin,
        temporary.path(),
        &config,
        &["instance", "register", second.to_str().unwrap()],
    );
    assert!(
        register_second.status.success(),
        "{}",
        String::from_utf8_lossy(&register_second.stderr)
    );
    let registry: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&registry_path).unwrap()).unwrap();
    assert_eq!(registry["instances"].as_array().unwrap().len(), 2);
    assert!(registry["instances"]
        .as_array()
        .unwrap()
        .iter()
        .any(|entry| entry["instance_id"] == second_marker["instance_id"]));
    assert_eq!(registry["active_instance_id"], first_marker["instance_id"]);
}

#[test]
fn instance_recover_accepts_schema_invalid_registry() {
    let temporary = tempdir().unwrap();
    let vault = temporary.path().join("knowledge");
    let config = temporary.path().join("config");
    let bin = std::env::var_os("ENGCRATE_TEST_INSTALLED_BIN")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(env!("CARGO_BIN_EXE_engcrate")));
    let initialized = run(
        &bin,
        temporary.path(),
        &config,
        &["init", vault.to_str().unwrap()],
    );
    assert!(initialized.status.success());

    let registry_path = config.join("engcrate").join("instances.json");
    let corrupt_bytes = br#"{"registry_version":1,"instances":[],"unexpected":true}"#.to_vec();
    std::fs::write(&registry_path, &corrupt_bytes).unwrap();

    let recovered = run(
        &bin,
        temporary.path(),
        &config,
        &["instance", "recover", vault.to_str().unwrap()],
    );
    assert!(
        recovered.status.success(),
        "{}",
        String::from_utf8_lossy(&recovered.stderr)
    );
    let backup_path = String::from_utf8_lossy(&recovered.stdout)
        .lines()
        .find_map(|line| line.strip_prefix("Preserved corrupt registry: "))
        .map(std::path::PathBuf::from)
        .unwrap();
    assert_eq!(std::fs::read(backup_path).unwrap(), corrupt_bytes);
    let registry: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&registry_path).unwrap()).unwrap();
    assert_eq!(registry["instances"].as_array().unwrap().len(), 1);
}

#[test]
fn instance_recover_refuses_valid_registry_and_invalid_instance_without_changes() {
    let temporary = tempdir().unwrap();
    let vault = temporary.path().join("knowledge");
    let config = temporary.path().join("config");
    let bin = std::env::var_os("ENGCRATE_TEST_INSTALLED_BIN")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(env!("CARGO_BIN_EXE_engcrate")));
    let initialized = run(
        &bin,
        temporary.path(),
        &config,
        &["init", vault.to_str().unwrap()],
    );
    assert!(initialized.status.success());

    let registry_path = config.join("engcrate").join("instances.json");
    let valid_bytes = std::fs::read(&registry_path).unwrap();
    let valid_attempt = run(
        &bin,
        temporary.path(),
        &config,
        &["instance", "recover", vault.to_str().unwrap()],
    );
    assert!(!valid_attempt.status.success());
    assert!(String::from_utf8_lossy(&valid_attempt.stderr).contains("registry is valid"));
    assert_eq!(std::fs::read(&registry_path).unwrap(), valid_bytes);
    assert_eq!(
        std::fs::read_dir(config.join("engcrate")).unwrap().count(),
        1
    );

    let corrupt_bytes = b"{ invalid registry".to_vec();
    std::fs::write(&registry_path, &corrupt_bytes).unwrap();
    let missing = temporary.path().join("missing-instance");
    let missing_attempt = run(
        &bin,
        temporary.path(),
        &config,
        &["instance", "recover", missing.to_str().unwrap()],
    );
    assert!(!missing_attempt.status.success());
    assert_eq!(std::fs::read(&registry_path).unwrap(), corrupt_bytes);
    assert_eq!(
        std::fs::read_dir(config.join("engcrate")).unwrap().count(),
        1
    );

    let marker_path = vault.join(".engcrate/instance.json");
    let mut invalid_marker_value: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&marker_path).unwrap()).unwrap();
    invalid_marker_value["format_version"] = serde_json::json!(99);
    std::fs::write(
        &marker_path,
        serde_json::to_vec(&invalid_marker_value).unwrap(),
    )
    .unwrap();
    let invalid_marker = run(
        &bin,
        temporary.path(),
        &config,
        &["instance", "recover", vault.to_str().unwrap()],
    );
    assert!(!invalid_marker.status.success());
    assert_eq!(std::fs::read(&registry_path).unwrap(), corrupt_bytes);
    assert_eq!(
        std::fs::read_dir(config.join("engcrate")).unwrap().count(),
        1
    );
}

#[test]
fn instance_recover_requires_an_existing_registry_file() {
    let temporary = tempdir().unwrap();
    let vault = temporary.path().join("knowledge");
    let config = temporary.path().join("config");
    let bin = std::env::var_os("ENGCRATE_TEST_INSTALLED_BIN")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(env!("CARGO_BIN_EXE_engcrate")));
    let initialized = run(
        &bin,
        temporary.path(),
        &config,
        &["init", vault.to_str().unwrap()],
    );
    assert!(initialized.status.success());

    let registry_path = config.join("engcrate").join("instances.json");
    std::fs::remove_file(&registry_path).unwrap();
    let recovered = run(
        &bin,
        temporary.path(),
        &config,
        &["instance", "recover", vault.to_str().unwrap()],
    );
    assert!(!recovered.status.success());
    assert!(String::from_utf8_lossy(&recovered.stderr).contains("registry does not exist"));
    assert!(!registry_path.exists());
    assert_eq!(
        std::fs::read_dir(config.join("engcrate")).unwrap().count(),
        0
    );
}

#[test]
fn instance_recover_accepts_semantically_invalid_registry() {
    let temporary = tempdir().unwrap();
    let vault = temporary.path().join("knowledge");
    let config = temporary.path().join("config");
    let bin = std::env::var_os("ENGCRATE_TEST_INSTALLED_BIN")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(env!("CARGO_BIN_EXE_engcrate")));
    let initialized = run(
        &bin,
        temporary.path(),
        &config,
        &["init", vault.to_str().unwrap()],
    );
    assert!(initialized.status.success());

    let registry_path = config.join("engcrate").join("instances.json");
    let corrupt_bytes =
        br#"{"registry_version":1,"active_instance_id":"123e4567-e89b-12d3-a456-426614174000","instances":[]}"#
            .to_vec();
    std::fs::write(&registry_path, &corrupt_bytes).unwrap();

    let recovered = run(
        &bin,
        temporary.path(),
        &config,
        &["instance", "recover", vault.to_str().unwrap()],
    );
    assert!(
        recovered.status.success(),
        "{}",
        String::from_utf8_lossy(&recovered.stderr)
    );
    let backup_path = String::from_utf8_lossy(&recovered.stdout)
        .lines()
        .find_map(|line| line.strip_prefix("Preserved corrupt registry: "))
        .map(std::path::PathBuf::from)
        .unwrap();
    assert_eq!(std::fs::read(backup_path).unwrap(), corrupt_bytes);
    let registry: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&registry_path).unwrap()).unwrap();
    assert_eq!(
        registry["active_instance_id"],
        registry["instances"][0]["instance_id"]
    );
}

#[test]
fn export_cli_defaults_to_dry_run_and_apply_publishes_exact_files() {
    let temporary = tempdir().unwrap();
    let vault = temporary.path().join("knowledge");
    let destination = temporary.path().join("exported");
    let config = temporary.path().join("config");
    let bin = std::env::var_os("ENGCRATE_TEST_INSTALLED_BIN")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(env!("CARGO_BIN_EXE_engcrate")));

    let initialized = run(
        &bin,
        temporary.path(),
        &config,
        &["init", vault.to_str().unwrap()],
    );
    assert!(
        initialized.status.success(),
        "{}",
        String::from_utf8_lossy(&initialized.stderr)
    );

    let note_bytes = b"---\ntitle: Exported note\n---\n\nExact source bytes.\n";
    let attachment_bytes = [0, 1, 2, 127, 128, 255];
    std::fs::write(vault.join("inbox/exported.md"), note_bytes).unwrap();
    std::fs::write(vault.join("attachments/payload.bin"), attachment_bytes).unwrap();

    let dry_run = run(
        &bin,
        &vault,
        &config,
        &["export", destination.to_str().unwrap(), "--json"],
    );
    assert!(
        dry_run.status.success(),
        "{}",
        String::from_utf8_lossy(&dry_run.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&dry_run.stdout).unwrap();
    assert_eq!(report["dry_run"], true);
    assert_eq!(report["applied"], false);
    assert_eq!(report["files"], 4);
    assert!(!destination.exists());
    assert_eq!(
        std::fs::read(vault.join("inbox/exported.md")).unwrap(),
        note_bytes
    );
    assert_eq!(
        std::fs::read(vault.join("attachments/payload.bin")).unwrap(),
        attachment_bytes
    );

    let applied = run(
        &bin,
        &vault,
        &config,
        &["export", destination.to_str().unwrap(), "--apply", "--json"],
    );
    assert!(
        applied.status.success(),
        "{}",
        String::from_utf8_lossy(&applied.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&applied.stdout).unwrap();
    assert_eq!(report["dry_run"], false);
    assert_eq!(report["applied"], true);
    assert!(!destination.join("inbox/.gitkeep").exists());
    assert!(!destination.join("attachments/.gitkeep").exists());
    assert_eq!(
        std::fs::read(destination.join("inbox/exported.md")).unwrap(),
        note_bytes
    );
    assert_eq!(
        std::fs::read(destination.join("attachments/payload.bin")).unwrap(),
        attachment_bytes
    );
    assert_eq!(
        std::fs::read(vault.join("inbox/exported.md")).unwrap(),
        note_bytes
    );
    assert_eq!(
        std::fs::read(vault.join("attachments/payload.bin")).unwrap(),
        attachment_bytes
    );

    let repeated = run(
        &bin,
        &vault,
        &config,
        &["export", destination.to_str().unwrap(), "--apply"],
    );
    assert!(!repeated.status.success());
    assert_eq!(
        std::fs::read(destination.join("inbox/exported.md")).unwrap(),
        note_bytes
    );
    assert_eq!(
        std::fs::read(destination.join("attachments/payload.bin")).unwrap(),
        attachment_bytes
    );
}

#[test]
fn export_cli_rejects_missing_destination_parent_without_creating_it() {
    let temporary = tempdir().unwrap();
    let vault = temporary.path().join("knowledge");
    let missing_parent = temporary.path().join("not-created");
    let destination = missing_parent.join("exported");
    let config = temporary.path().join("config");
    let bin = std::env::var_os("ENGCRATE_TEST_INSTALLED_BIN")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(env!("CARGO_BIN_EXE_engcrate")));

    let initialized = run(
        &bin,
        temporary.path(),
        &config,
        &["init", vault.to_str().unwrap()],
    );
    assert!(
        initialized.status.success(),
        "{}",
        String::from_utf8_lossy(&initialized.stderr)
    );

    let output = run(
        &bin,
        &vault,
        &config,
        &["export", destination.to_str().unwrap(), "--apply"],
    );
    assert!(!output.status.success());
    assert!(!missing_parent.exists());
}

#[test]
fn export_cli_rejects_non_empty_destination_and_unknown_options() {
    let temporary = tempdir().unwrap();
    let vault = temporary.path().join("knowledge");
    let destination = temporary.path().join("existing");
    let config = temporary.path().join("config");
    let bin = std::env::var_os("ENGCRATE_TEST_INSTALLED_BIN")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(env!("CARGO_BIN_EXE_engcrate")));

    let initialized = run(
        &bin,
        temporary.path(),
        &config,
        &["init", vault.to_str().unwrap()],
    );
    assert!(initialized.status.success());
    std::fs::create_dir(&destination).unwrap();
    std::fs::write(destination.join("keep.txt"), b"user data").unwrap();

    let collision = run(
        &bin,
        &vault,
        &config,
        &["export", destination.to_str().unwrap(), "--apply"],
    );
    assert!(!collision.status.success());
    assert_eq!(
        std::fs::read(destination.join("keep.txt")).unwrap(),
        b"user data"
    );

    let unknown = run(
        &bin,
        &vault,
        &config,
        &["export", destination.to_str().unwrap(), "--overwrite"],
    );
    assert!(!unknown.status.success());
    assert!(String::from_utf8_lossy(&unknown.stderr).contains("usage: engcrate export"));
}

#[test]
fn validate_rejects_unknown_future_document_schema_without_changing_bytes() {
    let temporary = tempdir().unwrap();
    let vault = temporary.path().join("knowledge");
    let config = temporary.path().join("config");
    let bin = std::env::var_os("ENGCRATE_TEST_INSTALLED_BIN")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(env!("CARGO_BIN_EXE_engcrate")));

    let initialized = run(
        &bin,
        temporary.path(),
        &config,
        &["init", vault.to_str().unwrap()],
    );
    assert!(
        initialized.status.success(),
        "{}",
        String::from_utf8_lossy(&initialized.stderr)
    );

    let document_path = vault.join("inbox/future-schema.md");
    let future_document = b"---\nschema_version: 99\ntype: capture\ntitle: Future schema\ncreated_at: 2026-01-01T00:00:00Z\nupdated_at: 2026-01-01T00:00:00Z\n---\n\nPreserve this document exactly.\n";
    std::fs::write(&document_path, future_document).unwrap();

    let validation = run(&bin, &vault, &config, &["validate", "--json"]);
    assert!(!validation.status.success());
    let stdout = String::from_utf8_lossy(&validation.stdout);
    let report: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(report["valid"], false);
    assert!(
        stdout.contains(&document_path.display().to_string()),
        "validation did not report the future-schema document: {stdout}"
    );
    assert_eq!(
        std::fs::read(&document_path).unwrap(),
        future_document,
        "validation must not rewrite an unknown future document"
    );
}

#[test]
fn content_writes_fail_closed_when_a_future_document_schema_exists() {
    let temporary = tempdir().unwrap();
    let vault = temporary.path().join("knowledge");
    let config = temporary.path().join("config");
    let source = temporary.path().join("import-source");
    let export = temporary.path().join("exported");
    let bin = std::env::var_os("ENGCRATE_TEST_INSTALLED_BIN")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(env!("CARGO_BIN_EXE_engcrate")));

    let initialized = run(
        &bin,
        temporary.path(),
        &config,
        &["init", vault.to_str().unwrap()],
    );
    assert!(
        initialized.status.success(),
        "{}",
        String::from_utf8_lossy(&initialized.stderr)
    );
    let project = run(&bin, &vault, &config, &["project", "new", "demo"]);
    assert!(
        project.status.success(),
        "{}",
        String::from_utf8_lossy(&project.stderr)
    );

    let document_path = vault.join("inbox/future-schema.md");
    let future_document = b"---\nschema_version: 99\ntype: capture\ntitle: Future schema\ncreated_at: '2026-01-01T00:00:00Z'\nupdated_at: '2026-01-01T00:00:00Z'\n---\n\nPreserve this document exactly.\n";
    std::fs::write(&document_path, future_document).unwrap();

    let capture = run(&bin, &vault, &config, &["capture", "Must not be written"]);
    assert!(!capture.status.success());
    assert!(String::from_utf8_lossy(&capture.stderr).contains("schema_version"));
    assert!(!vault.join("inbox/must-not-be-written.md").exists());

    let new_project = run(&bin, &vault, &config, &["project", "new", "must-not-exist"]);
    assert!(!new_project.status.success());
    assert!(!vault.join("projects/must-not-exist").exists());

    let new_note = run(
        &bin,
        &vault,
        &config,
        &["note", "new", "demo", "must-not-exist"],
    );
    assert!(!new_note.status.success());
    assert!(!vault.join("projects/demo/notes/must-not-exist.md").exists());

    let new_decision = run(
        &bin,
        &vault,
        &config,
        &["decision", "new", "demo", "must-not-exist"],
    );
    assert!(!new_decision.status.success());
    assert!(!vault
        .join("projects/demo/decisions/must-not-exist.md")
        .exists());

    std::fs::create_dir(&source).unwrap();
    std::fs::write(
        source.join("imported.md"),
        b"---\nschema_version: 1\ntype: reference\ntitle: Import candidate\ncreated_at: '2026-01-01T00:00:00Z'\nupdated_at: '2026-01-01T00:00:00Z'\n---\n\nImport candidate.\n",
    )
    .unwrap();
    let dry_run = run(&bin, &vault, &config, &["import", source.to_str().unwrap()]);
    assert!(
        dry_run.status.success(),
        "{}",
        String::from_utf8_lossy(&dry_run.stderr)
    );
    let applied_import = run(
        &bin,
        &vault,
        &config,
        &["import", source.to_str().unwrap(), "--apply"],
    );
    assert!(
        applied_import.status.success(),
        "{}",
        String::from_utf8_lossy(&applied_import.stderr)
    );
    assert!(vault.join("reference/imported.md").exists());
    assert_eq!(
        std::fs::read(&document_path).unwrap(),
        future_document,
        "import must not modify an existing future-format document"
    );

    let exported = run(
        &bin,
        &vault,
        &config,
        &["export", export.to_str().unwrap(), "--apply"],
    );
    assert!(
        exported.status.success(),
        "{}",
        String::from_utf8_lossy(&exported.stderr)
    );
    assert_eq!(
        std::fs::read(export.join("inbox/future-schema.md")).unwrap(),
        future_document,
        "read-only export must preserve future-format source bytes"
    );
    assert_eq!(
        std::fs::read(&document_path).unwrap(),
        future_document,
        "blocked writes and export must not modify the future-format source"
    );
}

#[test]
fn capture_refuses_unknown_future_instance_format_without_writing() {
    let temporary = tempdir().unwrap();
    let vault = temporary.path().join("knowledge");
    let config = temporary.path().join("config");
    let bin = std::env::var_os("ENGCRATE_TEST_INSTALLED_BIN")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(env!("CARGO_BIN_EXE_engcrate")));

    let initialized = run(
        &bin,
        temporary.path(),
        &config,
        &["init", vault.to_str().unwrap()],
    );
    assert!(
        initialized.status.success(),
        "{}",
        String::from_utf8_lossy(&initialized.stderr)
    );

    let marker_path = vault.join(".engcrate/instance.json");
    let mut marker: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&marker_path).unwrap()).unwrap();
    marker["format_version"] = serde_json::json!(99);
    let future_marker = serde_json::to_vec_pretty(&marker).unwrap();
    std::fs::write(&marker_path, &future_marker).unwrap();

    let capture = run(&bin, &vault, &config, &["capture", "Must not be written"]);
    assert!(!capture.status.success());
    assert!(
        String::from_utf8_lossy(&capture.stderr).contains(&marker_path.display().to_string()),
        "capture failed for an unexpected reason: {}",
        String::from_utf8_lossy(&capture.stderr)
    );
    assert_eq!(std::fs::read(&marker_path).unwrap(), future_marker);
    assert_eq!(
        std::fs::read_dir(vault.join("inbox"))
            .unwrap()
            .filter_map(Result::ok)
            .count(),
        1,
        "only the original .gitkeep may remain"
    );
}
