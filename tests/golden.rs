use engcrate::render_document;
use serde_json::json;

#[test]
fn capture_golden_output_is_stable() {
    let metadata = json!({
        "schema_version": 1,
        "type": "capture",
        "title": "First capture",
        "created_at": "2026-01-01T00:00:00Z",
        "updated_at": "2026-01-01T00:00:00Z"
    });
    let rendered = render_document(&metadata, "First capture\nBody line.\n").unwrap();
    assert_eq!(rendered, include_str!("golden/capture.md"));
}

#[test]
fn project_state_golden_output_is_stable() {
    let metadata = json!({
        "schema_version": 1,
        "type": "project-state",
        "title": "Orbit Ledger",
        "project": "orbit-ledger",
        "created_at": "2026-01-01T00:00:00Z",
        "updated_at": "2026-01-01T00:00:00Z"
    });
    let body = "# Orbit Ledger\n\n## Current status\nIn progress.\n\n## Next step\nRun the integration test.\n";
    let rendered = render_document(&metadata, body).unwrap();
    assert_eq!(rendered, include_str!("golden/project-state.md"));
}

#[test]
fn valid_and_invalid_fixtures_are_checked_against_the_phase_zero_schema() {
    use engcrate::{parse_frontmatter, validate_document};
    use std::path::Path;

    let valid = include_str!("fixtures/valid/capture.md");
    let parsed = parse_frontmatter(valid, Path::new("valid/capture.md")).unwrap();
    assert!(validate_document(&parsed, Path::new("valid/capture.md")).is_empty());

    let invalid = include_str!("fixtures/invalid/bad-frontmatter.md");
    let parsed = parse_frontmatter(invalid, Path::new("invalid/bad-frontmatter.md")).unwrap();
    assert!(!validate_document(&parsed, Path::new("invalid/bad-frontmatter.md")).is_empty());
}
