# Engcrate

A local-first engineering second brain built on Markdown and Git. The Rust CLI captures, organizes, validates, reads and searches project knowledge; Phase 4 adds a local read-only MCP server over stdio; Phase 6 adds Markdown/Obsidian import and independent Markdown export. Obsidian is an optional viewer/editor. No telemetry, embedded AI, API keys, Engcrate-hosted remote service, automatic commits or task manager. MIT software license; notes belong to their author.

## Project status

**Phases 0 through 4 are approved and integrated in `main`.** Phase 4 was merged by PR #6 in merge commit `b1d59142af6af05c0a5d95c26ea6cd53d6b510b1`. The local read-only MCP server over stdio and its eight read-only tools are part of the current product.

**Current released stage: private Linux beta (Phase 5), version `0.2.0-beta.1`.** The repository remains private. Phase 6 implementation is on `phase-6-1.0` and is not integrated into `main` or included in the current beta. The `phase-6-1.0` baseline at commit `4ceb290` passed the owner-run Linux suite: 181 passed, 0 failed, 1 ignored. The final code/documentation audit is isolated in `audit/final-code-docs`, derived from that baseline; its additional code fixes still require local revalidation. The bilingual candidate documentation has been reviewed and corrected, while final owner acceptance remains open. It contains Markdown/Obsidian import and independent Markdown export; upgrade/migration tooling is intentionally not implemented because no newer content format exists. See the [Linux installation guide](docs/en/linux-install.md) for installation from the private Git repository or a local checkout. Linux is the only platform currently offered and validated. GitHub Actions CI is paused by Marcelo's explicit decision; no workflow may be dispatched without his explicit request.

### CLI commands

Commands available in `main`:

- `init`, `capture`
- `instance register`, `instance list`, `instance use`, `instance current`
- `project new`, `project status`
- `decision new`, `note new`
- `today`, `validate`, `doctor`, `version`

Phase 6 implementation on `phase-6-1.0`, with final audit fixes on `audit/final-code-docs` (neither branch is integrated into `main`; the audit branch awaits local revalidation and owner acceptance):

- `import <SOURCE> [--apply] [--json]` (dry-run by default)
- `import recover <JOURNAL>` (conservative rollback)
- `export <DESTINATION> [--apply] [--json]` (dry-run by default; never overwrites an existing non-empty destination)
- [Approved import design](docs/en/import-design.md)
- [Version compatibility and migration contract](docs/en/compatibility.md)
- [Phase 6 candidate report](docs/en/phase-6-report.md)

Phase 5 beta addition:

- `instance recover <PATH> [--label LABEL]`: explicitly recover an invalid local registry while preserving the original bytes in a backup.

Additional commands integrated from Phase 3:

- `search <query> [--project <slug>] [--type <type>] [--limit <1..100>] [--json]`
- `index rebuild [--json]`

Phase 4 MCP command:

- `mcp` (local read-only stdio server)

### CI and platform proof

GitHub Actions CI is **paused by Marcelo's explicit decision**. Workflows remain manual-only (`workflow_dispatch`); this branch does not authorize or trigger a workflow run.

Linux test evidence for Phase 6 is recorded in the [Phase 6 candidate report](docs/en/phase-6-report.md). These are owner-run local results, not CI results. No Windows or macOS validation is claimed. Cross-platform proof is deferred until after the owner has approved real-world Linux use and later decides to make the repository public; a complete matrix and platform binaries belong to that later release stage and require explicit authorization.

### Work scheduled for later phases

- Phase 5: private Linux beta preparation and real-world owner use.
- Phase 6: Markdown/Obsidian import and independent Markdown export are implemented. The final audit branch contains additional validation, filesystem-durability and documentation corrections; local revalidation and explicit release acceptance remain. Upgrade/migration is intentionally not implemented because no newer content format exists.

The product's longer-term platform scope remains Linux, macOS and Windows, but this is internal project intent, not a current support promise. Code must remain portable; no Unix-only assumptions are allowed. The cross-platform proof and binaries are deferred until after successful real-world Linux use and the later public-repository decision. See [ADR 0008](docs/en/adr/0008-linux-first-private-beta.md).

## Normative product decisions

- [The 24 approved product decisions](docs/en/decisions.md)
- [As 24 decisões aprovadas — português](docs/pt-BR/decisoes.md)
- [ADR 0010: attachment policy](docs/en/adr/0010-attachment-policy.md)

## Project policies

- [Contributing](CONTRIBUTING.md)
- [Code of Conduct](CODE_OF_CONDUCT.md)
- [Security](SECURITY.md)
- [Support](SUPPORT.md)

## Changelog and installation

- [Changelog](CHANGELOG.md)
- [Linux installation](docs/en/linux-install.md)
- [First use](docs/en/first-use.md)
- [Git workflow for an instance](docs/en/git-workflow.md)
- [Dependency review — English](docs/en/dependency-review.md)
- [Revisão de dependências — português](docs/pt-BR/revisao-dependencias.md)

## Reports and specifications

- [Phase 0 report — English](docs/en/phase-0-report.md)
- [Relatório da Fase 0 — português](docs/pt-BR/fase-0.md)
- [Phase 1 report — English](docs/en/phase-1-report.md)
- [Relatório da Fase 1 — português](docs/pt-BR/fase-1.md)
- [Phase 2 report — English](docs/en/phase-2-report.md)
- [Relatório da Fase 2 — português](docs/pt-BR/fase-2.md)
- [Phase 3 report — English](docs/en/phase-3-report.md)
- [Relatório da Fase 3 — português](docs/pt-BR/fase-3.md)
- [Phase 4 report — English](docs/en/phase-4-report.md)
- [Phase 5 private Linux beta report — English](docs/en/phase-5-report.md)
- [Relatório da Fase 4 — português](docs/pt-BR/fase-4.md)
- [Relatório da Fase 5 — português](docs/pt-BR/fase-5.md)
- [Phase 6 candidate report — English](docs/en/phase-6-report.md)
- [Relatório candidato da Fase 6 — português](docs/pt-BR/fase-6.md)
- [English specification](docs/en/specification.md)
- [Portuguese overview](docs/pt-BR/README.md)
- [CLI command contract — English](docs/en/commands.md)
- [Comandos implementados — pt-BR](docs/pt-BR/comandos.md)
- [ADR 0007: bundled rusqlite dependency](docs/en/adr/0007-rusqlite-bundled.md)
- [ADR 0008: Linux-first private beta](docs/en/adr/0008-linux-first-private-beta.md)
- [ADR 0009: corrupt registry recovery (accepted)](docs/en/adr/0009-corrupt-registry-recovery.md)
- [ADR 0011: 1.0 candidate dependency refresh](docs/en/adr/0011-dependency-refresh-1.0.md)
- [MCP server contract — English](docs/en/mcp.md)
- [Contrato do servidor MCP — pt-BR](docs/pt-BR/mcp.md)

Prerequisites for any future public distribution: reserve `engcrate` on crates.io (owner check found sparse-index HTTP 404); manually verify `engcrate.com.br` (Registro.br RDAP automated request returned 403). `engcrate.com` RDAP returned 404. These checks are not part of the current private Linux beta.

MIT. See LICENSE.
