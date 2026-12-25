# Phase 2 report — complete CLI and validation

**Status: APPROVED BY MUÇARELO; LOCAL LINUX TEST SUITE PASSED; PHASE 2 CLOSED.** Integrated into `main` by PR #4, merge commit `534d2e8c0cb8f7680c14a6c12c0f207957ccdf53`.

Implementation branch: `fix/phase-2-write-confinement-final`  
Audited correction commit: `c8b13e7` — `Fix Phase 2 portability checks and tests`  
Recorded: 2026-12-23

This report replaces the earlier pre-verification draft. Its test counts are actual results supplied from the user's Linux environment, not an inventory of authored tests.

## Deliverables

### CLI commands

Phase 2 completed the remaining CLI commands without introducing a product search index:

- `today [--json]`: reads captures and active project state directly from Markdown files. Captures are sorted newest first; the command does not create or query an index.
- `project status <slug> [--json]`: reads the project's `state.md`, verifies the project record and leaves the file unchanged.
- `note new <project> <slug>`: reads Markdown from stdin or the configured editor, derives the title from the first non-empty line, creates frontmatter and does not overwrite an existing note.
- `doctor [--json]`: reports instance resolution, registry status, stale or invalid entries, required-directory problems and suggested corrections.
- `version [--json]`: reports product and content-format versions. The index schema version remains JSON `null` until the Phase 3 index exists.

Existing Phase 1 commands remain available: `init`, `capture`, `instance register/list/use/current`, `project new`, `decision new` and `validate`.

### Output and validation

- Human-readable output and stable `--json` contracts are documented for read and validation commands, including parseable error envelopes and actionable diagnostics.
- Validation covers schema and required fields, document type/location consistency, project identity, stable lowercase kebab-case paths, relative-link containment, reserved paths, attachment placement/names, traversal and symlink escapes.
- Secret scanning is heuristic. Diagnostics include path, line and category only; matched values are never printed.
- Missing relative-link targets and possible secrets are warnings by default; `--strict` promotes warnings to errors.

### Write confinement and symlink handling

The correction branch hardened every Phase 2 write path covered by the managed-directory contract:

- `capture` validates `inbox/` before writing.
- `project new` validates `projects/`, builds the complete project in a temporary staging directory inside that root, then publishes it with a same-filesystem rename to avoid exposing a partially created project.
- `decision new` validates both the project directory and its `decisions/` directory.
- `note new` validates the project directory and `notes/` directory before writing.
- Pre-existing symlinks in managed write paths are rejected; tests verify that the external target directories receive no files.

The Windows absolute-path classification was also corrected: drive-letter and UNC paths are identified before the general backslash-separator rejection, so the diagnostic correctly classifies these paths on Linux.

These checks protect against pre-existing symlinks and path escapes. They do **not** eliminate every time-of-check/time-of-use race if another process replaces a directory between validation and the write. Fully eliminating that race would require a stronger handle-relative filesystem strategy and remains a known limitation.

## Local Linux evidence

The user ran the final local test suite on Linux. The exact `cargo test --all-targets -- --nocapture` result was:

| Test group | Passed | Failed |
|---|---:|---:|
| Unit tests | 13 | 0 |
| CLI end-to-end tests | 14 | 0 |
| Golden and fixture tests | 4 | 0 |
| Write-confinement symlink test | 1 | 0 |
| **Total** | **32** | **0** |

Additional recorded checks:

- `cargo test --test write_confinement -- --nocapture`: 1 passed, 0 failed.
- `cargo fmt --all -- --check`: passed on the final local tree.
- `git diff --check` and the staged diff check: passed.
- `cargo build --release`: passed earlier in the local validation cycle. It was not rerun after the final localized Windows-path classification and test-fixture corrections; the final tree was compiled and exercised by the complete test run.

No installed-binary smoke test or installation proof is claimed in this report. No CI workflow was run.

## Decisions

- `today` treats a project as active when it has a regular, valid `state.md` under `projects/<slug>/`; archived projects are excluded. Captures are read directly from files and no undocumented result cap is added.
- Project notes use automatic frontmatter and title derivation; an existing note is never overwritten.
- No attachment extension allowlist or maximum size was invented. The Phase 0 contract requires an ADR before those defaults are chosen; this remains undefined and outside the current private Linux beta; an ADR is required before implementing attachment support in a later phase.
- No new runtime dependency was added in Phase 2. `Cargo.lock` is committed to record the resolved dependency graph; `Cargo.toml` is unchanged.
- The `tempfile` production use and `jsonschema` footprint were reviewed during Phase 5; see [the dependency review](dependency-review.md).

## Risks and deferred proof

- The secret scanner is heuristic and may produce false positives or miss unsupported secret formats. It is not a secret-management system.
- The Markdown link parser supports the project's common inline and reference-style forms, not the entire CommonMark grammar.
- The write-confinement checks close the pre-existing symlink paths covered by the tests, but a residual TOCTOU race remains as described above.
- The symlink-specific write-confinement test uses Unix filesystem behavior. Local proof is Linux-only.
- Windows and macOS validation was initially scheduled before beta, then superseded by ADR 0008: proof is deferred until after the owner approves real-world Linux use and later decides to make the repository public. The current approval is not cross-platform approval.

## Explicitly out of scope

Search, the product FTS5 index and `index rebuild` (Phase 3); MCP (Phase 4); import/export; upgrade; embeddings; agent write access; custom synchronization; task management; telemetry; and any feature not listed in the approved Phase 2 scope.

## CI and phase boundary

GitHub Actions CI remains paused by Marcelo's decision. The repository workflows are manual-only (`workflow_dispatch`); no workflow was dispatched for this work or its integration.

**At Phase 2 closure, Phase 3 had not started and required Marcelo's separate explicit authorization. Phase 3 subsequently proceeded under that separate authorization and was merged through PR #5.**

## Superseding platform decision (2026-12-24)

This historical report records the platform schedule that applied when the phase was completed. ADR 0008 supersedes that schedule: the current private beta is Linux-only. Windows and macOS remain internal long-term product targets, and portability requirements remain mandatory, but no current or imminent support is promised to users. Cross-platform proof and binaries are deferred until the owner approves real-world Linux use and later decides to make the repository public. A complete matrix requires explicit owner authorization.
