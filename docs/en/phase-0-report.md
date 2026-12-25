# Phase 0 report

Status: approved in Muçarelo's audit and integrated into main. PR #1 was merged with a merge commit on 2026-12-23: 5eeda7e90ab9d2bdd2605f3539cccdf96ce7cbed. The updated schemas, registry fixture, validator and disposable FTS5 spike passed the complete Linux/macOS/Windows matrix in run #23. The spike remains in fts5-spike/ as explicitly disposable feasibility evidence; it is not product code and is not reused by the Phase 1 core.

## Deliverables
- Product, content-format, CLI, MCP and compatibility contracts.
- JSON Schemas for Markdown frontmatter, instance marker and machine-local instance registry.
- Fictitious fixtures covering all eight document types plus a multi-instance registry example.
- Six ADRs and a threat model.
- Disposable Rust/SQLite FTS5 spike and GitHub Actions matrix for Linux, macOS and Windows.
- CI validator for schemas, frontmatter, fixture coverage, registry consistency and relative Markdown links.
- Portuguese overview and specification summary at the Phase 0 baseline. The full normative translation had not yet been completed at that time; the historical list and its Phase 5 completion status are recorded below.

## Closed product decisions recorded in this revision

### Capture
Capture is an unclassified, under-one-minute flow. The user types only the note body. The CLI generates the complete frontmatter: `schema_version: 1`, `type: capture`, UUID, UTC RFC3339 creation/update timestamps and title derived from the first non-empty body line. The body is preserved and the generated file is saved under `inbox/` with a stable kebab-case filename. The flow must not ask for type, project, collection, tags, title or dates.

### Instance metadata and selection
Each root contains `.engcrate/instance.json`; the marker's location defines the root and the marker carries UUID identity without an absolute path. The machine-local registry lives outside the vault and Git. Platform paths, registry schema, instance registration/list/use/current commands, and deterministic discovery precedence are normative in `docs/en/specification.md` and `docs/en/commands.md`. The schema and fictitious registry fixture are validated by the Phase 0 validator.

## Portuguese documentation coverage at Phase 0
The following Portuguese documents were available at the Phase 0 baseline: `docs/pt-BR/README.md`, `especificacao.md`, `decisoes.md` and `fase-0.md`. They provide an overview and a specification summary, not a full translation. These normative documents were English-only at the Phase 0 baseline and were the translation worklist for later phases:
- `docs/en/format.md`
- `docs/en/commands.md`
- `docs/en/mcp-contract.md`
- `docs/en/compatibility.md`
- `docs/en/threat-model.md`
- `docs/en/adr/0001-*.md` through `0006-*.md`
- `docs/en/phase-0-report.md`

This list records the historical Phase 0 gap. The listed normative documents were translated during Phase 5; the current translation inventory is maintained in the Portuguese documentation index; the technical EN/PT-BR cross-review was completed during Phase 5 and is recorded in the Phase 5 report. Do not use this historical paragraph to describe the current documentation state.

## Spike and validation procedure
From `fts5-spike/`: `cargo run`, then `cargo test`. The executable creates an in-memory FTS5 table, inserts fictitious Portuguese/English text, verifies that `cafe` matches `Café`, and verifies an English term. Workflow `.github/workflows/phase-0-fts5.yml` runs on ubuntu-latest, macos-latest and windows-latest and uploads per-platform test-output artifacts.

## Latest validation evidence
Successful full matrix: [GitHub Actions run #23](https://github.com/marcelositr/engcrate/actions/runs/51395675021), head `e1254b2e166333c4f82a8f12470cdadbc4a86b0c`. All three jobs completed successfully.

Validator output on all three platforms:
```text
Validated 8 Markdown fixtures against schemas/document.schema.json
Validated instance metadata against schemas/instance.schema.json
Validated local instance registry against schemas/registry.schema.json
Resolved 2 relative Markdown links inside the fixture root
```

FTS5 smoke output on Linux, macOS and Windows:
```text
SQLite FTS5 available: yes
Accent-insensitive Portuguese query: PASS
English full-text query: PASS
SQLite version: 3.46.0
```

Rust unit test on each platform: `1 passed; 0 failed`. Rust formatting passed. The run validates the new registry schema, multi-instance fixture and validator checks as well as the existing spike. It ran on commit `e1254b2`; subsequent commits in this branch update documentation only.

Artifacts:
- Linux: [fts5-evidence-ubuntu-latest](https://github.com/marcelositr/engcrate/actions/runs/51395675021/artifacts/17687904464)
- macOS: [fts5-evidence-macos-latest](https://github.com/marcelositr/engcrate/actions/runs/51395675021/artifacts/17688602318)
- Windows: [fts5-evidence-windows-latest](https://github.com/marcelositr/engcrate/actions/runs/51395675021/artifacts/17688453406)

Earlier successful matrix: [run #13](https://github.com/marcelositr/engcrate/actions/runs/51393045771). Earlier failures remain in workflow history: initial runs exposed rustfmt differences; later fixture validation caught an incorrect relative link. Both were corrected before run #13 and the updated run #23 passed.

## Acceptance checklist
- [x] Product scope, principles and non-goals documented.
- [x] Automatic zero-classification capture behavior specified.
- [x] Instance marker location and identity specified.
- [x] Machine-local registry location and schema specified.
- [x] Active-instance precedence and multi-instance selection commands specified.
- [x] Security threat model and residual risks documented.
- [x] Fictitious examples cover all eight document types.
- [x] Registry schema, fixture and validator pass fresh Linux/macOS/Windows CI.
- [x] FTS5 spike passes Linux/macOS/Windows CI.
- [x] At the Phase 0 baseline, Portuguese translation of the normative docs listed above was still pending. Translation was completed during Phase 5; technical cross-review was completed during Phase 5 and is recorded in the Phase 5 report.
- [ ] Crates.io name reservation and manual .com.br check remain prerequisites for any future public distribution; they are not requirements for the current private Linux beta.

## Decisions and rationale
- `rusqlite` + bundled SQLite selected only for the spike; production dependency remains unapproved.
- `unicode61 remove_diacritics 2` selected for the feasibility check because Portuguese accent-insensitive matching is required.
- Exact attachment type/size limits and growth warning threshold remain open for an ADR before implementation; no arbitrary defaults were invented.

## Risks and exclusions
- The spike does not prove search ranking/recall@10, 10k-note latency, or production index lifecycle.
- Dependency license/maintenance must be rechecked before product adoption.
- Registry name reservation and manual .com.br domain verification remain future public-distribution prerequisites, outside the current private Linux beta.
- No CLI, vault engine, MCP server, importer, exporter, task manager, AI integration, or product database code was written.
- No personal notes, customer data, secrets or real project content are present.
- The FTS5 spike remains explicitly disposable after the approved feasibility check. It must not be treated as product code or pulled into the core; removal can be handled as isolated cleanup.

## CI execution history
The workflow warning about `actions/upload-artifact@v5` was corrected to `@v6`. The updated workflow was exercised by run #23; the three platform jobs completed successfully.

## Subsequent decisions

This report preserves the historical Phase 0 state. Later decisions about dependencies, MCP and the Linux beta supersede historical descriptions where they conflict. ADR 0008 defines the current sequence: private Linux beta first, owner-approved real-world use, then a separate future decision about making the repository public and performing cross-platform validation.
