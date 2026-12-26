# Changelog

All notable product changes are recorded here. This project uses product SemVer independently from the Markdown content format and internal search-index schema.

## [1.0.0] — Phase 6 release candidate (pending owner acceptance; not integrated into main)

- Markdown and Obsidian vault import with dry-run planning, explicit apply, conservative recovery, collision protection and attachment handling.
- Independent Markdown-and-attachment export with dry-run planning, explicit publication and no-overwrite destination rules.
- Fail-closed native content creation when managed documents use an unknown or unsupported schema version.
- Expanded compatibility documentation separating product, instance, document, registry and index versions.
- The full local Linux test suite, including Phase 6 hostile cases, passed: 155 passed, 0 failed, 1 manual benchmark ignored. Owner-run evidence and residual limitations are recorded in the [Phase 6 candidate report](docs/en/phase-6-report.md).
- The bilingual documentation review is complete and package metadata is set to `1.0.0`. Local validation and explicit owner release acceptance remain pending. No upgrade/migration command is provided because no newer content format has been defined.

## [0.2.0-beta.1] - 2026-12-25

First private Linux beta candidate.

- Local-first engineering knowledge base using Markdown as canonical content and Git for manual synchronization.
- CLI workflows for instance initialization and selection, capture, projects, decisions, notes, validation, diagnostics and version reporting.
- Local FTS5 search with a rebuildable SQLite index.
- Local read-only MCP server over stdio with eight documented read tools.
- Explicit recovery for a corrupt local instance registry, preserving the original bytes in a unique backup.
- Linux is the only platform offered and validated for this private beta.
- Import, export and upgrade are not included in this release.
