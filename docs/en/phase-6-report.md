# Phase 6 report: Markdown import and independent export

Date: 2026-12-26  
Branch: `fix/import-recovery-roll-forward` (based on the reviewed `audit/final-code-docs` candidate)  
Product version: `1.0.0` candidate; integrated `main` remains `0.2.0-beta.1`  
Status: **FINAL CODE AUDIT IN PROGRESS; LATEST IMPORT RECOVERY TESTS PASS; RELEASE ACCEPTANCE PENDING**

## Scope and decisions

Phase 6 adds generic Markdown and Obsidian-vault import, independent Markdown-and-attachment export, compatibility safeguards, hostile testing, and bilingual release documentation.

The migration criterion was explicitly removed from Phase 6 and 1.0 acceptance with the owner's approval. Instance and document formats remain at version 1; no newer source-to-target content transition exists. The SQLite search index is derived and rebuildable. A future incompatible format change must deliver a real migration design, dry-run, per-file report and diff, recoverable backup, atomic application, verification, and rollback before that format is released. No placeholder `upgrade` command is provided.

The candidate changes remain isolated on the private `fix/import-recovery-roll-forward` branch, based on the reviewed `audit/final-code-docs` candidate. They have not been integrated into `main`. The repository remains private, and GitHub Actions CI remains paused by explicit owner decision.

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
- Uses staging and a recovery journal for rollback on ordinary apply failures and idempotent roll-forward after interrupted publication. The source tree remains read-only.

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

The owner ran the full local validation suite on Linux at baseline commit `4ceb290`, after the `.gitkeep` import/export correction. This is historical baseline evidence, not the result for the latest recovery patch:

| Check | Result |
|---|---:|
| Unit tests | 97 passed |
| CLI E2E | 33 passed |
| Golden tests | 4 passed |
| Import E2E | 23 passed |
| MCP E2E | 21 passed |
| Search E2E | 2 passed, 1 ignored (manual 10,000-note benchmark) |
| Write-confinement E2E | 1 passed |
| **Total** | **181 passed, 0 failed, 1 ignored** |
| `cargo fmt --all -- --check` | Passed |
| `git diff --check` | Passed |

This 181-test result is baseline evidence for commit `4ceb290`. On the final-audit candidate, `cargo test --all-targets` later passed with 189 passed, 0 failed and 1 ignored before the final roll-forward recovery patch. After that patch, the owner ran `cargo test --lib import::tests`: 32 passed, 0 failed. The full all-targets suite was not rerun after this narrow recovery change. No CI result is claimed.

## External MCP Inspector baseline

On the 1.0 candidate baseline before the final-audit branch, the owner completed the MCP Inspector handshake and exercised all eight advertised tools. Every call returned `isError: false`; all tools were annotated read-only, and responses carried the untrusted-instance-data boundary marker. Inspector strict mode reported zero errors and two portability warnings: the optional `project` and `types` input properties use valid JSON Schema union types (`["string","null"]` and `["array","null"]`). Some clients that implement only a restricted single-type schema subset may reject or ignore those constraints. This is a client-compatibility warning, not an invalid JSON Schema result. The Inspector run was repeated after the final-audit changes and before the later import-recovery-only roll-forward patch; that patch did not change MCP code. Strict mode reported 0 errors and the same 2 valid-schema portability warnings. All eight tool calls succeeded; negative checks for traversal, reserved directories, secret-bearing files and symlinks outside the instance were blocked without exposing secret contents.

## Final audit changes (2026-12-26)

The current isolated candidate adds nine regression tests, including the import-recovery regression, and the following corrections to the previously validated baseline. The full suite and targeted post-fix results are recorded above; CI was intentionally not run:

- Validation ignores `.gitkeep` only when it is an empty placeholder. Non-empty placeholders are rejected in managed content and attachments.
- SVG detection also rejects XML root elements using a namespace prefix.
- Export source inventory is iterative and bounded to 4,096 filesystem entries and 32 directory levels, preventing unbounded recursion and inventory growth.
- Managed Markdown validation now traverses directories iteratively rather than recursively; a deep-tree regression test covers 80 nested directories without imposing a new native-vault depth cap.
- Import inspection of pre-existing destination attachments is bounded to 4,096 entries and 32 directory levels. Source scanning retains its separate 4,096-entry, 32-level, 500-Markdown-file, 1 MiB-per-Markdown-file and 256 MiB total-read limits.
- On Unix, import opens the final source-file component with `O_NOFOLLOW`, compares the opened file identity with the earlier metadata inspection and checks metadata before/after reading. Parent-directory replacement races and in-place modifications that evade metadata checks remain local-process residual risks; import is not a filesystem snapshot.
- Registry updates use Rust 1.89 standard-library `File::lock`, replacing the prior Unix-only lock implementation. This provides the standard library's Unix and Windows lock backends. The concurrent-registration E2E test is no longer Unix-gated and can run on all platforms; Windows/macOS runtime validation has still not been performed.
- Export syncs copied file contents and the staged directory tree before publication, then syncs the destination parent on Unix. Instance and project publication sync their staged directories and parent on Unix. Directory syncing is explicitly a no-op on non-Unix targets, so no power-loss durability guarantee is claimed there.

Owner-run checks also confirmed: `cargo fmt --all` and the targeted import test suite passed after the recovery patch; the earlier full candidate run had 189 passed, 0 failed and 1 ignored. The release build, `cargo audit` (123 dependencies, no findings), `cargo deny check` (all four checks passed, with five visible transitive duplicate-package warnings), isolated 1.0.0 installation, Markdown link scan (100 files/134 links/0 problems), and MCP Inspector checks were completed before the final recovery-only patch. No CI result is claimed.


## Security properties and residual limitations

- Import installation is file-by-file and no-clobber, not globally atomic across a multi-file tree. If a process stops after publishing a destination but before recording it in the journal, recovery uses the complete journal plan to roll forward idempotently: matching destinations are preserved, missing destinations are installed after a full preflight, and conflicting, symlinked or unsafe destinations block recovery without being overwritten. Every staged payload must exist: the journal is written only after all payload files and the staging directory have been synced. A missing payload blocks recovery and preserves the staging area and all destinations. The staging area is removed only after destination verification.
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

This report records the Phase 6 / 1.0 candidate; it does not declare a 1.0 release or close the phase. The bilingual documentation has been cross-reviewed and corrected on this branch. Remaining gates are:

1. The latest import-recovery change has passed its focused regression suite (32/32 import tests); the complete 1.0 candidate suite passed before that narrow change (189 passed, 0 failed, 1 ignored). The release build and dependency checks were also completed before the recovery-only patch.
2. Obtain the owner's explicit acceptance before integrating the candidate into `main` or taking any release/publication action. No merge, release or publication is implied by this report.

No migration implementation is a release gate.