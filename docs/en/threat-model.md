# Threat model

Scope: current CLI, vault files, derived index, local stdio MCP, and the Phase 6 import/export implementation on `audit/final-code-docs`, based on `phase-6-1.0`. Content migration/upgrade remains future work; its threat scenarios and controls are requirements for that later implementation.

## Assets and boundaries
Assets: Markdown and attachments, private project context, instance root, filesystem integrity, SQLite index and release artifacts. Boundaries: user-supplied Markdown vs generated .engcrate state; CLI vs filesystem paths; MCP client vs returned note text; source/dependencies vs CI artifacts.

## Threats and controls
- Prompt injection in notes: content is untrusted data, never instruction or authorization.
- Path traversal and symlink escape: canonicalize after resolution and enforce containment under the active root.
- Oversized MCP reads and scans: enforce byte, result and traversal budgets.
- Secret in note: warn with path/line/category; never print matched value.
- Multiple configured instances: bind each invocation/MCP process to exactly one root.
- Malicious attachment: treat attachment content as untrusted. Engcrate does not execute or automatically preview attachments. The Phase 6 validator and importer enforce the approved JPEG, PNG, GIF, WebP, PDF and UTF-8 plain-text allowlist, a 10 MiB per-file limit, symlink/path restrictions and an aggregate-size warning above 100 MiB. Identification is signature-based/heuristic, not full structural validation. Export deliberately preserves every regular stored attachment byte for byte, including files the validator may flag.
- Corrupt index: index is derived and rebuildable.

## Residual risks
Local malware, compromised OS/user accounts, and a malicious local process concurrently replacing filesystem entries are outside the protection boundary. MCP resolves canonical paths and checks containment before opening files, but the portable standard-library implementation cannot make that check and open atomic on every supported platform; a hostile concurrent local writer may exploit this TOCTOU window. The importer opens the final source-file component without following symlinks on Unix, verifies the opened file identity against the earlier inspection and compares file metadata before/after reading. Parent-directory replacement races and concurrent in-place modifications that evade metadata checks remain local-process residual risks; import is not a filesystem snapshot or source lock. The server is designed to reject static traversal and symlink escapes, not to sandbox a hostile process running as the same user. MCP traversal also stops with an error at 4,096 examined filesystem entries or 32 directory levels.

Export opens source files without following symlinks and, on Unix, traverses directories relative to retained descriptors. It compares source metadata before and after each copy and rejects detected changes before publishing the staged tree. This is change detection, not a filesystem snapshot or a lock: a concurrent writer may modify file contents in ways that metadata checks do not detect. Export therefore does not guarantee a mutually consistent point-in-time view when another process writes to the source tree during export. Non-Unix fallback uses path-based opening and has weaker directory/symlink race protection. The Linux publication path pins the destination parent by descriptor; non-Linux publication retains a path-based race limitation.

Registry read-modify-write operations use an exclusive `std::fs::File::lock` lock on Rust 1.89+, which maps to `flock` on Unix and `LockFileEx` on Windows. Windows runtime behavior is not yet validated. Export syncs copied file contents and the staged directory tree before publication, then syncs the destination parent on Unix. Instance and project publication also syncs their staged directories and parent on Unix. The standard-library directory-sync helper is explicitly a no-op on non-Unix targets, so power-loss durability is not claimed there; even on Unix, filesystem/device guarantees remain outside the application's control.

An authorized MCP client can exfiltrate content it is allowed to read. Secret scanning is heuristic. A user can expose a vault by pushing it to an unsuitable Git remote.

## Current verification
The baseline at `4ceb290` passed 181 tests. The final-audit branch adds tests for non-empty `.gitkeep` rejection, namespaced SVG detection and bounded destination attachment scans; these additions still require owner-run local execution. MCP protocol tests prove there is no write surface; secret-scanner tests prove matched bytes never appear in output.

## Import/export and future migration verification
Phase 6 import verification includes hostile tests for source symlink escape, filename collisions, invalid frontmatter, ambiguous/broken wikilinks, disguised executable and SVG attachments, per-file size limits, aggregate-growth warnings, interrupted installation rollback and journal recovery. Final-audit additions cover namespaced SVG roots, non-empty `.gitkeep` placeholders, destination attachment entry/depth budgets and no-follow opening of the final source-file component. Export verification covers exact-byte publication, source preservation, collisions, symlink and special-file rejection, path overlap, staging failure, and Linux destination-parent replacement. Export source traversal now aborts after 4,096 filesystem entries or 32 directory levels, before building an unbounded inventory. These tests do not prove snapshot consistency against concurrent source writers. Migration interruption and rollback tests belong to the later upgrade work.
