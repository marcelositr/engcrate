# Phase 2 report — complete CLI without search index

**Status: IMPLEMENTATION COMPLETE; LOCAL LINUX PROOF PENDING; NOT READY FOR FINAL AUDIT.**

Branch: `phase-2-cli-complete`. This report records the implementation baseline before the report-only commits. No GitHub Actions workflow was dispatched. The user must run the tests locally on Linux and provide the actual output before Phase 2 can be marked ready for Muçarelo's audit.

## Scope implemented

- Added `today`, `project status`, `note new`, expanded `doctor`, and `version`.
- Kept all reads file-based. `today` does not create or query an index.
- Added human output and stable `--json` envelopes for read and validation commands, including parseable error envelopes when resolution or reads fail.
- Expanded instance validation for path layout, names, document types, required schema fields, project identity, relative links, attachment placement, reserved paths and secret heuristics.
- Secret diagnostics include path, line and category only. Matched secret values are never printed.
- Added unit, golden, valid/invalid fixture and CLI E2E coverage, including traversal and symlink cases.
- Updated command documentation in English and Brazilian Portuguese.

## New command behavior

- `today [--json]`: reads all valid captures in `inbox/`, newest first (path is the deterministic tie-breaker), and valid projects under `projects/`. For this command, a project is active when its directory contains a regular, schema-valid `state.md` whose `project` field matches the directory slug. Projects moved to `archive/` are not included. No result cap is invented.
- `project status <slug> [--json]`: reads and presents the project's `state.md`; verifies project identity and schema; does not modify it.
- `note new <project> <slug>`: reads Markdown body from stdin or the configured `VISUAL`/`EDITOR`; the first non-empty body line becomes the title, the slug becomes the filename, and frontmatter is generated automatically. Existing notes are never overwritten.
- `doctor [--json]`: reports registry path/state/schema validity, registered entry health, stale paths and marker UUID mismatches; reports how the current invocation resolved its instance; checks the required root directories; provides causes and suggested corrections.
- `version [--json]`: reports product version, content format version and index schema version. The index schema version is JSON `null` because the product index belongs to Phase 3.

## Validation behavior

The validator checks:
- Draft 2020-12 frontmatter schema, required fields and official document types;
- expected document type for known locations and project field/location consistency;
- lowercase ASCII kebab-case document, project, archive and attachment names;
- approved content layout under `inbox/`, `projects/`, `reference/` and `archive/`;
- reserved internal paths and non-canonical Obsidian wikilinks;
- relative link containment and attachment links stored under `attachments/`;
- attachment directory/file names, symlink containment and broken/escaping symlinks;
- heuristic credential assignments, selected token prefixes and private-key markers.

Missing relative-link targets and possible secrets are warnings by default; `--strict` promotes warnings to errors. Validation diagnostics are sorted for deterministic human/JSON output. Secret values are suppressed.

### Attachment policy deliberately not invented

The Phase 0 specification requires an ADR before selecting attachment type allowlists and maximum-size defaults. Phase 2 therefore enforces storage under `attachments/`, portable names and symlink containment, but does **not** invent an extension allowlist or size cap. This remains an explicit pre-beta decision.

## Files created or changed

- `src/main.rs`: new commands, stable output and JSON errors, full doctor report, safe project path resolution.
- `src/lib.rs`: managed path/type validation, reserved path checks, attachment scan, symlink checks and redacted secret scanner.
- `tests/cli_e2e.rs`: integration coverage for new commands, human/JSON output, validation warnings/strict mode, stale/missing registry, missing project state, more than ten captures, traversal and hostile symlinks.
- `tests/golden.rs`: project-note golden output and project-note schema fixtures.
- `tests/golden/project-note.md`.
- `tests/fixtures/valid/project-note.md`.
- `tests/fixtures/invalid/project-note-missing-project.md`.
- `docs/en/commands.md`.
- `docs/pt-BR/comandos.md`.
- `docs/en/phase-2-report.md`.
- `docs/pt-BR/fase-2.md`.

`Cargo.toml` is unchanged. No new dependency was added. Existing `tempfile` remains a production dependency because configured-editor capture uses a temporary file; revisit its production/test split and the footprint of `jsonschema` before beta, as noted in the Phase 1 audit.

## Test inventory and actual status

The branch currently authors the following tests for a Linux run:

