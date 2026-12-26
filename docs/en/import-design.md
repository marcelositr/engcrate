# Import design

Status: approved import design. Import and independent export are implemented in the isolated 1.0 candidate branch `fix/import-recovery-roll-forward`. The owner-run Linux suite on the current branch passed 195 tests, with 0 failures and 1 ignored; this is local evidence, not a CI result. Owner release acceptance remains pending. Upgrade/migration is not implemented because no newer content format has been defined.

## Approved destination mapping

The instance layout is closed. Import must not create a new top-level directory or invent a destination outside the approved format.

| Imported content | Destination |
|---|---|
| Identified capture | `inbox/` |
| Project state | `projects/<slug>/state.md` |
| Project decision | `projects/<slug>/decisions/` |
| Generic note with a project | `projects/<slug>/notes/` |
| Generic note without a project | `reference/`, preserving its source-relative directory structure below `reference/` |
| Other reference material | `reference/` |
| Allowed attachments | `attachments/` |

The root-level `notes/` destination is explicitly forbidden. Existing approved directories may contain nested paths; no new top-level instance directory may be introduced.

## Processing pipeline

1. Resolve and validate the source directory and destination instance.
2. Inventory source entries without following symbolic links. Ignore `.obsidian/` and `.git/`.
3. Read Markdown as bounded UTF-8. Identify attachments from actual bytes, never from extension or declared MIME alone.
4. Parse frontmatter. Preserve unknown source frontmatter verbatim in the imported document body and report its keys; do not silently discard it.
5. Classify captures, project states and decisions only when evidence is explicit. Other notes without a project become references.
6. Build the complete destination map before resolving links. Convert only unambiguous wikilinks to relative Markdown links. Preserve unresolved or ambiguous wikilinks and report them; never guess.
7. Build a complete dry-run plan and report imports, conversions, exclusions, collisions, unknown fields, unresolved links and attachment growth.
8. Refuse application if any destination exists or multiple source entries map to one destination. Never overwrite.
9. For explicit `--apply`, stage payloads under `.engcrate/tmp/`, write a recovery journal, install files without clobbering, and verify the result. The source tree is read-only.
10. On a reported failure, remove only files whose bytes still match the transaction's staged payload. Preserve changed files and the journal when rollback cannot be completed.

## CLI contract

- `engcrate import <SOURCE>`: dry-run by default; no destination writes.
- `engcrate import <SOURCE> --json`: machine-readable dry-run report.
- `engcrate import <SOURCE> --apply`: explicit application after planning.
- `engcrate import recover <JOURNAL>`: idempotent roll-forward from a retained transaction journal. It installs verified staged payloads that are still missing and preserves destinations that already match the journal.

The import command never commits or pushes.

## Import scan limits

The source scanner is bounded to 4,096 filesystem entries, 32 directory levels, 500 Markdown files, 1 MiB per Markdown file and 256 MiB total bytes read. Existing destination attachments are also bounded during aggregate-size inspection to 4,096 entries and 32 directory levels. Exceeding a global source or destination inspection budget aborts planning; it does not produce a partial successful import.

## Attachments

Follow [ADR 0010](adr/0010-attachment-policy.md): JPEG, PNG, GIF, WebP, PDF and plain UTF-8 text only; SVG and executable formats are excluded; 10 MiB per file; warn above 100 MiB aggregate without blocking. The detected content controls the stored extension. A mismatching source extension is reported.

## Transaction guarantees and limits

Staging and the version 2 recovery journal support resumable, idempotent roll-forward. Installation is performed file by file with no-clobber semantics. A multi-file tree update is not globally atomic across Linux, macOS and Windows; the implementation must not claim otherwise. Each journal payload record contains its expected byte length and SHA-256 digest. Recovery verifies staged payloads against both values before installation. If a staged payload is absent, recovery accepts that item only when the destination already exists as a regular file and matches the journal's size and digest; otherwise recovery stops without modifying destinations. Changed, conflicting, symlinked or unsafe destinations are never overwritten. Recovery preflights the transaction before installing missing files. If installation is interrupted, the journal and staging area remain available so a later recovery can resume. Staging is removed only after destination verification succeeds. A reported failure can therefore leave a pending journal that must be recovered before normal content operations resume.

## Explicit non-goals

This import design does not cover upgrade/migration, Obsidian plugin behavior, task management, embeddings, MCP writes, automatic Git operations, or new instance directories. The separate `export <DESTINATION> [--apply] [--json]` command is documented in the [CLI command contract](commands.md).
