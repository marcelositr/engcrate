# Threat model

Scope: current CLI, vault files, derived index, local stdio MCP, and the Phase 6 import/export implementation on `phase-6-1.0`. Content migration/upgrade remains future work; its threat scenarios and controls are requirements for that later implementation.

## Assets and boundaries
Assets: Markdown and attachments, private project context, instance root, filesystem integrity, SQLite index and release artifacts. Boundaries: user-supplied Markdown vs generated .engcrate state; CLI vs filesystem paths; MCP client vs returned note text; source/dependencies vs CI artifacts.

## Threats and controls
- Prompt injection in notes: content is untrusted data, never instruction or authorization.
- Path traversal and symlink escape: canonicalize after resolution and enforce containment under the active root.
- Oversized MCP reads and scans: enforce byte, result and traversal budgets. The current attachment validator does not enforce media-type allowlists or attachment-size limits.
- Secret in note: warn with path/line/category; never print matched value.
- Multiple configured instances: bind each invocation/MCP process to exactly one root.
- Malicious attachment: treat attachment content as untrusted. Engcrate does not execute or automatically preview attachments; the current beta validates storage paths, names and symlink boundaries but does not enforce a media-type allowlist or attachment-size limit.
- Corrupt index: index is derived and rebuildable.

## Residual risks
Local malware, compromised OS/user accounts, and a malicious local process concurrently replacing filesystem entries are outside the protection boundary. MCP resolves canonical paths and checks containment before opening files, but the portable standard-library implementation cannot make that check and open atomic on every supported platform; a hostile concurrent local writer may exploit this TOCTOU window. The server is designed to reject static traversal and symlink escapes, not to sandbox a hostile process running as the same user. MCP traversal also stops with an error at 4,096 examined filesystem entries or 32 directory levels. An authorized MCP client can exfiltrate content it is allowed to read. Secret scanning is heuristic. A user can expose a vault by pushing it to an unsuitable Git remote.

## Current verification
Unit tests cover path containment and limits; hostile fixtures cover traversal, symlink and prompt injection; MCP protocol tests prove there is no write surface; secret-scanner tests prove matched bytes never appear in output.

## Future import/migration verification
Phase 6 import verification now includes hostile tests for source symlink escape, filename collisions, invalid frontmatter, ambiguous/broken wikilinks, disguised executable and SVG attachments, per-file size limits, aggregate-growth warnings, interrupted installation rollback and journal recovery. Export and content migration remain unimplemented; migration interruption tests belong to the later upgrade work.
