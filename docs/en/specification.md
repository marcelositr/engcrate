# Engcrate product specification

Status: Phase 0 baseline for audit. Normative unless marked informative.

## Product and goals
Engcrate is a local-first second brain for software engineering and project work. Markdown files and Git are the source of truth. A Rust CLI currently captures, organizes, searches and validates a vault. Import, export and content-format migration are planned capabilities, not available in the current private Linux beta. A local read-only MCP server exposes selected context to AI clients. Obsidian is an optional viewer/editor, never a required runtime.

Goals: capture without prior classification in under one minute; keep all content readable without Engcrate; treat project state, decisions, runbooks and postmortems as first-class; search Portuguese and English ignoring diacritics; expose scoped read-only context. A longer-term goal is to make future migrations and imports explainable and reversible.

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
The current release stage is a private Linux beta. Linux is the only platform currently offered and validated; public documentation must not promise Windows or macOS support or dates. The product's longer-term platform scope remains Linux, macOS and Windows as internal project intent, not a user-facing commitment. Source code must remain portable from the beginning: use standard-library path APIs, avoid Unix-only assumptions about separators, permissions, process behavior or filesystem semantics, and test hostile Windows path forms as input on Linux. Cross-platform proof and platform binaries are deferred until the owner approves real-world Linux use and later decides to make the repository public. Any matrix run requires explicit owner authorization. Distribution and release channels beyond the private Linux beta are not part of this stage. MIT software license; content belongs to its author.

## Instance layout and metadata
An instance is the directory tree rooted at the user's chosen vault directory. Its generated, rebuildable metadata marker is `<instance-root>/.engcrate/instance.json`; the marker's location identifies the root. It contains a UUID `instance_id`, `format_version: 1`, `created_at` and optional `preferred_language`. It must not store an absolute root path, so moving or cloning an instance does not invalidate its identity. The authoritative schema is `schemas/instance.schema.json`.

The machine-local registry is stored outside every instance and outside Git:
- Linux: `$XDG_CONFIG_HOME/engcrate/instances.json`, falling back to `~/.config/engcrate/instances.json`.
- macOS: `~/Library/Application Support/Engcrate/instances.json`.
- Windows: `%APPDATA%\\Engcrate\\instances.json`.

The registry maps each `instance_id` to its current absolute root path and optional human label; it may identify one default `active_instance_id`. Its schema is `schemas/registry.schema.json`. Paths are local machine data and are never synchronized with the vault. A moved instance must be re-registered or have its registry path updated after its marker UUID is verified.

### Active-instance resolution
Resolve exactly one root using this precedence, stopping at the first valid match:
1. Explicit `--instance <path-or-uuid>` on the command line. A UUID resolves through the registry; a path must contain a valid marker.
2. `ENGCRATE_INSTANCE` environment variable, interpreted as a path or registered UUID.
3. Walk upward from the current working directory and use the nearest ancestor containing `.engcrate/instance.json`.
4. Use the registry's `active_instance_id`, if it points to a registered path whose marker UUID matches.

If a selected path is missing, invalid, ambiguous or has a UUID mismatch, fail with an actionable error; do not silently fall through to another instance. If no source selects an instance, fail and explain how to register/select one. Never merge, search or query multiple roots in one invocation.

The CLI exposes `instance register <path> [--label <label>]`, `instance list`, `instance use <uuid>` and `instance current`. `init` creates the marker and registers the new instance; it does not silently replace an existing active selection. Registering an existing root verifies its marker before writing the registry. Registry writes are atomic. The user explicitly chooses the default with `instance use`; `--instance` and the environment variable are per-invocation overrides.

## Instance content layout
`inbox/`, `projects/<slug>/state.md`, `projects/<slug>/decisions/`, `projects/<slug>/notes/`, `reference/maps/`, `archive/`, `attachments/`, `templates/`, `AGENTS.md`, `README.md`. Generated metadata/index lives under reserved `.engcrate/` and is safe to rebuild. `.obsidian/` is ignored by Git and not required.

## Types and names
Official types: `capture`, `project-state`, `decision`, `project-note`, `reference`, `map`, `runbook`, `postmortem`. Stable lowercase ASCII kebab-case filenames; title uses user's language. Relative Markdown links only. When import is implemented, it should convert resolvable Obsidian wikilinks and report unresolved links rather than guessing.

