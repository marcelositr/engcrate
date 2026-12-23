# Phase 0 report

Status: implementation completed; awaiting Muçarelo audit. No product implementation is included.

## Deliverables
- Product, content-format, CLI, MCP and compatibility contracts.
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
- [ ] Validate schemas and fixtures with a real validator.
- [ ] Linux FTS5 run passes.
- [ ] macOS FTS5 run passes.
- [ ] Windows FTS5 run passes.
- [ ] CI artifacts linked as evidence.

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
