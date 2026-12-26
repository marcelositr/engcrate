# Versioning and migration

Status: current compatibility contract for the private Linux beta and the 1.0 candidate. Neither branch exposes an `upgrade` command or content-migration implementation because no newer content format exists.

## Current version inventory

| Version domain | Current value | Stored in |
|---|---:|---|
| Product | `0.2.0-beta.1` on `main`; `1.0.0` on the Phase 6 / final-audit candidate | Cargo package metadata |
| Instance format | `1` | `.engcrate/instance.json`, field `format_version` |
| Markdown document schema | `1` | YAML frontmatter, field `schema_version` |
| Local registry schema | `1` | User config registry, field `registry_version` |
| Search index schema | `2` | SQLite `PRAGMA user_version` |

These are separate version domains. Equal numeric values do not imply shared compatibility or a required synchronized version bump. The SQLite index is derived from Markdown and can be rebuilt; it is not a content migration.

## Compatibility behavior

Unknown or unsupported instance-marker formats fail validation when the marker is loaded. Unknown or missing Markdown document schema versions fail validation and block native content-creation writes. Before those commands write, Engcrate inspects every managed Markdown document; unreadable, malformed, or untraversable managed content also blocks those writes because the complete format inventory cannot be established.

`import --apply` is deliberately governed by the importer's own destination-safety and collision rules rather than this global content-format guard. It can proceed when an existing managed document has an unknown schema version, but it must not overwrite that document; each import target remains subject to the import planner's path and collision checks. Import dry-run remains read-only. Read-only validation and export remain available, and export preserves source bytes.

There is currently no newer instance or document format to migrate from or to. Therefore no migration is performed and no placeholder `upgrade` command is provided. A future content-format change must define a real source-to-target transition before migration tooling is implemented.

## Future migration requirements

When a real migration is defined, it must detect source versions, support a no-write dry run, emit a per-file report and human-readable diff, create a recoverable backup, apply changes atomically, verify results and provide rollback. It must never overwrite user-authored notes. Unknown or unsupported document schema versions must fail closed for content migration.

## Phase 6 acceptance decision

Migration tooling is explicitly **not a Phase 6 or 1.0 acceptance requirement**. The current supported instance and Markdown formats remain at version 1; no source-to-target content transition exists, and the SQLite search index is disposable and rebuildable. The migration criterion is therefore not applicable to this release, rather than an unimplemented release blocker. The first future change that requires an incompatible instance or document format must define and deliver its migration design, dry-run, backup, atomic application, verification and rollback before that format change is released.
