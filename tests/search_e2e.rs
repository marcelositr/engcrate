use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use tempfile::tempdir;

fn binary() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_engcrate"))
}

fn run(bin: &Path, cwd: &Path, config: &Path, args: &[&str]) -> Output {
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

fn run_with_stdin(bin: &Path, cwd: &Path, config: &Path, args: &[&str], input: &str) -> Output {
    use std::io::Write;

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
        .expect("write fictional test note");
    child.wait_with_output().expect("wait for engcrate process")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn search_updates_incrementally_and_recovers_deleted_or_corrupt_index() {
    let temp = tempdir().unwrap();
    let vault = temp.path().join("knowledge");
    let config = temp.path().join("config");
    let bin = binary();

    let init = run(
        &bin,
        temp.path(),
        &config,
        &["init", vault.to_str().unwrap()],
    );
    assert!(init.status.success(), "{}", stdout(&init));

    let capture = run(
        &bin,
        &vault,
        &config,
        &["capture", "Café de integração com banco fictício"],
    );
    assert!(capture.status.success(), "{}", stdout(&capture));

    let first = run(&bin, &vault, &config, &["search", "cafe", "--json"]);
    assert!(first.status.success(), "{}", stdout(&first));
    let first_json: Value = serde_json::from_slice(&first.stdout).unwrap();
    assert_eq!(first_json["results"].as_array().unwrap().len(), 1);
    assert_eq!(first_json["index_rebuilt"], true);
    assert_eq!(first_json["index_schema_version"], 2);
    assert_eq!(first_json["scan_complete"], true);
    assert_eq!(first_json["skipped_documents"], 0);
    assert!(vault.join(".engcrate/index.sqlite").is_file());

    let warm_search = run(&bin, &vault, &config, &["search", "cafe", "--json"]);
    assert!(warm_search.status.success(), "{}", stdout(&warm_search));
    let warm_json: Value = serde_json::from_slice(&warm_search.stdout).unwrap();
    assert_eq!(warm_json["index_rebuilt"], false);
    assert_eq!(warm_json["updated_documents"], 0);
    assert_eq!(warm_json["removed_documents"], 0);

    let incremental_capture = run(
        &bin,
        &vault,
        &config,
        &["capture", "Fresh incremental capture term"],
    );
    assert!(
        incremental_capture.status.success(),
        "{}",
        stdout(&incremental_capture)
    );
    let capture_search = run(
        &bin,
        &vault,
        &config,
        &["search", "incremental", "capture", "term", "--json"],
    );
    assert!(
        capture_search.status.success(),
        "{}",
        stdout(&capture_search)
    );
    let capture_json: Value = serde_json::from_slice(&capture_search.stdout).unwrap();
    assert!(capture_json["results"]
        .as_array()
        .unwrap()
        .iter()
        .any(|item| { item["title"] == "Fresh incremental capture term" }));
    assert_eq!(capture_json["index_rebuilt"], false);
    assert_eq!(capture_json["updated_documents"], 1);

    let project = run(&bin, &vault, &config, &["project", "new", "orbit-ledger"]);
    assert!(project.status.success(), "{}", stdout(&project));

    let note = run_with_stdin(
        &bin,
        &vault,
        &config,
        &["note", "new", "orbit-ledger", "search-context"],
        "Fictional manualeditold project note\nSearchable content about index freshness.\n",
    );
    assert!(note.status.success(), "{}", stdout(&note));

    let filtered = run(
        &bin,
        &vault,
        &config,
        &[
            "search",
            "manualeditold",
            "--project",
            "orbit-ledger",
            "--type",
            "project-note",
            "--limit",
            "5",
            "--json",
        ],
    );
    assert!(filtered.status.success(), "{}", stdout(&filtered));
    let filtered_json: Value = serde_json::from_slice(&filtered.stdout).unwrap();
    assert_eq!(filtered_json["results"].as_array().unwrap().len(), 1);
    assert_eq!(filtered_json["results"][0]["type"], "project-note");
    assert_eq!(filtered_json["results"][0]["project"], "orbit-ledger");

    let decision = run(
        &bin,
        &vault,
        &config,
        &[
            "decision",
            "new",
            "orbit-ledger",
            "security-search-decision",
        ],
    );
    assert!(decision.status.success(), "{}", stdout(&decision));
    let decision_search = run(
        &bin,
        &vault,
        &config,
        &[
            "search",
            "security decision",
            "--project",
            "orbit-ledger",
            "--type",
            "decision",
            "--json",
        ],
    );
    assert!(
        decision_search.status.success(),
        "{}",
        stdout(&decision_search)
    );
    let decision_json: Value = serde_json::from_slice(&decision_search.stdout).unwrap();
    assert_eq!(decision_json["results"].as_array().unwrap().len(), 1);

    let note_path = vault.join("projects/orbit-ledger/notes/search-context.md");
    let old_content = fs::read_to_string(&note_path).unwrap();
    fs::write(
        &note_path,
        old_content.replace("manualeditold", "manualeditnew"),
    )
    .unwrap();

    let edited = run(
        &bin,
        &vault,
        &config,
        &["search", "manualeditnew", "--json"],
    );
    assert!(edited.status.success(), "{}", stdout(&edited));
    let edited_json: Value = serde_json::from_slice(&edited.stdout).unwrap();
    assert!(edited_json["results"]
        .as_array()
        .unwrap()
        .iter()
        .any(|item| { item["path"] == "projects/orbit-ledger/notes/search-context.md" }));

    let index = vault.join(".engcrate/index.sqlite");
    fs::remove_file(&index).unwrap();
    let after_delete = run(
        &bin,
        &vault,
        &config,
        &["search", "manualeditnew", "--json"],
    );
    assert!(after_delete.status.success(), "{}", stdout(&after_delete));
    let deleted_json: Value = serde_json::from_slice(&after_delete.stdout).unwrap();
    assert_eq!(deleted_json["index_rebuilt"], true);
    assert_eq!(deleted_json["results"].as_array().unwrap().len(), 1);

    fs::write(&index, b"corrupt fictional index bytes").unwrap();
    let after_corruption = run(
        &bin,
        &vault,
        &config,
        &["search", "manualeditnew", "--json"],
    );
    assert!(
        after_corruption.status.success(),
        "{}",
        stdout(&after_corruption)
    );
    let corrupt_json: Value = serde_json::from_slice(&after_corruption.stdout).unwrap();
    assert_eq!(corrupt_json["index_rebuilt"], true);
    assert_eq!(corrupt_json["results"].as_array().unwrap().len(), 1);

    let rebuilt = run(&bin, &vault, &config, &["index", "rebuild", "--json"]);
    assert!(rebuilt.status.success(), "{}", stdout(&rebuilt));
    let rebuild_json: Value = serde_json::from_slice(&rebuilt.stdout).unwrap();
    assert_eq!(rebuild_json["index_schema_version"], 2);
    assert_eq!(rebuild_json["scan_complete"], true);
    assert!(rebuild_json["indexed_documents"].as_u64().unwrap() >= 3);

    let deletable = vault.join("inbox/deletion-check.md");
    fs::write(
        &deletable,
        "---\nschema_version: 1\ntype: capture\ntitle: Deletion fixture\ncreated_at: '2026-01-01T00:00:00Z'\nupdated_at: '2026-01-01T00:00:00Z'\n---\n\nunique-deletion-token\n",
    )
    .unwrap();
    let before_delete = run(
        &bin,
        &vault,
        &config,
        &["search", "unique-deletion-token", "--json"],
    );
    assert!(before_delete.status.success(), "{}", stdout(&before_delete));
    let before_delete_json: Value = serde_json::from_slice(&before_delete.stdout).unwrap();
    assert_eq!(before_delete_json["results"].as_array().unwrap().len(), 1);

    fs::remove_file(&deletable).unwrap();
    let after_delete = run(
        &bin,
        &vault,
        &config,
        &["search", "unique-deletion-token", "--json"],
    );
    assert!(after_delete.status.success(), "{}", stdout(&after_delete));
    let after_delete_json: Value = serde_json::from_slice(&after_delete.stdout).unwrap();
    assert!(after_delete_json["results"].as_array().unwrap().is_empty());
    assert_eq!(after_delete_json["removed_documents"], 1);
}

#[test]
fn search_handles_empty_and_hostile_queries_and_enforces_limit() {
    let temp = tempdir().unwrap();
    let vault = temp.path().join("knowledge");
    let config = temp.path().join("config");
    let bin = binary();

    let init = run(
        &bin,
        temp.path(),
        &config,
        &["init", vault.to_str().unwrap()],
    );
    assert!(init.status.success(), "{}", stdout(&init));

    let empty = run(&bin, &vault, &config, &["search", "--json"]);
    assert!(!empty.status.success());
    let empty_json: Value = serde_json::from_slice(&empty.stdout).unwrap();
    assert!(empty_json["error"]
        .as_str()
        .unwrap()
        .contains("no searchable terms"));
    assert_eq!(empty_json["index_schema_version"], 2);

    let missing_option = run(
        &bin,
        &vault,
        &config,
        &["search", "alpha", "--project", "--json"],
    );
    assert!(!missing_option.status.success());
    let missing_option_json: Value = serde_json::from_slice(&missing_option.stdout).unwrap();
    assert!(missing_option_json["error"]
        .as_str()
        .unwrap()
        .contains("--project requires"));
    assert_eq!(missing_option_json["index_schema_version"], 2);

    let version = run(&bin, &vault, &config, &["version", "--json"]);
    assert!(version.status.success(), "{}", stdout(&version));
    let version_json: Value = serde_json::from_slice(&version.stdout).unwrap();
    assert_eq!(version_json["index_schema_version"], 2);

    let hostile = run(
        &bin,
        &vault,
        &config,
        &[
            "search",
            r#"alpha") OR 1=1; DROP TABLE documents_fts --"#,
            "--json",
        ],
    );
    assert!(hostile.status.success(), "{}", stdout(&hostile));
    let hostile_json: Value = serde_json::from_slice(&hostile.stdout).unwrap();
    assert!(hostile_json["results"].as_array().unwrap().is_empty());

    let invalid_limit = run(
        &bin,
        &vault,
        &config,
        &["search", "anything", "--limit", "1000"],
    );
    assert!(!invalid_limit.status.success());
    assert!(String::from_utf8_lossy(&invalid_limit.stderr).contains("between 1 and 100"));
}

#[test]
#[ignore = "manual performance measurement; generates 10,000 fictional Markdown notes"]
fn manual_benchmark_search_with_ten_thousand_notes() {
    use std::time::Instant;

    let temp = tempdir().unwrap();
    let vault = temp.path().join("benchmark-instance");
    let config = temp.path().join("config");
    let bin = std::env::var_os("ENGCRATE_BENCH_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(binary);

    let init = run(
        &bin,
        temp.path(),
        &config,
        &["init", vault.to_str().unwrap()],
    );
    assert!(init.status.success(), "{}", stdout(&init));

    let inbox = vault.join("inbox");
    let started = Instant::now();
    for number in 0..10_000 {
        let title = format!("Synthetic engineering note {number:05}");
        let content = format!(
            "---\nschema_version: 1\ntype: capture\ntitle: \"{title}\"\ncreated_at: '2026-01-01T00:00:00Z'\nupdated_at: '2026-01-01T00:00:00Z'\ntags:\n  - benchmark\n  - corpus\n---\n\nFictional benchmark corpus record {number:05}. Search measures incremental scan and query latency for a ten thousand note instance.\n"
        );
        fs::write(inbox.join(format!("synthetic-{number:05}.md")), content).unwrap();
    }
    let generation_time = started.elapsed();

    let build_started = Instant::now();
    let build = run(&bin, &vault, &config, &["index", "rebuild", "--json"]);
    let build_time = build_started.elapsed();
    assert!(build.status.success(), "{}", stdout(&build));
    let build_json: Value = serde_json::from_slice(&build.stdout).unwrap();
    assert_eq!(build_json["indexed_documents"], 10_000);
    assert_eq!(build_json["scan_complete"], true);

    let mut samples = Vec::new();
    for _ in 0..9 {
        let query_started = Instant::now();
        let output = run(
            &bin,
            &vault,
            &config,
            &["search", "benchmark", "corpus", "--limit", "10", "--json"],
        );
        samples.push(query_started.elapsed());
        assert!(output.status.success(), "{}", stdout(&output));
        let report: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report["results"].as_array().unwrap().len(), 10);
        assert_eq!(report["updated_documents"], 0);
        assert_eq!(report["scan_complete"], true);
    }
    samples.sort();
    let p50 = samples[samples.len() / 2];
    let p95 = samples[((samples.len() as f64 * 0.95).ceil() as usize - 1).min(samples.len() - 1)];

    println!("Generated notes: 10,000");
    println!("Corpus generation: {:.2?}", generation_time);
    println!("Initial CLI index rebuild: {:.2?}", build_time);
    println!("End-to-end CLI search latency p50 (9 runs): {:.2?}", p50);
    println!("End-to-end CLI search latency p95 (9 runs): {:.2?}", p95);
    println!("Query: benchmark corpus; result limit: 10");
}
