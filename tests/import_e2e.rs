use std::{
    fs,
    path::Path,
    process::{Command, Output},
};
use tempfile::tempdir;

fn run(bin: &Path, cwd: &Path, config: &Path, args: &[&str]) -> Output {
    Command::new(bin)
        .current_dir(cwd)
        .env("XDG_CONFIG_HOME", config)
        .env("HOME", config)
        .env("APPDATA", config)
        .env_remove("ENGCRATE_INSTANCE")
        .args(args)
        .output()
        .expect("engcrate should start")
}
fn setup() -> (
    tempfile::TempDir,
    std::path::PathBuf,
    std::path::PathBuf,
    std::path::PathBuf,
) {
    let temp = tempdir().unwrap();
    let root = temp.path().join("instance");
    let source = temp.path().join("source");
    let config = temp.path().join("config");
    fs::create_dir_all(&source).unwrap();
    let bin = Path::new(env!("CARGO_BIN_EXE_engcrate"));
    let init = run(bin, temp.path(), &config, &["init", root.to_str().unwrap()]);
    assert!(
        init.status.success(),
        "{}",
        String::from_utf8_lossy(&init.stderr)
    );
    (temp, root, source, config)
}
fn import(root: &Path, source: &Path, config: &Path, args: &[&str]) -> Output {
    let mut values = vec!["import", source.to_str().unwrap()];
    values.extend_from_slice(args);
    run(
        Path::new(env!("CARGO_BIN_EXE_engcrate")),
        root,
        config,
        &values,
    )
}

