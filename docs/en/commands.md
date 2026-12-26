# CLI command contract

This document records the implemented CLI command syntax and stable human/JSON output contracts. Search, the derived index and the local read-only MCP server are integrated in `main`. Import and export are integrated into the `1.0.0-beta.1` release on `main`. The candidate has been validated on Linux; CI remains paused.

## Implemented commands

- `init [PATH]`: initialize an empty instance, copy the complete instance template (README, AGENTS.md, `.gitignore`, directory placeholders and eight official type templates), create `.engcrate/instance.json`, and register it. Refuses a non-empty destination. Does not silently change the active default.
- `capture [TEXT]`: capture only the supplied Markdown body to `inbox/`. If TEXT is omitted, read the body from stdin or the configured editor (`VISUAL`, then `EDITOR`). Never prompt for classification or metadata. Generate frontmatter, title from the first non-empty body line, UUID, UTC RFC3339 timestamps and filename automatically.
- `today [--json]`: read the active instance without consulting the search index. Show all valid captures in `inbox/`, sorted by frontmatter `created_at` descending, and active projects in `projects/`. A project is considered active for this view when it has a regular `state.md` file in its project directory. The command does not modify files.
- `search <query> [--project <slug>] [--type <type>] [--limit <1..100>] [--json]`: search title, Markdown body, tags and project metadata using the local FTS5 index. Query terms are treated as literal tokens joined with OR; punctuation and FTS/SQL operators are not executable syntax. Matching ignores letter case and diacritics. The default result limit is 10; the maximum is 100. Results use BM25 ranking with title weight 8, body weight 1, tags weight 3 and project weight 2.
- `index rebuild [--json]`: explicitly discard the current derived search contents and rebuild the index from valid Markdown files. This never deletes or rewrites Markdown.
- `instance register <PATH> [--label LABEL]`: verify an existing marker and register the instance.
- `instance recover <PATH> [--label LABEL]`: validate the supplied instance, preserve an invalid existing registry byte-for-byte in a unique backup, then atomically replace it with a version-1 registry containing only that instance as the active instance. Refuses a missing or valid registry. Other instances must be registered again individually.
- `instance list [--json]`: list registered instances and identify the configured default.
- `instance use <UUID>`: set the default active instance.
- `instance current [--json]`: print the instance resolved for this invocation.
- `project new <slug>`: create `projects/<slug>/state.md` and its `decisions/` and `notes/` directories.
- `project status <slug> [--json]`: read and display `projects/<slug>/state.md`. It is read-only.
- `decision new <project> <slug>`: create a proposed decision record in an existing project's `decisions/` directory.
- `note new <project> <slug>`: create a `project-note` in the project's `notes/` directory. Supply the Markdown body through stdin, or configure `VISUAL` / `EDITOR`. The first non-empty body line becomes the title; the slug becomes the filename. Creation never overwrites an existing note.
- `import <SOURCE> [--apply] [--json]`: import a generic Markdown directory or Obsidian vault. Dry-run is the default; `--apply` explicitly applies a collision-free plan. The report lists imported, converted and excluded entries, unresolved wikilinks, unknown frontmatter and attachment warnings. Source inspection is bounded to 4,096 filesystem entries, 32 directory levels, 500 Markdown files, 1 MiB per Markdown file and 256 MiB total bytes read. Existing destination attachment inspection is bounded to 4,096 entries and 32 levels. Exceeding a global inspection budget aborts planning. `import recover <JOURNAL>` resumes idempotent roll-forward from a retained version 2 journal. Payloads are verified by byte length and SHA-256; missing staged payloads are accepted only when the destination already matches both recorded values. A pending journal blocks normal content readers and writers until recovery completes.
- `export <DESTINATION> [--apply] [--json]`: plan an independent Markdown-and-attachment copy of the instance. Dry-run is the default and does not create the destination; `--apply` publishes the planned tree. The destination's parent directory must already exist. The destination itself may be absent or an existing empty directory; a non-empty destination is refused, so repeated exports never overwrite an earlier export. Export traversal is bounded to 4,096 filesystem entries and 32 directory levels; exceeding either limit aborts planning. The source instance is not modified.
- `validate [--strict] [--json]`: validate managed document schemas, required fields, type/location consistency, kebab-case paths, relative links, reserved paths, attachment paths/names/content, the 10 MiB per-file limit and heuristic secret patterns. It warns on attachment extension mismatches and aggregate stored size above 100 MiB. Secret findings include only path, line and category, never the matched value. Missing relative targets and possible secrets are warnings; `--strict` promotes warnings to errors. Validation does not write to the instance.
- `doctor [--json]`: report registry path/state/validity/count/default and explain the instance selected for this invocation, including the selection source or a cause and suggested correction. For an unreadable or uninspectable registry path, restore filesystem access and ensure the path is a regular non-symlink file before attempting recovery. `instance recover <PATH>` is only for an existing registry whose bytes are readable but invalid; if the registry is absent, use `instance register <PATH>`.
- `version [--json]`: report product version, content-format version and the independent internal `index_schema_version` (currently `2`).

