# Versioning and migration

Status: future design contract. The current private Linux beta has no `upgrade` command or content-migration implementation; the requirements below apply when that tooling is designed and implemented.


Product version (SemVer), content-format version and internal index-schema version are independent. A binary release need not change content format. Index schema changes never imply content migration; the index can be dropped and rebuilt.

When implemented, every content migration must detect source versions, support a no-write dry run, emit a per-file report and human-readable diff, create a recoverable backup, apply changes atomically, verify results and provide rollback. It must never overwrite user-authored notes. Unknown or unsupported document schema versions must fail closed for native content-creation writes and content migration. Before native content-creation commands write, Engcrate inspects every managed Markdown document; unreadable, malformed, or untraversable managed content also blocks those writes because the complete format inventory cannot be established.

`import --apply` is deliberately governed by the importer's own destination-safety and collision rules rather than this global content-format guard. It can proceed when an existing managed document has an unknown schema version, but it must not overwrite that document; each import target remains subject to the import planner's path and collision checks. Import dry-run remains read-only. Read-only validation and export remain available, and export preserves source bytes.
