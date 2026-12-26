# Changelog

All notable product changes are recorded here. This project uses product SemVer independently from the Markdown content format and internal search-index schema.

## [1.0.0-beta.1] - 2026-12-26

First beta release of the integrated Phase 6 product.

- Markdown and Obsidian vault import with dry-run planning, explicit apply, conservative recovery, collision protection and attachment handling.
- Independent Markdown-and-attachment export with dry-run planning, explicit publication and no-overwrite destination rules.
- Fail-closed native content creation when managed documents use an unknown or unsupported schema version.
- Bounded import and export filesystem traversal; iterative managed-content validation; hardened source-file opening and change detection.
- Version 2 roll-forward import recovery with payload size and SHA-256 verification; pending recovery blocks normal content readers and writers.
- Local read-only MCP server over stdio and 12 Unix man pages in English and Brazilian Portuguese.
- Linux validation: 194 tests passed, 0 failed, 1 ignored; Release build passed; dependency audit passed.
- Linux is the only platform validated for this beta. Windows and macOS runtime validation remain deferred.

## [1.0.0] — Phase 6 release candidate (historical heading; superseded by beta.1)

- Markdown and Obsidian vault import with dry-run planning, explicit apply, conservative recovery, collision protection and attachment handling.
- Independent Markdown-and-attachment export with dry-run planning, explicit publication and no-overwrite destination rules.
- Fail-closed native content creation when managed documents use an unknown or unsupported schema version.
- Expanded compatibility documentation separating product, instance, document, registry and index versions.
- Bounded import and export filesystem traversal; iterative managed-content validation; hardened source-file opening and change detection.
- Attachment validation now rejects non-empty `.gitkeep` placeholders and namespaced SVG roots; only empty `.gitkeep` files are ignored.
- Portable registry file locking and additional file/directory synchronization for publication on Unix.
- The `phase-6-1.0` baseline at commit `4ceb290` passed the owner-run Linux suite: 181 passed, 0 failed, 1 ignored. Additional code fixes from the final audit are isolated in `audit/final-code-docs` and await local revalidation. Baseline evidence and residual limitations are recorded in the [Phase 6 candidate report](docs/en/phase-6-report.md).
- The bilingual candidate documentation has been reviewed and corrected; the final audit branch still requires owner-run local revalidation and explicit release acceptance. No upgrade/migration command is provided because no newer content format has been defined.

## [0.2.0-beta.1] - 2026-12-25

First private Linux beta candidate.

- Local-first engineering knowledge base using Markdown as canonical content and Git for manual synchronization.
- CLI workflows for instance initialization and selection, capture, projects, decisions, notes, validation, diagnostics and version reporting.
- Local FTS5 search with a rebuildable SQLite index.
- Local read-only MCP server over stdio with eight documented read tools.
- Explicit recovery for a corrupt local instance registry, preserving the original bytes in a unique backup.
- Linux is the only platform offered and validated for this private beta.
- Import, export and upgrade are not included in this release.
