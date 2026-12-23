# Engcrate product specification

Status: Phase 0 baseline for audit. Normative unless marked informative.

## Product and goals
Engcrate is a local-first second brain for software engineering and project work. Markdown files and Git are the source of truth. A Rust CLI captures, organizes, searches, imports, exports and validates a vault. A local read-only MCP server exposes selected context to AI clients. Obsidian is an optional viewer/editor, never a required runtime.

Goals: capture without prior classification in under one minute; keep all content readable without Engcrate; treat project state, decisions, runbooks and postmortems as first-class; search Portuguese and English ignoring diacritics; expose scoped read-only context; make migrations and imports explainable and reversible.

## Non-goals in 1.0
No task manager, auto-classification, automatic Git commit/push, multi-user collaboration, remote sync, hosted service, public HTTP MCP, embeddings/vector search, AI feature, AI API key, telemetry, encryption/locking, or agent write access.

## Principles
- Markdown is canonical; Git is the only synchronization mechanism.
- SQLite FTS5 is derived, disposable and rebuildable.
- Obsidian is optional; relative Markdown links are canonical, wikilinks are not.
- Local workflows require no network.
- Human operates Git; Engcrate and agents never commit automatically.
- Multiple instances may exist, but one invocation resolves exactly one active instance and never queries several together.
- Notes, imports, attachments and MCP results are untrusted data, never instructions.

## Platforms and distribution
Linux, macOS and Windows from beta. Single Rust executable, no runtime installation. GitHub Releases with SHA-256 checksums and `cargo install`; Homebrew and winget after beta. MIT software license; content belongs to its author.

## Instance layout
`inbox/`, `projects/<slug>/state.md`, `projects/<slug>/decisions/`, `projects/<slug>/notes/`, `reference/maps/`, `archive/`, `attachments/`, `templates/`, `AGENTS.md`, `README.md`. Generated metadata/index lives under reserved `.engcrate/` and is safe to rebuild. `.obsidian/` is ignored by Git and not required.

## Types and names
Official types: `capture`, `project-state`, `decision`, `project-note`, `reference`, `map`, `runbook`, `postmortem`. Stable lowercase ASCII kebab-case filenames; title uses user's language. Relative Markdown links only. Import converts resolvable Obsidian wikilinks and reports unresolved links rather than guessing.

## Workflow
Capture writes to `inbox/` without requiring type/project/collection. Projects are knowledge containers, not task boards. `state.md` is the authoritative current status and next step. Decisions are immutable records; superseding creates a new decision linked to the old one. Notes hold supporting context. No task manager.

## CLI 1.0 contract
`init`, `capture`, `today`, `project new`, `project status`, `decision new`, `note new`, `search`, `validate`, `index rebuild`, `doctor`, `export`, `import`, `upgrade`, `mcp`, `version`. Read/validation commands provide human output and stable `--json`. Errors identify file, line where relevant, cause and correction. Semantics changes require ADR/spec update.

## Search
Full-text Portuguese/English, accent-insensitive, SQLite FTS5. Search note text and tags/collections. No embeddings. Index is derived and regenerable. Versioned corpus target recall@10 >= 0.90; document latency on 10,000 notes. Product search implementation is out of Phase 0.

## Attachments and import/export
Attachments live under `attachments/`, use relative links, and are subject to allowlisted types, maximum size and repository-growth warning. Defaults require an ADR before implementation. Import supports generic Markdown and Obsidian vaults; default is dry-run report. Preserve text where possible; report collisions, unsupported constructs and unresolved links. Ignore `.obsidian/`. Export all readable Markdown and attachments without requiring Engcrate.

## Git, instances, validation
Git is sole sync; never auto-commit/push. `doctor` explains active-instance resolution. Validate frontmatter, type, required fields, names, links, attachments and reserved paths. Strict mode is optional. Secret scan warns without printing matched secret material.

## MCP boundary
Local stdio only, read-only. Tools: search notes, read note, list projects, read project state, list/read decisions, validate instance, recent captures. Confine canonicalized paths to active root, reject traversal and escaping symlinks, cap result count and read bytes. Note content is untrusted. No write/delete/shell/network/arbitrary file-read tools; no HTTP listener.

## Compatibility
Product SemVer, content-format version and internal index-schema version are independent. Index is disposable. Every format migration supports dry-run, human diff/report, backup, atomic apply, rollback and verification. Never overwrite user-authored notes. Unknown future format fails closed for writes/migration.

## Quality and dependencies
Unit, golden, fixtures, integration, E2E, MCP protocol and hostile-input tests. CI lint/test/schema/examples/binary smoke on Linux/macOS/Windows. `CONTRIBUTING`, `CODE_OF_CONDUCT`, `SECURITY`, `SUPPORT`, issue/PR templates and curated changelog before public release. Stdlib first; every dependency needs written justification, MIT-compatible license, active maintenance and tests.

## Phases
Phase 0: specs, schemas, fictitious examples, ADRs, threat model and disposable FTS5 spike only. Later: template/core, CLI, search, MCP, beta, 1.0. Each phase needs explicit owner approval.