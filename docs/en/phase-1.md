# Phase 1: instance template and Rust core

Status: implementation baseline. Install from a source checkout with cargo install --path .; the CI workflow also tests installation into an isolated prefix. This phase implements only the instance template, format/instance core, and the commands listed below. Search, FTS5 product indexing, MCP, import/export, upgrade and agent write access remain out of scope.

## Implemented commands

- `init [PATH]`: initializes an empty directory, writes the instance marker, instance README, AGENTS.md, .gitignore, directory skeleton and eight templates, then registers the instance. It does not change the active default.
- `capture [TEXT]`: captures only Markdown body text. If TEXT is omitted, reads stdin when piped or opens VISUAL (preferred) / EDITOR when stdin is a terminal. Editor arguments support quotes and launch without a shell. Generates UUID, UTC RFC3339 timestamps, title from the first non-empty line, and a stable date-prefixed kebab-case filename in inbox.
- `project new <slug>`: creates projects/<slug>/state.md plus decisions/ and notes/.
- `decision new <project> <slug>`: creates a proposed decision record in the existing project's decisions directory.
- `validate [--strict] [--json]`: validates managed Markdown frontmatter against the Phase 0 document schema and checks relative links. Missing targets are warnings; strict mode promotes warnings to errors.
- `doctor [--json]`: reports registry location and resolved instance source, or an actionable resolution failure.
- `instance register <PATH> [--label LABEL]`, `instance list`, `instance use <UUID>`, `instance current`.
- `--instance <PATH|UUID>` overrides environment, ancestor discovery and registry default. Place this global option before the command.

Capture has no classification or metadata prompt. The title is the first non-empty body line, trimmed but otherwise preserved. The body is not rewritten.

## Template contents

The checked-in source template is instance-template/. It contains the instance README, AGENTS.md, .gitignore, directory placeholders and one Markdown template for each official type: capture, project-state, decision, project-note, reference, map, runbook and postmortem. init copies these files into the new instance.

## Instance resolution

Resolution order remains the Phase 0 contract: explicit --instance, ENGCRATE_INSTANCE, nearest ancestor marker from the working directory, then registry active_instance_id. A selected invalid path or UUID fails closed. The registry is machine-local and stored in the OS user configuration directory.

## Validation behavior

The validator checks managed Markdown under inbox/, projects/, reference/ and archive/. It intentionally does not require frontmatter on the instance README or AGENTS.md and does not parse the editable template files. Symlinked directories are not traversed. Relative links are normalized and canonicalized where possible; links that escape the root are errors. Missing relative targets are warnings unless --strict is set.

## Dependencies introduced

- serde and serde_json: typed registry metadata and JSON values.
- serde_yaml_ng: maintained Serde-compatible YAML frontmatter parser; MIT license.
- jsonschema: validate document, instance and registry data against the exact Phase 0 Draft 2020-12 schemas.
- uuid: generate instance/document UUIDs.
- time: generate UTC RFC3339 timestamps.
- tempfile: secure same-directory temporary files and atomic persistence.

License and rationale: serde and serde_json (MIT OR Apache-2.0) provide typed metadata and JSON values; serde_yaml_ng (MIT) parses YAML frontmatter; jsonschema (MIT) validates the exact Draft 2020-12 schemas; uuid (MIT OR Apache-2.0) generates IDs; time (MIT OR Apache-2.0) formats UTC RFC3339 timestamps; tempfile (MIT OR Apache-2.0) provides same-directory temporary files and atomic persistence. jsonschema default features are disabled because remote HTTP/file reference resolution is not needed. These dependencies are compiled and exercised by the test suite; actual three-platform CI evidence is still pending. The FTS5 spike dependency is not reused.
