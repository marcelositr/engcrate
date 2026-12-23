# CLI command contract

- init [PATH]: initialize instance, create `.engcrate/instance.json`, and register it; refuse non-empty destination. Does not silently change the active default.
- capture [TEXT]: capture only the supplied Markdown body to inbox. If TEXT is omitted, read body from stdin or the configured editor; never prompt for classification or metadata. Generate frontmatter, title from first non-empty body line, UUID, UTC timestamps and filename automatically.
- today: show recent captures and current context.
- instance register <PATH> [--label LABEL]: verify marker and register an existing instance.
- instance list: list registered instances and identify the active default.
- instance use <UUID>: set the default active instance.
- instance current: print the resolved instance.
- Any command may accept `--instance <PATH|UUID>`; this overrides `ENGCRATE_INSTANCE`, current-directory ancestor discovery and the registry default.
- project new <slug>; project status <slug>.
- decision new <project> <slug>; note new <project> <slug>.
- search <query>: search body text and tags/collections.
- validate [--strict] [--json]: validate without mutation.
- index rebuild: atomically rebuild derived index.
- doctor [--json]: diagnose active instance/environment and explain which discovery source selected it.
- export <DESTINATION>: export Markdown and attachments.
- import <SOURCE> [--dry-run]: preview by default; apply requires confirmation.
- upgrade [--dry-run]: preview by default; apply requires backup and confirmation.
- mcp: read-only stdio server; protocol stdout, diagnostics stderr.
- version [--json]: product, format and index schema versions.

Capture must take under one minute for a first-time user and asks for no classification. Active-instance resolution is deterministic: explicit `--instance`, `ENGCRATE_INSTANCE`, nearest ancestor marker from current working directory, then registry default. Invalid explicit/environment selections fail closed; they do not silently fall through. Registry paths are machine-local absolute paths, never synced with the vault.

Read/validation commands support stable JSON. Errors identify path, line when available, cause and correction. No command silently commits, pushes, deletes user data or overwrites a note.
