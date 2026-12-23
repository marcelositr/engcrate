use std::process::Command;
use tempfile::tempdir;

fn run(bin: &str, cwd: &std::path::Path, config: &std::path::Path, args: &[&str]) -> std::process::Output {
    let mut command = Command::new(bin);
    command.current_dir(cwd)
        .env("XDG_CONFIG_HOME", config)
        .env("HOME", config)
        .env("APPDATA", config);
    command.args(args).output().expect("engcrate process should start")
}

#[test]
fn new_user_can_init_capture_project_decision_and_validate() {
    let temp = tempdir().unwrap();
    let vault = temp.path().join("knowledge");
    let config = temp.path().join("config");
    let bin = env!("CARGO_BIN_EXE_engcrate");

    let init = run(bin, temp.path(), &config, &["init", vault.to_str().unwrap()]);
    assert!(init.status.success(), "{}", String::from_utf8_lossy(&init.stderr));
    assert!(vault.join("AGENTS.md").is_file());
    assert!(vault.join("templates/postmortem.md").is_file());

    let capture = run(bin, &vault, &config, &["capture", "First note from a new user"]);
    assert!(capture.status.success(), "{}", String::from_utf8_lossy(&capture.stderr));
    assert!(vault.join("inbox").read_dir().unwrap().next().is_some());

    let project = run(bin, &vault, &config, &["project", "new", "orbit-ledger"]);
    assert!(project.status.success(), "{}", String::from_utf8_lossy(&project.stderr));
    assert!(vault.join("projects/orbit-ledger/state.md").is_file());

    let decision = run(bin, &vault, &config, &["decision", "new", "orbit-ledger", "use-postgresql"]);
    assert!(decision.status.success(), "{}", String::from_utf8_lossy(&decision.stderr));

    let validate = run(bin, &vault, &config, &["validate"]);
    assert!(validate.status.success(), "{}", String::from_utf8_lossy(&validate.stdout));
    assert!(String::from_utf8_lossy(&validate.stdout).contains("Validation passed"));
}

#[test]
fn init_refuses_non_empty_destination() {
    let temp = tempdir().unwrap();
    let vault = temp.path().join("not-empty");
    std::fs::create_dir_all(&vault).unwrap();
    std::fs::write(vault.join("keep.txt"), "user data").unwrap();
    let output = run(env!("CARGO_BIN_EXE_engcrate"), temp.path(), &temp.path().join("config"), &["init", vault.to_str().unwrap()]);
    assert!(!output.status.success());
    assert_eq!(std::fs::read_to_string(vault.join("keep.txt")).unwrap(), "user data");
}

#[test]
fn instance_commands_register_list_use_and_show_current() {
    let temp = tempdir().unwrap();
    let vault = temp.path().join("knowledge");
    let config = temp.path().join("config");
    let bin = env!("CARGO_BIN_EXE_engcrate");
    let init = run(bin, temp.path(), &config, &["init", vault.to_str().unwrap()]);
    assert!(init.status.success(), "{}", String::from_utf8_lossy(&init.stderr));
    let marker: serde_json::Value = serde_json::from_slice(&std::fs::read(vault.join(".engcrate/instance.json")).unwrap()).unwrap();
    let id = marker["instance_id"].as_str().unwrap();

    let register = run(bin, temp.path(), &config, &["instance", "register", vault.to_str().unwrap(), "--label", "Test vault"]);
    assert!(register.status.success(), "{}", String::from_utf8_lossy(&register.stderr));
    let list = run(bin, temp.path(), &config, &["instance", "list", "--json"]);
    assert!(list.status.success());
    assert!(String::from_utf8_lossy(&list.stdout).contains(id));
    let use_default = run(bin, temp.path(), &config, &["instance", "use", id]);
    assert!(use_default.status.success(), "{}", String::from_utf8_lossy(&use_default.stderr));
    let current = run(bin, &vault, &config, &["instance", "current", "--json"]);
    assert!(current.status.success(), "{}", String::from_utf8_lossy(&current.stderr));
    assert!(String::from_utf8_lossy(&current.stdout).contains(id));
}
