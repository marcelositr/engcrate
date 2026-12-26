# Phase 6 report: Markdown import and independent export

Date: 2026-12-25  
Branch: `phase-6-1.0`  
Product version at audit: `0.2.0-beta.1`  
Status: **TECHNICAL CANDIDATE DOCUMENTED; 1.0 RELEASE GATES NOT YET CLOSED**

## Scope and decisions

Phase 6 adds generic Markdown and Obsidian-vault import, independent Markdown-and-attachment export, compatibility safeguards, hostile testing, and bilingual release documentation.

The migration criterion was explicitly removed from Phase 6 and 1.0 acceptance with the owner's approval. Instance and document formats remain at version 1; no newer source-to-target content transition exists. The SQLite search index is derived and rebuildable. A future incompatible format change must deliver a real migration design, dry-run, per-file report and diff, recoverable backup, atomic application, verification, and rollback before that format is released. No placeholder `upgrade` command is provided.

The candidate remains on the private `phase-6-1.0` branch. It has not been integrated into `main`. The repository remains private, and GitHub Actions CI remains paused by explicit owner decision.

## Delivered behavior

### Import

- Accepts a generic Markdown directory or Obsidian vault; `.obsidian/` and `.git/` are ignored.
- Dry-run is the default. Applying changes requires explicit `--apply`.
- Inventories source entries without following symbolic links and identifies attachments from their bytes rather than trusting extensions or MIME metadata.
- Preserves unknown source frontmatter in the imported document body and reports its keys.
- Classifies captures, project states, and decisions only when evidence is explicit; generic notes without a project become references.
- Resolves wikilinks only when unambiguous. Broken and ambiguous links are preserved and reported, never guessed.
- Reports imported, converted, excluded, colliding, unresolved, and unknown-metadata entries, plus attachment warnings.
- Refuses existing destinations and destination collisions. It never overwrites user content.
- Uses staging and a recovery journal for controlled rollback. The source tree remains read-only.

### Export

- Produces an independent Markdown-and-attachment tree that can be read without Engcrate.
- Dry-run is the default and does not create the destination.
- The destination parent must already exist. The destination itself must be absent or an existing empty directory; non-empty destinations are refused.
- Preserves Markdown and attachment bytes and portable relative links; the source instance is not modified.
- Does not overwrite an earlier export.

### Compatibility and attachments

- Unknown or unsupported instance-marker formats fail validation. Unknown or missing document schema versions fail validation and block native content-creation writes.
- Product, instance, document, registry, and search-index versions are independent.
- Import and validation enforce the approved attachment identification policy: JPEG, PNG, GIF, WebP, PDF, and UTF-8 plain text; 10 MiB per file; aggregate warning above 100 MiB. Identification is signature-based/heuristic, not full structural validation.
- Export deliberately preserves every regular attachment already stored, byte for byte, including legacy or disallowed files that validation may flag. The aggregate threshold remains a warning, not a blocker.
- Migration is not applicable to this release because no incompatible content-format transition exists.

## Linux verification evidence

The owner ran the local validation suite on Linux after pulling commit `0c1149c`:

| Check | Result |
|---|---:|
| Unit tests | 82 passed |
| CLI E2E | 31 passed |
| Golden tests | 4 passed |
| Import E2E | 17 passed |
| MCP E2E | 18 passed |
| Search E2E | 2 passed, 1 ignored (manual 10,000-note benchmark) |
| Write-confinement E2E | 1 passed |
| **Total** | **155 passed, 0 failed, 1 ignored** |
| `cargo fmt --all -- --check` | Passed |
| `git diff --check` | Passed |

The subsequent commit `a4d83c4` changed only `docs/en/threat-model.md). The owner pulled it successfully and reported no output from `git status --short`. No rebuild was required for that documentation-only change. No CI result is claimed.

## Security properties and residual limitations

- Import installation is file-by-file and no-clobber, not globally atomic across a multi-file tree. If a process stops after installing a destination but before recording it in the journal, recovery cannot prove ownership and leaves that file for manual inspection. Recovery removes only recorded installed files whose bytes still match the staged payload; changed or unrecognized files are preserved.
- Import and MCP path checks reject static traversal and symlink escapes. Portable path-based checks cannot eliminate every TOCTOU race against a malicious concurrent local process running as the same user.
- Export checks source metadata before and after each copy, but this is change detection, not a filesystem snapshot or lock. A concurrent writer may produce a source tree that is not a mutually consistent point-in-time view, including changes that metadata checks do not detect.
- On Unix, export traverses source directories relative to retained descriptors. The non-Unix fallback uses path-based opening and has weaker directory/symlink race protection. Linux publication pins the destination parent by descriptor; non-Linux publication retains a path-based race limitation.
- Export requires an existing destination parent and refuses a non-empty destination.
- Attachment identification is heuristic/signature-based, not full image/PDF structural validation. Export preserves regular stored attachments regardless of the import allowlist.
- Secret scanning is heuristic. An authorized MCP client can read and exfiltrate content it is permitted to access. MCP is read-only, local stdio, and exposes exactly eight read tools; it is not a sandbox against shell access or another process running as the same user.
- Linux is the only platform validated for this candidate. Windows/macOS runtime proof and cross-platform CI are deferred. CI remains paused.

## Deliberate exclusions

No public repository, crates.io publication, domain action, platform binaries, Windows/macOS support promise, automatic Git commits or pushes, hosted synchronization, telemetry, embedded AI, embeddings, task manager, MCP write tools, or Engcrate-hosted service is delivered by Phase 6.

## Remaining release gates

This report records the Phase 6 candidate; it does not declare a 1.0 release or close the phase. The final bilingual documentation consistency review for the Phase 6 core documents is complete, and the reviewed internal links resolve. Remaining gates are:

1. Update product version metadata and the lockfile coherently for the approved 1.0 candidate, without changing content-format or index versions unnecessarily.
2. Re-run the owner's local formatting, test, and diff checks after any non-documentation change; do not claim results not run.
3. Obtain the owner's explicit acceptance before integrating the branch into `main` or taking any release/publication action.

No migration implementation is a release gate.