- `mcp`: start the local read-only MCP server over stdio. The process resolves one active instance at startup and exposes only the eight documented read tools. See [MCP server contract](mcp.md).

Any command may accept `--instance <PATH|UUID>` before the command. This overrides `ENGCRATE_INSTANCE`, current-directory ancestor discovery and the registry default. Invalid explicit/environment selections fail closed; they do not silently fall through. Registry paths are machine-local absolute paths and are never synchronized with the vault. Registry read-modify-write operations use an exclusive standard-library file lock on Rust 1.89+; Unix lock files are opened without following symlinks and with mode 0600.

## Stable JSON contracts

All keys below are stable API fields for the corresponding command. Additional fields require a documented compatibility decision.

- `today --json`: `{captures, active_projects, warnings}`; captures are `{path, title, created_at}` (newest first, without a fixed cap), projects are `{slug, path, title, body}` (sorted by slug). When instance resolution or directory reading fails, the same arrays remain present and an `error` string is added.
- `search --json`: `{query, index_schema_version, project, type, limit, indexed_documents, skipped_documents, scan_complete, updated_documents, removed_documents, index_rebuilt, results, warnings}`. Each result is `{path, title, type, project, tags, snippet}`. Search errors preserve the same envelope keys and add `error` and `suggested_action`.
- `index rebuild --json`: `{index_path, index_schema_version, indexed_documents, skipped_documents, scan_complete, warnings}`; failures add `error` and `suggested_action`.
- `project status <slug> --json`: `{project, path, title, body}`. On error, the same keys remain present with null path/title/body and the object includes `error` and `suggested_action`.
- `doctor --json`:
  - `healthy`: false if registry validation or instance resolution has a problem.
  - `registry`: `{path, state, exists, valid, instance_count, active_instance_id, entries, problems, error, suggested_action}`. Each entry reports its UUID, path, label, state, error and suggested action; stale paths and marker UUID mismatches are reported.
  - `resolution`: `{resolved, instance_path, instance_id, source, error, suggested_action}`.
- `version --json`: `{product_version, content_format_version, index_schema_version}`.
- `validate --json`: `{checked_files, errors, warnings, valid}`. Secret values are never included in diagnostics.
- `instance list --json`: the validated registry object; on registry error, `{registry, error, suggested_action}`.
- `instance current --json`: `{instance_id, path, source}`; on resolution error, the same keys are null and `error` and `suggested_action` are added.
- If `validate --json` cannot resolve the instance or cannot complete the scan, it still emits `{checked_files, errors, warnings, valid}` with `valid: false`.

Read/validation commands provide human output by default. Errors identify the relevant path and line when available, state the cause and suggest a correction. No command silently commits, pushes, deletes user data or overwrites a note.

## Validation scope and limits

Managed Markdown is collected from `inbox/`, `projects/`, `reference/` and `archive/`. Root `README.md`, `AGENTS.md` and editable templates are not managed notes. The validator checks frontmatter against the Phase 0 Draft 2020-12 schema, the expected type for known directories, project identity, stable names, relative-link containment and reserved internal paths. It rejects Obsidian wikilinks as non-canonical syntax.

