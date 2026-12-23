# Engcrate

A local-first engineering second brain built on Markdown and Git. The Rust CLI captures, organizes, validates, reads and searches project knowledge; a local read-only MCP server over stdio is planned for a later phase. Obsidian is an optional viewer/editor. No telemetry, embedded AI, API keys, remote service, automatic commits or task manager. MIT software license; notes belong to their author.

## Project status

**Phases 0, 1 and 2 are approved and integrated in `main`.** The specification and schemas, instance template, Rust core and complete Phase 2 CLI are approved.

**Phase 3 implementation and reported local Linux validation are complete on `phase-3-search`, commit `5854672`. It is awaiting independent audit and Marcelo's approval; it is not integrated into `main`.** This branch adds the derived SQLite FTS5 index and the `search` / `index rebuild` commands. Markdown remains the only source of truth; the index is disposable and lives at `.engcrate/index.sqlite`.

### CLI commands

Phase 1 and 2 commands available in `main`:

- `init`, `capture`
- `instance register`, `instance list`, `instance use`, `instance current`
- `project new`, `project status`
- `decision new`, `note new`
- `today`, `validate`, `doctor`, `version`

Additional commands under Phase 3 implementation on the current branch:

- `search <query> [--project <slug>] [--type <type>] [--limit <1..100>] [--json]`
- `index rebuild [--json]`

### CI and platform proof

GitHub Actions CI is **paused by Marcelo's explicit decision**. Workflows remain manual-only (`workflow_dispatch`); this branch does not authorize or trigger a workflow run.

Phase 2 has local Linux evidence: 32 tests passed. Phase 3 local Linux evidence is recorded in the Phase 3 reports: 45 non-ignored tests passed, recall@10 was 18/18, and the latest 10,000-note Release benchmark measured p50 202.94 ms / p95 218.33 ms across nine CLI invocations. These are local measurements, not CI results. Windows and macOS proof for the production SQLite binding is deferred until before the beta, when one complete cross-platform matrix can be run by explicit authorization. Approval of earlier phases does not imply cross-platform validation of the new SQLite binding.

### Work scheduled for later phases

- Phase 4: local read-only MCP server over stdio.
- Later phases: import/export, upgrade and other explicitly scheduled work.

**Phase 4 has not started and requires Marcelo's separate explicit authorization.**

## Reports and specifications

- [Phase 0 report](docs/en/phase-0-report.md)
- [Phase 2 report — English](docs/en/phase-2-report.md)
- [Relatório da Fase 2 — português](docs/pt-BR/fase-2.md)
- [Phase 3 report — English](docs/en/phase-3-report.md)
- [Relatório da Fase 3 — português](docs/pt-BR/fase-3.md)
- [English specification](docs/en/specification.md)
- [Portuguese overview](docs/pt-BR/README.md)
- [CLI command contract — English](docs/en/commands.md)
- [Comandos implementados — pt-BR](docs/pt-BR/comandos.md)
- [ADR 0007: bundled rusqlite dependency](docs/en/adr/0007-rusqlite-bundled.md)

Pre-beta name actions: reserve `engcrate` on crates.io (owner check found sparse-index HTTP 404); manually verify `engcrate.com.br` (Registro.br RDAP automated request returned 403). `engcrate.com` RDAP returned 404.

MIT. See LICENSE.
