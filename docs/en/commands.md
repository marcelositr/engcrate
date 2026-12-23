# CLI command contract

- init [PATH]: initialize instance; refuse non-empty destination.
- capture [TEXT]: capture to inbox without classification; omitted text uses stdin/editor.
- today: show recent captures and current context.
- project new <slug>; project status <slug>.
- decision new <project> <slug>; note new <project> <slug>.
- search <query>: search body text and tags/collections.
- validate [--strict] [--json]: validate without mutation.
- index rebuild: atomically rebuild derived index.
- doctor [--json]: diagnose active instance/environment.
- export <DESTINATION>: export Markdown and attachments.
- import <SOURCE> [--dry-run]: preview by default; apply requires confirmation.
- upgrade [--dry-run]: preview by default; apply requires backup and confirmation.
- mcp: read-only stdio server; protocol stdout, diagnostics stderr.
- version [--json]: product, format and index schema versions.

Read/validation commands support stable JSON. Errors identify path, line when available, cause and correction. No command silently commits, pushes, deletes user data or overwrites a note.