#[test]
fn empty_gitkeep_files_are_ignored_but_non_empty_files_are_preserved() {
    let (_t, root, source, config) = setup();
    fs::create_dir_all(source.join("nested")).unwrap();
    fs::write(source.join(".gitkeep"), b"").unwrap();
    fs::write(source.join("nested/.gitkeep"), b"keep this content").unwrap();

    let out = import(&root, &source, &config, &["--apply"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!root.join("attachments/gitkeep.txt").exists());
    assert_eq!(
        fs::read(root.join("attachments/nested/gitkeep.txt")).unwrap(),
        b"keep this content"
    );
}

#[test]
fn source_and_destination_trees_must_not_overlap() {
    let (_t, root, _source, config) = setup();
    let out = import(&root, &root, &config, &[]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("must not overlap"));
}

#[test]
fn dry_run_is_default_and_generic_notes_land_in_reference() {
    let (_t, root, source, config) = setup();
    fs::create_dir_all(source.join("folder/sub")).unwrap();
    fs::write(source.join("folder/sub/design.md"), "# Design\n\nBody\n").unwrap();
    let out = import(&root, &source, &config, &[]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("dry-run"));
    assert!(!root.join("reference/design.md").exists());
    assert!(!root.join("reference/folder/sub/design.md").exists());
    assert_eq!(
        fs::read_to_string(source.join("folder/sub/design.md")).unwrap(),
        "# Design\n\nBody\n"
    );
    let applied = import(&root, &source, &config, &["--apply"]);
    assert!(
        applied.status.success(),
        "{}",
        String::from_utf8_lossy(&applied.stderr)
    );
    assert!(root.join("reference/design.md").is_file());
    assert!(!root.join("reference/folder/sub/design.md").exists());
    assert!(!root.join("notes").exists());
    assert!(source.join("folder/sub/design.md").is_file());

    let validation = run(
        Path::new(env!("CARGO_BIN_EXE_engcrate")),
        &root,
        &config,
        &["validate"],
    );
    assert!(
        validation.status.success(),
        "{}",
        String::from_utf8_lossy(&validation.stderr)
    );

    let search = run(
        Path::new(env!("CARGO_BIN_EXE_engcrate")),
        &root,
        &config,
        &["search", "design", "--json"],
    );
    assert!(
        search.status.success(),
        "{}",
        String::from_utf8_lossy(&search.stderr)
    );
    let search_json: serde_json::Value = serde_json::from_slice(&search.stdout).unwrap();
    assert!(search_json["results"]
        .as_array()
        .unwrap()
        .iter()
        .any(|item| { item["path"] == "reference/design.md" }));
}

#[test]
fn nested_project_notes_are_normalized_to_the_approved_layout() {
    let (_t, root, source, config) = setup();
    fs::create_dir_all(source.join("projects/orbit/notes/linux")).unwrap();
    fs::write(source.join("projects/orbit/state.md"), "# Orbit state\n").unwrap();
    fs::write(
        source.join("projects/orbit/notes/linux/workflow.md"),
        "---\nproject: orbit\ntype: project-note\ntitle: Linux workflow\n---\nNested workflow content\n",
    )
    .unwrap();

    let out = import(&root, &source, &config, &["--apply"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(root.join("projects/orbit/state.md").is_file());
    assert!(root.join("projects/orbit/notes/workflow.md").is_file());
    assert!(!root.join("projects/orbit/notes/linux/workflow.md").exists());

    let validation = run(
        Path::new(env!("CARGO_BIN_EXE_engcrate")),
        &root,
        &config,
        &["validate"],
    );
    assert!(
        validation.status.success(),
        "{}",
        String::from_utf8_lossy(&validation.stderr)
    );

    let search = run(
        Path::new(env!("CARGO_BIN_EXE_engcrate")),
        &root,
        &config,
        &["search", "workflow", "--json"],
    );
    assert!(
        search.status.success(),
        "{}",
        String::from_utf8_lossy(&search.stderr)
    );
    let search_json: serde_json::Value = serde_json::from_slice(&search.stdout).unwrap();
    assert!(search_json["results"]
        .as_array()
        .unwrap()
        .iter()
        .any(|item| { item["path"] == "projects/orbit/notes/workflow.md" }));
}

#[test]
fn nested_notes_with_same_filename_block_flattening_without_overwrite() {
    let (_t, root, source, config) = setup();
    fs::create_dir_all(source.join("linux")).unwrap();
    fs::create_dir_all(source.join("windows")).unwrap();
    fs::write(source.join("linux/setup.md"), "# Linux setup\n").unwrap();
    fs::write(source.join("windows/setup.md"), "# Windows setup\n").unwrap();

    let out = import(&root, &source, &config, &["--apply"]);
    assert!(out.status.success());
    assert!(!root.join("reference/setup.md").exists());
    assert!(String::from_utf8_lossy(&out.stdout).contains("destination collision"));
}

#[test]
fn captures_project_state_and_decisions_use_approved_layout() {
    let (_t, root, source, config) = setup();
    fs::create_dir_all(source.join("inbox")).unwrap();
    fs::create_dir_all(source.join("projects/orbit/decisions")).unwrap();
    fs::write(source.join("inbox/capture.md"), "# Capture\n").unwrap();
    fs::write(source.join("projects/orbit/state.md"), "# State\n").unwrap();
    fs::write(
        source.join("projects/orbit/decisions/001-choice.md"),
        "# Choice\n",
    )
    .unwrap();
    let out = import(&root, &source, &config, &["--apply"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(root.join("inbox/capture.md").is_file());
    assert!(root.join("projects/orbit/state.md").is_file());
    assert!(root
        .join("projects/orbit/decisions/001-choice.md")
        .is_file());
}

#[test]
fn wikilinks_resolve_after_full_inventory_and_unknown_frontmatter_is_preserved() {
    let (_t, root, source, config) = setup();
    fs::write(source.join("A.md"),"---\ntitle: Alpha\ncustom_field: keep-this-value\n---\nSee [[B|Beta]] and [plain link](B.md).\n").unwrap();
    fs::write(source.join("B.md"), "# Beta\n").unwrap();
    let out = import(&root, &source, &config, &["--apply"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let a = fs::read_to_string(root.join("reference/a.md")).unwrap();
    assert!(a.contains("[Beta](b.md)"));
    assert!(a.contains("[plain link](b.md)"));
    assert!(a.contains("custom_field: keep-this-value"));
    assert!(String::from_utf8_lossy(&out.stdout).contains("Unknown frontmatter: 1"));
}

#[test]
fn import_report_counts_only_actual_markdown_conversions() {
    let (_t, root, source, config) = setup();
    fs::write(source.join("plain.md"), "# Plain note\n").unwrap();
    fs::write(
        source.join("unknown-frontmatter.md"),
        "---\ntitle: Preserved metadata\ncustom_field: keep-me\n---\nNo links here.\n",
    )
    .unwrap();
    fs::write(source.join("wikilink.md"), "See [[Wiki target]].\n").unwrap();
    fs::write(source.join("Wiki target.md"), "# Wiki target\n").unwrap();
    fs::write(
        source.join("relative-link.md"),
        "See [the target](Linked.md).\n",
    )
    .unwrap();
    fs::write(source.join("Linked.md"), "# Linked target\n").unwrap();

    let out = import(&root, &source, &config, &["--apply"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let report = String::from_utf8_lossy(&out.stdout);
    assert!(
        report.contains("Imported: 4  Converted: 2  Excluded: 0"),
        "{report}"
    );
    assert!(report.contains("import: plain.md -> reference/plain.md"));
    assert!(report.contains("import: unknown-frontmatter.md -> reference/unknown-frontmatter.md"));
    assert!(report.contains("convert: wikilink.md -> reference/wikilink.md"));
    assert!(report.contains("convert: relative-link.md -> reference/relative-link.md"));
    assert!(
        fs::read_to_string(root.join("reference/unknown-frontmatter.md"))
            .unwrap()
            .contains("custom_field: keep-me")
    );
}

#[test]
fn markdown_extension_is_normalized_to_md() {
    let (_t, root, source, config) = setup();
    fs::write(source.join("overview.markdown"), "# Overview\n").unwrap();
    let out = import(&root, &source, &config, &["--apply"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(root.join("reference/overview.md").is_file());
}

#[test]
fn unresolved_wikilink_is_preserved_and_reported() {
    let (_t, root, source, config) = setup();
    fs::write(
        source.join("A.md"),
        "See [[Missing note]] and [missing](missing.md).\n",
    )
    .unwrap();
    let out = import(&root, &source, &config, &[]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("unresolved"));
    assert!(String::from_utf8_lossy(&out.stdout).contains("relative Markdown link(s) unresolved"));
}

#[test]
fn destination_collision_never_overwrites() {
    let (_t, root, source, config) = setup();
    fs::write(source.join("same name.md"), "# First\n").unwrap();
    fs::write(source.join("same_name.md"), "# Second\n").unwrap();
    let out = import(&root, &source, &config, &["--apply"]);
    assert!(out.status.success());
    assert!(!root.join("reference/same-name.md").exists());
    assert!(String::from_utf8_lossy(&out.stdout).contains("collision"));
}

#[test]
fn existing_destination_is_never_overwritten() {
    let (_t, root, source, config) = setup();
    fs::write(source.join("note.md"), "# Imported\n").unwrap();
    fs::create_dir_all(root.join("reference")).unwrap();
    fs::write(root.join("reference/note.md"), "user-owned\n").unwrap();
    let out = import(&root, &source, &config, &["--apply"]);
    assert!(out.status.success());
    assert_eq!(
        fs::read_to_string(root.join("reference/note.md")).unwrap(),
        "user-owned\n"
    );
}

#[test]
fn obsidian_metadata_directory_is_ignored() {
    let (_t, root, source, config) = setup();
    fs::create_dir_all(source.join(".obsidian")).unwrap();
    fs::write(source.join(".obsidian/plugins.json"), "{}").unwrap();
    fs::write(source.join("note.md"), "# Note\n").unwrap();
    let out = import(&root, &source, &config, &[]);
    assert!(out.status.success());
    assert!(!String::from_utf8_lossy(&out.stdout).contains(".obsidian"));
}

#[test]
fn attachments_are_identified_by_content_and_disguised_executables_are_excluded() {
    let (_t, root, source, config) = setup();
    fs::create_dir_all(source.join("assets")).unwrap();
    fs::write(
        source.join("assets/image.bin"),
        b"\x89PNG\r\n\x1a\nminimal signature",
    )
    .unwrap();
    fs::write(
        source.join("assets/program.png"),
        b"#!/bin/sh\necho unsafe\n",
    )
    .unwrap();
    fs::write(
        source.join("assets/vector.svg"),
        b"<svg xmlns='http://www.w3.org/2000/svg'/>",
    )
    .unwrap();
    let out = import(&root, &source, &config, &["--apply"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(root.join("attachments/assets/image.png").is_file());
    assert!(!root.join("attachments/assets/program.png").exists());
    assert!(!root.join("attachments/assets/vector.svg").exists());
}

#[test]
fn oversized_attachment_is_excluded() {
    let (_t, root, source, config) = setup();
    let mut bytes = vec![b'a'; 10 * 1024 * 1024 + 1];
    bytes[0] = b'x';
    fs::write(source.join("large.txt"), bytes).unwrap();
    let out = import(&root, &source, &config, &[]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("10 MiB"));
}

#[test]
fn attachment_references_are_rewritten_to_portable_relative_links() {
    let (_t, root, source, config) = setup();
    fs::create_dir_all(source.join("assets")).unwrap();
    fs::write(
        source.join("assets/pixel.dat"),
        b"\x89PNG\r\n\x1a\nimage bytes",
    )
    .unwrap();
    fs::write(
        source.join("note.md"),
        "![pixel](assets/pixel.dat)\n\n![[assets/pixel.dat]]\n",
    )
    .unwrap();
    let out = import(&root, &source, &config, &["--apply"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let note = fs::read_to_string(root.join("reference/note.md")).unwrap();
    assert!(note.contains("../attachments/assets/pixel.png"));
    assert!(!note.contains("assets/pixel.dat"));
    assert!(String::from_utf8_lossy(&out.stdout).contains("Unresolved links: 0"));
}

#[test]
fn invalid_frontmatter_is_reported_and_excluded() {
    let (_t, root, source, config) = setup();
    fs::write(
        source.join("broken.md"),
        "---\ntitle: [unclosed\n---\nbody\n",
    )
    .unwrap();
    let out = import(&root, &source, &config, &["--apply"]);
    assert!(out.status.success());
    assert!(!root.join("reference/broken.md").exists());
    assert!(String::from_utf8_lossy(&out.stdout).contains("invalid YAML frontmatter"));
}

#[test]
fn project_note_without_state_is_excluded_instead_of_creating_invalid_project() {
    let (_t, root, source, config) = setup();
    fs::create_dir_all(source.join("projects/orbit/notes")).unwrap();
    fs::write(
        source.join("projects/orbit/notes/idea.md"),
        "---\nproject: orbit\ntype: project-note\n---\nIdea\n",
    )
    .unwrap();
    let out = import(&root, &source, &config, &["--apply"]);
    assert!(out.status.success());
    assert!(!root.join("projects/orbit/notes/idea.md").exists());
    assert!(!root.join("projects/orbit").exists());
    assert!(String::from_utf8_lossy(&out.stdout).contains("state.md"));
}

#[test]
fn wikilinks_to_future_schema_documents_remain_unresolved() {
    let (_t, root, source, config) = setup();
    fs::write(source.join("A.md"), "See [[Future note]] for details.\n").unwrap();
    fs::write(
        source.join("Future note.md"),
        "---\nschema_version: 2\ntype: reference\n---\nFuture content\n",
    )
    .unwrap();

    let out = import(&root, &source, &config, &["--apply"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let imported = fs::read_to_string(root.join("reference/a.md")).unwrap();
    assert!(imported.contains("[[Future note]]"));
    assert!(String::from_utf8_lossy(&out.stdout).contains("Unresolved links: 1"));
    assert!(!root.join("reference/future-note.md").exists());
}

#[test]
fn wikilinks_to_project_notes_without_state_remain_unresolved() {
    let (_t, root, source, config) = setup();
    fs::write(source.join("A.md"), "See [[idea]] for details.\n").unwrap();
    fs::create_dir_all(source.join("projects/orbit/notes")).unwrap();
    fs::write(
        source.join("projects/orbit/notes/idea.md"),
        "---\nproject: orbit\ntype: project-note\ntitle: Orbit idea\n---\nIdea\n",
    )
    .unwrap();

    let out = import(&root, &source, &config, &["--apply"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let imported = fs::read_to_string(root.join("reference/a.md")).unwrap();
    assert!(imported.contains("[[idea]]"));
    assert!(String::from_utf8_lossy(&out.stdout).contains("Unresolved links: 1"));
    assert!(!root.join("projects/orbit/notes/idea.md").exists());
}

#[test]
fn aggregate_attachment_growth_is_warning_only() {
    let (_t, root, source, config) = setup();
    fs::create_dir_all(root.join("attachments")).unwrap();
    let file = fs::File::create(root.join("attachments/sparse.txt")).unwrap();
    file.set_len(100 * 1024 * 1024 + 1).unwrap();
    fs::write(source.join("note.md"), "# Note\n").unwrap();
    let out = import(&root, &source, &config, &["--apply"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("exceeds 100 MiB"));
    assert!(root.join("reference/note.md").is_file());
}

#[cfg(unix)]
#[test]
fn escaping_destination_symlink_blocks_import() {
    use std::os::unix::fs::symlink;
    let (_t, root, source, config) = setup();
    fs::write(source.join("note.md"), "# Note\n").unwrap();
    let outside = root.parent().unwrap().join("outside-reference");
    fs::create_dir_all(&outside).unwrap();
    fs::remove_dir_all(root.join("reference")).unwrap();
    symlink(&outside, root.join("reference")).unwrap();
    let out = import(&root, &source, &config, &["--apply"]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("unsafe destination path"));
    assert!(fs::read_dir(&outside).unwrap().next().is_none());
}

#[cfg(unix)]
#[test]
fn escaping_source_symlink_is_never_followed() {
    use std::os::unix::fs::symlink;
    let (_t, root, source, config) = setup();
    let outside = source.parent().unwrap().join("outside-secret.md");
    fs::write(&outside, "# Outside\n").unwrap();
    symlink(&outside, source.join("escape.md")).unwrap();
    let out = import(&root, &source, &config, &["--apply"]);
    assert!(out.status.success());
    assert!(!root.join("reference/escape.md").exists());
    assert!(!root.join("reference/outside-secret.md").exists());
}

#[test]
fn import_recover_cli_reports_roll_forward_installation() {
    let (_t, root, _source, config) = setup();
    let stage_relative = Path::new(".engcrate/tmp/import-cli-recovery");
    let stage = root.join(stage_relative);
    fs::create_dir_all(&stage).unwrap();
    fs::write(stage.join("payload-000000"), b"recovered note").unwrap();

    let journal = serde_json::json!({
        "version": 2,
        "stage_dir": stage_relative.to_string_lossy(),
        "writes": [{
            "destination": "reference/recovered.md",
            "staged": "payload-000000",
            "size": 14,
            "sha256": "13aaf87d59638abdf3b865e43f855e5c9f3e3f789244e87a41c103c6d66bc52d"
        }],
        "installed": []
    });
    fs::write(
        stage.join("journal.json"),
        serde_json::to_vec(&journal).unwrap(),
    )
    .unwrap();

    let out = run(
        Path::new(env!("CARGO_BIN_EXE_engcrate")),
        &root,
        &config,
        &[
            "import",
            "recover",
            ".engcrate/tmp/import-cli-recovery/journal.json",
        ],
    );
    assert!(
        out.status.success(),
        "stdout: {}\\nstderr: {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout)
        .contains("Import recovery completed: 1 file(s) installed, 0 already matched"));
    assert_eq!(
        fs::read(root.join("reference/recovered.md")).unwrap(),
        b"recovered note"
    );
    assert!(!stage.exists());
}

#[test]
fn pending_import_recovery_blocks_writes_and_is_reported_by_diagnostics() {
    let (_t, root, _source, config) = setup();
    let stage_relative = Path::new(".engcrate/tmp/import-pending-visibility");
    let stage = root.join(stage_relative);
    fs::create_dir_all(&stage).unwrap();
    fs::write(stage.join("journal.json"), b"pending journal").unwrap();

    let export_destination = root.parent().unwrap().join("blocked-export");
    let export = run(
        Path::new(env!("CARGO_BIN_EXE_engcrate")),
        &root,
        &config,
        &["export", export_destination.to_str().unwrap()],
    );
    assert!(!export.status.success());
    assert!(String::from_utf8_lossy(&export.stderr).contains("export blocked"));

    let capture = run(
        Path::new(env!("CARGO_BIN_EXE_engcrate")),
        &root,
        &config,
        &["capture", "must not be written"],
    );
    assert!(!capture.status.success());
    assert!(String::from_utf8_lossy(&capture.stderr).contains("capture blocked"));
    assert!(!root.join("inbox").read_dir().unwrap().any(|entry| {
        entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .contains("must-not-be-written")
    }));

    let validation = run(
        Path::new(env!("CARGO_BIN_EXE_engcrate")),
        &root,
        &config,
        &["validate", "--json"],
    );
    assert!(!validation.status.success());
    assert!(
        String::from_utf8_lossy(&validation.stdout).contains("validation blocked"),
        "{}",
        String::from_utf8_lossy(&validation.stdout)
    );

    let doctor = run(
        Path::new(env!("CARGO_BIN_EXE_engcrate")),
        &root,
        &config,
        &["doctor", "--json"],
    );
    assert!(
        String::from_utf8_lossy(&doctor.stdout).contains("pending import recovery journal"),
        "{}",
        String::from_utf8_lossy(&doctor.stdout)
    );
}
