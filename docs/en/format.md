# Content format contract

Each managed Markdown document starts with YAML frontmatter (`---`), a blank line, then ordinary Markdown. UTF-8 required; LF canonical, CRLF tolerated. Common required fields: `schema_version: 1`, `type`, non-empty `title`, RFC3339 `created_at`, RFC3339 `updated_at`. Optional: stable unique UUID `id`, project slug `project`, kebab-case `tags`, type-defined `status`, provenance `source`. Strict schema rejects unknown keys; import preview may warn but never silently discard them.

Types: capture (inbox, may be unclassified); project-state (one `state.md` per project, body has current status and next step); decision (immutable, status proposed/accepted/superseded/rejected; superseding creates a linked new record); project-note; reference; map; runbook (prerequisites and recovery/rollback in body); postmortem (impact, timeline, causes, actions, follow-up).

Paths are lowercase ASCII kebab-case, relative to instance root. Relative Markdown links are canonical. Absolute local paths, machine-specific file URIs and wikilinks fail strict validation. Link resolution must remain inside instance. Attachments must be under `attachments/` and satisfy allowlist/size cap. Paths are human identifiers; optional UUID supports identity across rename/import. Product, format and index versions are independent; format v1 does not require an index.

See `schemas/` and `examples/valid/` for normative fixtures; all example entities are fictitious.