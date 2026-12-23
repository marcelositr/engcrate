# Phase 0 report

Status: Phase 0 specification and disposable feasibility spike are prepared for audit. The latest capture/instance-registry contract changes require a fresh CI run. PR remains unmerged; no product implementation is included.

## Deliverables
- Product, content-format, CLI, MCP and compatibility contracts.
- JSON Schemas for Markdown frontmatter, instance marker and machine-local instance registry.
- Fictitious fixtures covering all eight document types plus a multi-instance registry example.
- Six ADRs and a threat model.
- Disposable Rust/SQLite FTS5 spike and GitHub Actions matrix for Linux, macOS and Windows.
- CI validator for schemas, frontmatter, fixture coverage, registry consistency and relative Markdown links.
- Portuguese overview and specification summary. The Portuguese documentation is not a complete translation of every normative document; see the explicit pre-beta translation list below.

## Closed product decisions recorded in this revision

### Capture
Capture is an unclassified, under-one-minute flow. The user types only the note body. The CLI generates the complete frontmatter: `schema_version: 1`, `type: capture`, UUID, UTC RFC3339 creation/update timestamps and title derived from the first non-empty body line. The body is preserved and the generated file is saved under `inbox/` with a stable kebab-case filename. The flow must not ask for type, project, collection, tags, title or dates.

### Instance metadata and selection
Each root contains `.engcrate/instance.json`; the marker's location defines the root and the marker carries UUID identity without an absolute path. The machine-local registry lives outside the vault and Git. Platform paths, registry schema, instance registration/list/use/current commands, and deterministic discovery precedence are normative in `docs/en/specification.md` and `docs/en/commands.md`. The schema and fictitious registry fixture are validated by the Phase 0 validator.

## Portuguese documentation coverage
The following Portuguese documents are available: `docs/pt-BR/README.md`, `especificacao.md`, `decisoes.md` and `fase-0.md`. They provide an overview and a specification summary, not a full translation. These normative documents remain English-only and must be translated and reviewed before beta:
- `docs/en/format.md`
- `docs/en/commands.md`
- `docs/en/mcp-contract.md`
- `docs/en/compatibility.md`
- `docs/en/threat-model.md`
- `docs/en/adr/0001-*.md` through `0006-*.md`
- `docs/en/phase-0-report.md`

Do not describe the Portuguese material as equivalent or complete until that work is finished and reviewed.

## Spike procedure
From `fts5-spike/`: `cargo run`, then `cargo test`. The executable creates an in-memory FTS5 table, inserts fictitious Portuguese/English text, verifies that `cafe` matches `Café`, and verifies an English term. Workflow `.github/workflows/phase-0-fts5.yml` runs on ubuntu-latest, macos-latest and windows-latest and uploads per-platform test-output artifacts.

## Validation evidence before the latest contract revision
Successful full matrix: [GitHub Actions run #13](https://github.com/marcelositr/engcrate/actions/runs/51393045771), head `12a03ab30ad5a0fe26910b4b2ea916d37f53734c`. All three jobs completed successfully for the schema/fixture/link set and FTS5 spike that existed at that commit.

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

Rust test result on each platform was `1 passed; 0 failed`. Formatting check passed on all three platforms. Artifacts:
- Linux: [fts5-evidence-ubuntu-latest](https://github.com/marcelositr/engcrate/actions/runs/51393045771/artifacts/17687472530)
- macOS: [fts5-evidence-macos-latest](https://github.com/marcelositr/engcrate/actions/runs/51393045771/artifacts/17686749214)
- Windows: [fts5-evidence-windows-latest](https://github.com/marcelositr/engcrate/actions/runs/51393045771/artifacts/17687988563)

These results predate the new registry schema and validator checks. They do not validate the latest revision. A fresh full matrix is required before claiming the updated Phase 0 contract passes CI.

## Acceptance checklist
- [x] Product scope, principles and non-goals documented.
- [x] Automatic zero-classification capture behavior specified.
- [x] Instance marker location and identity specified.
- [x] Machine-local registry location and schema specified.
- [x] Active-instance precedence and multi-instance selection commands specified.
- [x] Security threat model and residual risks documented.
- [x] Fictitious examples cover all eight document types.
- [x] Existing FTS5 spike passed Linux/macOS/Windows at run #13.
- [ ] Latest registry schema, fixture and validator changes pass fresh three-platform CI.
- [ ] Portuguese translation of all normative docs listed above completed and reviewed.
- [ ] Crates.io name reservation and manual .com.br check completed before beta.

## Decisions and rationale
- `rusqlite` + bundled SQLite selected only for the spike; production dependency remains unapproved.
- `unicode61 remove_diacritics 2` selected for the feasibility check because Portuguese accent-insensitive matching is required.
- Exact attachment type/size limits and growth warning threshold remain open for an ADR before implementation; no arbitrary defaults were invented.

## Risks and exclusions
- The spike does not prove search ranking/recall@10, 10k-note latency, or production index lifecycle.
- Dependency license/maintenance must be rechecked before product adoption.
- Registry name reservation and manual .com.br domain verification remain pre-beta.
- No CLI, vault engine, MCP server, importer, exporter, task manager, AI integration, or product database code was written.
- No personal notes, customer data, secrets or real project content are present.
- The FTS5 spike is disposable and must be removed only after feasibility acceptance and explicit authorization.

## CI execution history
Earlier failures remain in workflow history: initial runs exposed rustfmt differences; later fixture validation caught an incorrect relative link. Both were corrected before run #13 passed. The workflow warning about `upload-artifact@v5` was corrected to `@v6` in a separate commit; its new run must also be inspected before considering the warning resolved.
