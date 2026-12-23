# Phase 0 report

Status: implementation completed; awaiting Muçarelo audit. No product implementation is included.

## Deliverables
- Product, content-format, CLI, MCP and compatibility contracts, with a complete Portuguese equivalent.
- JSON Schemas for Markdown frontmatter and instance metadata.
- Invented fixtures covering capture, project state, decision, project note, map, runbook and postmortem.
- Six accepted ADRs and a threat model.
- Disposable Rust/SQLite FTS5 spike and GitHub Actions matrix for Linux, macOS and Windows.
- Portuguese overview and architecture-decision summary; canonical detailed docs are English.

## Spike procedure
From `fts5-spike/`: `cargo run`, then `cargo test`. The executable creates an in-memory FTS5 table, inserts fictitious Portuguese/English text, verifies that `cafe` matches `Café`, and verifies an English term. Workflow `.github/workflows/phase-0-fts5.yml` runs the same checks on ubuntu-latest, macos-latest and windows-latest and uploads per-platform test-output artifacts. Record actual run URLs, conclusion and artifact links here after CI completes; do not infer success from workflow creation.

## Validation status
The repository has not yet had schema/fixture validation or platform spike execution in a local environment. GitHub Actions evidence is pending. These are explicit acceptance gates, not claims of success.

## Acceptance checklist
- [x] Product scope, principles and non-goals documented.
- [x] Instance layout, eight content types and naming rules documented.
- [x] CLI 1.0 command surface documented.
- [x] Read-only stdio MCP contract and confinement requirements documented.
- [x] Product/format/index versioning and safe migration contract documented.
- [x] Security threat model and residual risks documented.
- [x] ADRs capture source-of-truth, search, MCP, Obsidian, versions and instance isolation.
- [x] Fictitious examples cover all eight content types.
- [x] Pre-beta name actions documented: crates.io reservation and manual .com.br check.
- [x] Spike and 3-OS CI workflow authored.
- [x] Validate schemas and fixtures with jsonschema + PyYAML in CI.
- [x] Linux FTS5 run passes.
- [x] macOS FTS5 run passes.
- [x] Windows FTS5 run passes.
- [x] CI artifacts linked as evidence.

## Decisions and rationale
- `rusqlite` + bundled SQLite selected only for the spike to avoid depending on host SQLite compile flags; production dependency remains unapproved.
- `unicode61 remove_diacritics 2` selected for the feasibility check because Portuguese accent-insensitive matching is a stated requirement.
- Exact attachment type/size limits and growth warning threshold remain open for an ADR before implementation; no arbitrary defaults were invented.

## Risks and exclusions
- The spike does not prove search ranking/recall@10, 10k-note latency, or production index lifecycle.
- Dependency license/maintenance must be rechecked before product adoption.
- Registry name reservation and manual .com.br domain verification remain pre-beta.
- No CLI, vault engine, MCP server, importer, exporter, task manager, AI integration, or product database code was written.
- No personal notes, customer data, secrets or real project content are present.

## Audit note
This report must be updated with actual CI run IDs, conclusions and artifact URLs before Phase 0 is marked accepted. PR must remain unmerged until explicit owner approval.

## CI execution log

- Runs 1 and 2 on the initial spike source failed at the formatting gate on all three operating systems. The captured logs showed rustfmt-only diffs; the FTS5 compile/runtime step was skipped, so these runs provide no evidence about FTS5 availability.
- The spike source was reformatted and the assertion retained in commit `4bbda68`. A fresh push-triggered matrix run is required before claiming platform support.
- Do not treat failed runs as product failures or hide them; the failure and corrective commit are retained in history.


## Final validation evidence

Successful full matrix: [GitHub Actions run #13](https://github.com/marcelositr/engcrate/actions/runs/51393045771), head `12a03ab30ad5a0fe26910b4b2ea916d37f53734c`. All three jobs completed successfully. The run validates the final schema/fixture/link set and executes the same FTS5 smoke and unit test on each OS. The only subsequent source change before the report was the repository .gitignore cleanup; it does not touch the spike, schemas, fixtures or validator.

Validator output on each platform:
```text
Validated 8 Markdown fixtures against schemas/document.schema.json
Validated instance metadata against schemas/instance.schema.json
Resolved 2 relative Markdown links inside the fixture root
```

FTS5 smoke output on Linux, macOS and Windows:
```text
SQLite FTS5 available: yes
Accent-insensitive Portuguese query: PASS
English full-text query: PASS
SQLite version: 3.46.0
```

The Rust test result on each platform was `1 passed; 0 failed`. Formatting check passed on all three platforms. The matrix used Rust stable and rusqlite 0.32.1 with bundled SQLite.

Artifacts (run #13):
- Linux: [fts5-evidence-ubuntu-latest](https://github.com/marcelositr/engcrate/actions/runs/51393045771/artifacts/17687472530)
- macOS: [fts5-evidence-macos-latest](https://github.com/marcelositr/engcrate/actions/runs/51393045771/artifacts/17686749214)
- Windows: [fts5-evidence-windows-latest](https://github.com/marcelositr/engcrate/actions/runs/51393045771/artifacts/17687988563)

Earlier failures remain in workflow history: initial runs exposed rustfmt differences, then fixture validation caught an incorrect relative link. Both were corrected and the full matrix subsequently passed. The successful run is not inferred from workflow configuration; the job conclusions and captured logs were inspected.
