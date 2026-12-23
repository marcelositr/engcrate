# Threat model

Scope: CLI, vault files, derived index, import/export and local stdio MCP.

## Assets and boundaries
Assets: Markdown and attachments, private project context, instance root, filesystem integrity, SQLite index and release artifacts. Boundaries: imported files vs local files; CLI vs filesystem paths; MCP client vs returned note text; user files vs generated .engcrate state; source/dependencies vs CI artifacts.

## Threats and controls
- Prompt injection in notes: content is untrusted data, never instruction or authorization.
- Path traversal and symlink escape: canonicalize after resolution and enforce containment under the active root.
- Oversized note/query/import: enforce byte, result, expansion and attachment limits.
- Import collision: dry-run report; never overwrite without explicit resolution.
- Interrupted migration: backup, atomic write, verification and rollback.
- Secret in note: warn with path/line/category; never print matched value.
- Multiple configured instances: bind each invocation/MCP process to exactly one root.
- Malicious attachment: allowlist type/size; never execute or auto-preview.
- Corrupt index: index is derived and rebuildable.

## Residual risks
Local malware and compromised OS/user accounts are outside the protection boundary. An authorized MCP client can exfiltrate content it is allowed to read. Secret scanning is heuristic. A user can expose a vault by pushing it to an unsuitable Git remote.

## Verification plan
Unit tests for path containment and limits; hostile fixtures for traversal, symlink and prompt injection; import collision and interrupted-migration tests; MCP protocol tests proving no write surface; secret scanner tests proving matched bytes never appear in output.
