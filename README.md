# Engcrate

A local-first engineering second brain built on Markdown and Git. The Rust CLI captures, organizes, validates and reads project knowledge; a local read-only MCP server over stdio is planned for a later phase. Obsidian is an optional viewer/editor. No telemetry, embedded AI, API keys, remote service, automatic commits or task manager. MIT software license; notes belong to their author.

## Project status

**Phases 0, 1 and 2 are approved.** The repository contains the specification and schemas, the instance template and Rust core, and the complete Phase 2 CLI implementation. The Phase 2 implementation was audited and locally verified on Linux: **32 tests passed**.

### Available CLI commands

- `init`, `capture`
- `instance register`, `instance list`, `instance use`, `instance current`
- `project new`, `project status`
- `decision new`, `note new`
- `today`, `validate`, `doctor`, `version`

Read and validation commands provide human output and documented stable JSON output. `today` reads Markdown files directly; no product search index is present.

### CI and platform proof

GitHub Actions CI is **paused by Marcelo's explicit decision**. Workflows remain manual-only (`workflow_dispatch`); this integration does not authorize or trigger a workflow run.

Linux has local test evidence for Phase 2. Windows and macOS proof is **deferred until before the beta**, when one complete cross-platform matrix can be run by explicit authorization. Phase 2 approval does not imply Windows or macOS validation.

### Work still scheduled for later phases

- Phase 3: full-text search and rebuildable SQLite FTS5 product index.
- Phase 4: local read-only MCP server over stdio.
- Later phases: import/export, upgrade and other explicitly scheduled work.

**Phase 3 has not started and is not authorized by this status update.**

## Reports and specifications

- [Phase 0 report](docs/en/phase-0-report.md)
- [Phase 2 report — English](docs/en/phase-2-report.md)
- [Relatório da Fase 2 — português](docs/pt-BR/fase-2.md)
- [English specification](docs/en/specification.md)
- [Portuguese overview](docs/pt-BR/README.md)
- [CLI command contract — English](docs/en/commands.md)
- [Comandos implementados — pt-BR](docs/pt-BR/comandos.md)

Pre-beta name actions: reserve `engcrate` on crates.io (owner check found sparse-index HTTP 404); manually verify `engcrate.com.br` (Registro.br RDAP automated request returned 403). `engcrate.com` RDAP returned 404. These do not change the current phase status.

MIT. See LICENSE.