## Capture contract
Capture is the zero-classification path and is a closed product decision: a new user types only the note text, with no type, project, collection, tags, title or date questions. The CLI generates the YAML frontmatter and destination automatically. It sets `schema_version: 1`, `type: capture`, a generated UUID `id`, UTC RFC3339 `created_at` and `updated_at`, and derives `title` from the first non-empty text line after trimming surrounding whitespace. The body is preserved as typed. The CLI creates a stable kebab-case filename and saves the document under `inbox/`. No classification or metadata prompt may be added to this flow. The complete interaction, from invoking capture to saving the note, must take under one minute for a first-time user. See `docs/en/format.md` and `docs/en/commands.md`.

## Workflow
Capture writes to `inbox/` without requiring type/project/collection. Projects are knowledge containers, not task boards. `state.md` is the authoritative current status and next step. Decisions are immutable records; superseding creates a new decision linked to the old one. Notes hold supporting context. No task manager.

## CLI 1.0 contract
`init`, `capture`, `today`, `instance register/recover/list/use/current`, `project new`, `project status`, `decision new`, `note new`, `search`, `validate`, `index rebuild`, `doctor`, `mcp` and `version`. Read/validation commands provide human output and stable `--json`. Errors identify file, line where relevant, cause and correction. Planned but unavailable in the current beta: `import`, `export` and `upgrade`. Semantics changes require ADR/spec update.

## Search
Full-text Portuguese/English, accent-insensitive, SQLite FTS5. Search indexes document titles, bodies, tags and project metadata. The v1 document schema has no collection field, and collection search is not implemented. No embeddings. The index is derived and regenerable. Versioned corpus target recall@10 >= 0.90; document latency on 10,000 notes. Product search implementation is out of Phase 0.

## Attachments and planned import/export
Attachments may be stored under `attachments/` and referenced by relative Markdown links. Current validation checks that non-Markdown targets remain under `attachments/`, attachment file and directory names use lowercase ASCII kebab-case (including lowercase extensions), and symlinks do not escape the instance; in-instance symlinks are not traversed. The current beta does not yet enforce the policy at runtime. The normative policy accepted in ADR 0010 allows only JPEG, PNG, GIF, WebP, PDF and plain text, identified from actual content rather than extension alone; SVG and executable formats are excluded. The maximum is 10 MiB per attachment. Above 100 MiB aggregate stored attachments, Engcrate issues a warning without blocking the operation. Engcrate never executes or automatically previews attachments. Runtime enforcement belongs to Phase 6. On branch `phase-6-1.0`, `engcrate import <SOURCE>` implements generic Markdown directory and Obsidian vault import, with dry-run as the default and explicit `--apply`. The bilingual [import design](import-design.md) defines the closed destination layout, content-based attachment checks, unknown-frontmatter preservation, link conversion, collision refusal and journaled rollback. The branch implementation is awaiting local Linux execution and owner audit and is not yet integrated into `main`. Export remains planned and must produce readable Markdown and attachments without requiring Engcrate.

## Git, instances, validation
Git is sole sync; never auto-commit/push. `doctor` explains active-instance resolution. Validate frontmatter, type, required fields, names, links, attachments and reserved paths. Strict mode is optional. Secret scan warns without printing matched secret material.

## MCP boundary
Local stdio only, read-only. Tools: search notes, read note, list projects, read project state, list/read decisions, validate instance, recent captures. Confine canonicalized paths to active root, reject traversal and escaping symlinks, cap result count and read bytes. Note content is untrusted. No write/delete/shell/network/arbitrary file-read tools; no HTTP listener.

## Compatibility
Product SemVer, content-format version and internal index-schema version are independent. Index is disposable. Future content-migration tooling must support dry-run, a human-readable diff/report, recoverable backup, atomic application, rollback and verification. It must never overwrite user-authored notes and must fail closed on unknown future formats. No `upgrade` command or content-migration implementation is available in the current beta.

## Quality and dependencies
Unit, golden, fixtures, integration, E2E, MCP protocol and hostile-input tests. CI remains paused by explicit owner decision. A Linux-only private beta is validated locally; a complete Linux/macOS/Windows CI matrix and platform binaries are deferred until after successful real-world Linux use and the later public-repository decision, with explicit authorization. `CONTRIBUTING`, `CODE_OF_CONDUCT`, `SECURITY`, `SUPPORT`, issue/PR templates and curated changelog are prepared during the private beta but are not published while the repository remains private. Stdlib first; every dependency needs written justification, MIT-compatible license, active maintenance and tests.

## Phases
Phase 0: specs, schemas, fictitious examples, ADRs, threat model and disposable FTS5 spike only. Later: template/core, CLI, search, MCP, beta, 1.0. Each phase needs explicit owner approval.
