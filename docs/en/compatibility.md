# Versioning and migration

Product version (SemVer), content-format version and internal index-schema version are independent. A binary release need not change content format. Index schema changes never imply content migration; the index can be dropped and rebuilt.

Every content migration detects versions, supports a no-write dry run, emits per-file report and human-readable diff, creates a recoverable backup, applies atomically, verifies results and provides rollback. It never overwrites user-authored notes. Unknown future formats fail closed for writes/migration; read-only export should preserve source bytes where possible.
