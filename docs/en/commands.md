# CLI command contract

This document records the command syntax and stable read/validation output available before the Phase 3 search work. Commands not listed as implemented below remain part of the 1.0 contract but are not implemented in Phase 2.

## Implemented commands

- `init [PATH]`: initialize an empty instance, create `.engcrate/instance.json`, and register it. Refuses a non-empty destination. Does not silently change the active default.
- `capture [TEXT]`: capture only the supplied Markdown body to `inbox/`. If TEXT is omitted, read the body from stdin or the configured editor (`VISUAL`, then `EDITOR`). Never prompt for classification or metadata. Generate frontmatter, title from the first non-empty body line, UUID, UTC RFC3339 timestamps and filename automatically.
- `today [--json]`: read the active instance without an index. Show all valid captures in `inbox/`, sorted by frontmatter `created_at` descending, and active projects in `projects/`. A project is considered active for this view when it has a regular `state.md` file in its project directory. The command does not modify files.
- `instance register <PATH> [--label LABEL]`: verify an existing marker and register the instance.
- `instance list [--json]`: list registered instances and identify the configured default.
- `instance use <UUID>`: set the default active instance.
- `instance current [--json]`: print the instance resolved for this invocation.
- `project new <slug>`: create `projects/<slug>/state.md` and its `decisions/` and `notes/` directories.
- `project status <slug> [--json]`: read and display `projects/<slug>/state.md`. It is read-only.
- `decision new <project> <slug>`: create a proposed decision record in an existing project's `decisions/` directory.
- `note new <project> <slug>`: create a `project-note` in the project's `notes/` directory. Supply the Markdown body through stdin, or configure `VISUAL` / `EDITOR`. The first non-empty body line becomes the title; the slug becomes the filename. Creation never overwrites an existing note.
- `validate [--strict] [--json]`: validate managed document schemas, required fields, type/location consistency, kebab-case paths, relative links, reserved paths, attachment location/names and heuristic secret patterns. Secret findings include only path, line and category, never the matched value. Missing relative targets and possible secrets are warnings; `--strict` promotes warnings to errors. Validation does not write to the instance.
- `doctor [--json]`: report registry path/state/validity/count/default and explain the instance selected for this invocation, including the selection source or a cause and suggested correction.
- `version [--json]`: report product version, content-format version and index-schema version. Until Phase 3 introduces the product index, `index_schema_version` is JSON `null`.

Any command may accept `--instance <PATH|UUID>` before the command. This overrides `ENGCRATE_INSTANCE`, current-directory ancestor discovery and the registry default. Invalid explicit/environment selections fail closed; they do not silently fall through. Registry paths are machine-local absolute paths and are never synchronized with the vault.

## Stable JSON contracts

All keys below are stable API fields for the corresponding command. Additional fields require a documented compatibility decision.

- `today --json`: `{captures, active_projects, warnings}`; captures are `{path, title, created_at}` (newest first, without a fixed cap), projects are `{slug, path, title, body}` (sorted by slug). When instance resolution or directory reading fails, the same arrays remain present and `error` plus `suggested_action` are added.
- `project status <slug> --json`: `{project, path, title, body}`. On error, the same keys remain present with null path/title/body and the object includes `error` and `suggested_action`.
- `doctor --json`:
  - `healthy`: false if the registry file is missing/invalid, any registered instance entry is stale, instance resolution fails, or required instance directories are missing, symlinked, or not direct children of the root.
  - `registry`: `{path, state, exists, valid, instance_count, active_instance_id, entries, problems, error, suggested_action}`. Each entry reports its UUID, path, label, state, error and suggested action; stale paths and marker UUID mismatches are reported.
  - `resolution`: `{resolved, instance_path, instance_id, source, error, suggested_action, layout_valid, layout_problems}`. The doctor checks real root directories `inbox/`, `projects/`, `reference/`, `archive/`, `attachments/`, `templates/` and `.engcrate/` without scanning note contents.
- `version --json`: `{product_version, content_format_version, index_schema_version}`.
- `validate --json`: `{checked_files, errors, warnings, valid}`. Secret values are never included in diagnostics.
- `instance list --json`: the validated registry object; on registry error, `{registry, error, suggested_action}`.
- `instance current --json`: `{instance_id, path, source}`; on resolution error, the same keys are null and `error` and `suggested_action` are added.
- If `validate --json` cannot resolve the instance or cannot complete the scan, it still emits `{checked_files, errors, warnings, valid}` with `valid: false`.

Read/validation commands provide human output by default. Errors identify the relevant path and line when available, state the cause and suggest a correction. No command silently commits, pushes, deletes user data or overwrites a note.

## Validation scope and limits

Managed Markdown is collected from `inbox/`, `projects/`, `reference/` and `archive/`. Root `README.md`, `AGENTS.md` and editable templates are not managed notes. The validator checks frontmatter against the Phase 0 Draft 2020-12 schema, the expected type for known directories, project identity, stable names, relative-link containment and reserved internal paths. It rejects Obsidian wikilinks as non-canonical syntax.

Non-Markdown links must resolve under `attachments/`. Attachment file and directory names must be portable lowercase ASCII kebab-case (with a lowercase extension); escaping or broken symlinks are errors, and in-root symlinks are not traversed. The Phase 0 contract says attachment type allowlists and maximum sizes require an ADR before defaults are chosen. Phase 2 therefore does not invent an allowlist or size threshold; those remain an explicit pre-beta decision.

Secret scanning is heuristic. It recognizes common credential assignments, selected token prefixes and private-key markers. Findings are warnings unless strict mode is enabled. The diagnostic never prints matched bytes.

## Contract commands not implemented in Phase 2

- `search <query>`: full-text search; Phase 3.
- `index rebuild`: derived FTS5 index; Phase 3.
- `export <DESTINATION>`, `import <SOURCE> [--dry-run]`, `upgrade [--dry-run]`: later phases.
- `mcp`: read-only local stdio server; Phase 4.

Capture must take under one minute for a first-time user and asks for no classification. Active-instance resolution is deterministic: explicit `--instance`, `ENGCRATE_INSTANCE`, nearest ancestor marker from the working directory, then registry default.