- 13 unit tests in `src/lib.rs`;
- 17 CLI E2E tests in `tests/cli_e2e.rs`;
- 4 golden/fixture tests in `tests/golden.rs`;
- expected total on Linux: **34 tests**.

**Actual Phase 2 test output: not yet available.** The implementation environment used for GitHub edits does not have `rustc`, `cargo` or `rustfmt`. The test count above is an inventory of authored tests, not a claim that they passed. No CI run was triggered. Windows/macOS remain deferred until one complete pre-beta matrix is explicitly requested.

## Local Linux test procedure

From a clean checkout of `phase-2-cli-complete`, using Rust 1.88 or newer:

```sh
cargo fmt --all
cargo fmt --all -- --check
cargo build --release
cargo install --path . --root target/phase-2-install --force
ENGCRATE_TEST_INSTALLED_BIN="$PWD/target/phase-2-install/bin/engcrate" cargo test --all-targets -- --nocapture
"$PWD/target/phase-2-install/bin/engcrate" --help
```

Then run the terminal-only acceptance flow in a disposable directory:

```sh
SMOKE_ROOT="$(mktemp -d)"
BIN="$PWD/target/phase-2-install/bin/engcrate"
"$BIN" init "$SMOKE_ROOT/instance"
cd "$SMOKE_ROOT/instance"
printf 'Fictitious capture for smoke test\n' | "$BIN" capture
"$BIN" project new orbit-ledger
printf 'Fictitious project note\nSecond line\n' | "$BIN" note new orbit-ledger smoke-note
"$BIN" today
"$BIN" project status orbit-ledger
"$BIN" doctor
"$BIN" version
"$BIN" validate
```

Do not commit or push local test artifacts. In particular, a locally generated `Cargo.lock` is not part of this branch unless separately approved.

## Acceptance checklist

- [x] `today` reads captures and project state from Markdown files without an index; the E2E test covers 12 captures.
- [x] `project status` reads the state file and the E2E test verifies it is unchanged.
- [x] `note new` creates project-note frontmatter, derives title from the first non-empty line and refuses overwrite.
- [x] `doctor` reports discovery source, registry state, stale/missing/corrupt entries and required instance directory problems, with suggested corrections.
- [x] `version` reports product, format and not-yet-created index schema versions.
- [x] Read/validation commands have documented human and stable JSON contracts, including error envelopes.
- [x] Validation covers schemas, required fields, type/location, names, relative links, attachments, reserved paths, traversal and symlink escape; secret values are suppressed.
- [x] Hostile-input tests are authored for traversal and external symlinks in content roots, project directories, project subdirectories and attachments.
- [x] English and pt-BR command documentation is updated.
- [ ] User-run Linux formatting, build, installation, all 34 tests and terminal smoke flow: **pending**.
- [ ] Muçarelo final audit of Phase 2: pending after Linux proof.
- [deferred] Windows/macOS validation: one complete three-platform matrix before beta, only by explicit owner request. No approval is implied by the deferral.

## Decisions and risks

- Active project interpretation for `today`: a direct child of `projects/` with a regular schema-valid `state.md` matching its directory slug. The separate `archive/` tree is excluded. This follows the approved instance layout and the rule that `state.md` is authoritative project state.
- `today` lists all captures in deterministic newest-first order; no undocumented result limit was introduced.
- No attachment allowlist or size threshold was chosen because Phase 0 explicitly requires an ADR first.
- Secret scanning is heuristic: false positives and missed formats are possible. It is a warning aid, not a secret-management system.
- The Markdown link parser handles the project's common inline and reference-style links, not all of CommonMark.
- Cross-platform execution is not proven. Paths use standard-library path APIs; backslash-based Markdown separators are rejected as non-portable; symlink behavior is tested on Linux and will be revisited in the single pre-beta matrix.
- No new dependency was introduced. Review the existing `tempfile` production dependency and the size/feature footprint of `jsonschema` before beta.
- The Fase 1 observation about dependency review remains non-blocking; no attempt was made to move `tempfile` or replace `jsonschema` during this scope.

## Explicitly out of scope

Search and FTS5 index, MCP, import/export, upgrade, embeddings, agent write access, custom sync, task management, telemetry and any unlisted feature. Phase 3 has not started.

Both GitHub Actions workflows remain manual-only (`workflow_dispatch`). No automatic trigger was reintroduced and no workflow was dispatched.
