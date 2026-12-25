# Content format contract

Each managed Markdown document starts with YAML frontmatter (`---`), a blank line, then ordinary Markdown. UTF-8 required; LF canonical, CRLF tolerated. Common required fields: `schema_version: 1`, `type`, non-empty `title`, RFC3339 `created_at`, RFC3339 `updated_at`. Optional: UUID `id`, project slug `project`, kebab-case `tags`, type-defined `status`, provenance `source`. The schema validates the UUID format but does not enforce uniqueness across documents in an instance. Strict schema rejects unknown keys. A future import preview, when implemented, may warn about unknown keys but must never silently discard them.

## Automatic capture document
The zero-classification capture path creates all metadata itself. The user supplies only the Markdown body. The CLI sets `schema_version: 1`, `type: capture`, generated UUID `id`, UTC RFC3339 `created_at` and `updated_at`, and `title` derived from the first non-empty body line after trimming surrounding whitespace. The body is preserved unchanged. No project, collection, tag, type or date is requested. The CLI generates a stable kebab-case filename and writes under `inbox/`. This behavior is normative, not a suggested convenience.

Types: capture (inbox, may be unclassified); project-state (one `state.md` per project, body has current status and next step); decision (immutable, status proposed/accepted/superseded/rejected; superseding creates a linked new record); project-note; reference; map; runbook (prerequisites and recovery/rollback in body); postmortem (impact, timeline, causes, actions, follow-up).

## Instance metadata and registry
Every instance root contains `.engcrate/instance.json`. The marker's location defines the root and contains `format_version: 1`, UUID `instance_id`, `created_at` and optional `preferred_language`; it deliberately has no absolute path. See `schemas/instance.schema.json`.

A machine-local registry outside the vault records UUID, absolute path and optional label for each registered instance, plus optional `active_instance_id`. The registry is not part of Git and is defined by `schemas/registry.schema.json`. Its platform locations and active-instance precedence are normative in `docs/en/specification.md`.

Paths are lowercase ASCII kebab-case, relative to instance root. Relative Markdown links are canonical. Absolute local paths, machine-specific file URIs and wikilinks fail strict validation. Link resolution must remain inside the instance. Non-Markdown attachment targets must resolve under `attachments/`; current validation checks portable lowercase ASCII kebab-case names and symlink containment, but does not enforce a media-type allowlist or file-size cap. Paths are human identifiers; optional UUID supports identity across rename/import. Product, format and index versions are independent; format v1 does not require an index.

See `schemas/` and `examples/valid/` for normative fixtures; all example entities are fictitious.