Non-Markdown links must resolve under `attachments/`. Attachment file and directory names must be portable lowercase ASCII kebab-case (with a lowercase extension); escaping or broken symlinks are errors, and in-root symlinks are not traversed. ADR 0010 allows JPEG, PNG, GIF, WebP, PDF and UTF-8 plain-text payloads, limits each stored attachment to 10 MiB, and sets a warning threshold above 100 MiB for the aggregate. The validator inspects stored attachment content using signature-based/heuristic identification, rejects disallowed payloads and files above 10 MiB, warns when the filename extension disagrees with detected content, and reports the aggregate size above 100 MiB. This is not full structural validation of image or PDF files. Import applies the same content allowlist and per-file limit to candidates, reports extension mismatches and includes the projected aggregate warning. Export preserves every regular file already stored under `attachments/` byte for byte, including files that validation may flag, and reports the aggregate attachment total, warning above 100 MiB.

Secret scanning is heuristic. It recognizes common credential assignments, selected token prefixes and private-key markers. Findings are warnings unless strict mode is enabled. The diagnostic never prints matched bytes.

## Search-quality and performance measurements

Run the versioned fictitious corpus evaluation:

```sh
cargo test --lib search::tests::versioned_fictional_corpus_meets_recall_at_ten_target -- --nocapture
```

Run the ignored 10,000-note synthetic benchmark:

```sh
ENGCRATE_BENCH_BIN="$PWD/target/release/engcrate" cargo test --test search_e2e manual_benchmark_search_with_ten_thousand_notes -- --ignored --nocapture
```

The benchmark creates 10,000 fictional Markdown captures, measures corpus generation and the initial `engcrate index rebuild` command, then launches nine real release-mode `engcrate search` processes using `ENGCRATE_BENCH_BIN` and reports end-to-end p50 and p95 latency. The timing includes CLI startup, instance resolution, index compatibility checks, incremental file scan and the FTS5 query. It reports measurements only; it does not assert an invented latency threshold. The final Phase 3 report records the latest Release result and measurement environment; it intentionally omits earlier benchmark runs.

## Derived index behavior and dependency decision

- The only index file is `.engcrate/index.sqlite`. It is generated metadata, ignored by the instance Git template, and never contains the only copy of user content.
- Every search walks managed Markdown paths, reads each readable candidate and computes a content fingerprint. Cached metadata is reused only when the modification timestamp, byte length and content fingerprint all match; matching content avoids reparsing and unnecessary index updates, but the file is still read to verify freshness. External edits are detected even when they preserve the exact modification timestamp and byte length. `index rebuild` forces full index regeneration; it is not required to detect those edits. New or changed valid documents are inserted or updated incrementally; deleted or newly invalid documents are removed from the index. Manual edits are visible on the next search.
- A missing, corrupt or incompatible regular index is discarded and recreated automatically. A symlink or non-regular filesystem object at the index path is rejected rather than followed or deleted.
- `index rebuild` forces a full regeneration. Deleting `.engcrate/index.sqlite` is safe: it removes only derived metadata, not notes, attachments or Git history. The next search recreates it.
- The tokenizer is SQLite FTS5 `unicode61 remove_diacritics 2`. It handles case and common diacritics but does not provide stemming or language-specific morphology. Search terms are literal tokens joined with OR.
- Ranking uses BM25 weights: title 8.0, body 1.0, tags 3.0 and project 2.0. Result limit defaults to 10 and is capped at 100.
- Dependency decision for the 1.0 candidate: `rusqlite = 0.41.0` with bundled SQLite resolves `libsqlite3-sys 0.39.1`; YAML frontmatter uses `serde-saphyr 3.2.0`; the declared MSRV is Rust 1.89. `serde_yaml_ng` and `unsafe-libyaml` have been removed. The historical Phase 3 choice is preserved in [ADR 0007](adr/0007-rusqlite-bundled.md); the current candidate choice is recorded in [ADR 0011](adr/0011-dependency-refresh-1.0.md). The final owner-run `cargo audit` scan loaded an advisory database with 1,691 advisories and scanned 130 crate dependencies without reporting an advisory. The index schema is currently version 2; cached metadata avoids reparsing and unnecessary index updates for unchanged content, but each readable candidate is still read to compute its fingerprint on every search.

## Deliberately deferred command

- `upgrade`: no upgrade or content-migration command is exposed. No future content format has been defined, so a v1-to-v2 migration would be fictitious. A future migration must follow the approved dry-run, report/diff, backup, atomic-apply, verification and rollback requirements before a command is introduced.

Capture must take under one minute for a first-time user and asks for no classification. Active-instance resolution is deterministic: explicit `--instance`, `ENGCRATE_INSTANCE`, nearest ancestor marker from the working directory, then registry default.
