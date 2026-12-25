# Versioning and migration

Status: future design contract. The current private Linux beta has no `upgrade` command or content-migration implementation; the requirements below apply when that tooling is designed and implemented.


Product version (SemVer), content-format version and internal index-schema version are independent. A binary release need not change content format. Index schema changes never imply content migration; the index can be dropped and rebuilt.

When implemented, every content migration must detect source versions, support a no-write dry run, emit a per-file report and human-readable diff, create a recoverable backup, apply changes atomically, verify results and provide rollback. It must never overwrite user-authored notes. Unknown or unsupported document schema versions must fail closed for content writes and migration. Before creating or importing content, Engcrate inspects every managed Markdown document; unreadable, malformed, or untraversable managed content also blocks the write because the complete format inventory cannot be established. Read-only validation and export remain available, and export preserves source bytes where possible.
