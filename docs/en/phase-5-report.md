# Phase 5 report: private Linux beta

Date: 2026-12-25  
Product version: `0.2.0-beta.1`  
Branch: `phase-5-private-beta-linux`  
Status: **READY FOR OWNER'S PRIVATE DAILY-USE EVALUATION; PHASE NOT YET CLOSED**

## Scope and delivery

Phase 5 prepares a private Linux beta without publishing the repository, enabling CI, adding runtime dependencies, or claiming Windows/macOS support.

Delivered on this branch:

- Linux installation guide for a fresh Cargo environment, private Git installation, local checkout installation, and release build.
- First-use guide covering initialization, capture, projects, decisions, search, validation, doctor, registry recovery, MCP configuration, and manual Git synchronization.
- Private-beta version `0.2.0-beta.1` and bilingual changelogs.
- Community contribution, conduct, security, support, issue, and pull-request files prepared but not published.
- Portuguese equivalents for normative format, command, MCP, compatibility, threat-model, ADR, and phase-report documentation, with the documented exceptions in the Portuguese overview.
- Dependency review, including the runtime justification for `tempfile`, the role and feature configuration of `jsonschema`, the 115-package Cargo license metadata inventory, and measured Linux installation/binary footprint.
- Explicit registry recovery command and fail-closed handling for inaccessible, missing, malformed, symlink, and non-regular registry paths.

No new runtime dependency was introduced. The repository remains private. GitHub Actions CI remains paused and was not dispatched.

## Linux verification evidence

The owner ran the complete local suite on Linux:

| Check | Result |
|---|---:|
| Unit tests | 32 passed |
| CLI E2E | 20 passed |
| Golden tests | 4 passed |
| MCP E2E | 13 passed |
| Search E2E | 2 passed, 1 ignored (manual 10,000-note benchmark) |
| Write-confinement E2E | 1 passed |
| **Total** | **72 passed, 0 failed, 1 ignored** |
| `cargo fmt --all -- --check` | Passed |
| `cargo build --release --locked` | Passed; reported run completed in 55.09 s |
| `git diff --check` | Passed |

The clean installation test used a fresh temporary Cargo home and installed from the private branch. It completed in **7 min 52 s**, including **91 crates / 16.2 MiB** downloaded. This is an end-to-end installation duration, not an isolated clean-build measurement. The installed binary reported `Engcrate 0.2.0-beta.1`, content format 1, and index schema 2.

### First-use workflow

A disposable instance was initialized and exercised with capture, project creation, decision creation, search, project status, validation, and doctor. The interactive editor path was subsequently tested successfully:

- Capture created `inbox/2026-12-25-teste-de-captura-interativa-do-engcrate.md`.
- Validation checked four Markdown files and passed.
- CLI search returned the captured note.

No personal notes were placed in the product repository or test fixtures.

### External MCP client verification

The official MCP Inspector CLI was used as an external MCP client against the installed beta binary over stdio, with the modern protocol era selected.

- `tools/list` discovered exactly the eight documented read-only tools.
- `tools/list --strict` reported **0 errors and 2 portability warnings**.
- `tools/call` successfully invoked `search_notes` and returned the interactive capture as structured content.
- Tool annotations reported read-only, non-destructive, idempotent behavior and no open-world access.

The two Inspector warnings concern nullable JSON Schema unions in `search_notes.project` and `search_notes.types`. The schemas are valid JSON Schema. The warnings describe portability to clients that accept only a narrower single-`type` schema dialect; they are not protocol or invocation failures. The contract was not weakened or changed to silence the warnings.

## Registry failure handling review

Code review confirmed that registry loading treats only `NotFound` from `symlink_metadata` as an absent registry. Other inspection errors fail; read errors also fail. The doctor conservatively reports the registry as present when inspection fails. Recovery requires an existing regular non-symlink file whose bytes can be read but fail registry parsing/validation. It refuses missing, valid, symlink, directory, and unreadable registry paths. Backup creation is exclusive and byte-for-byte; the registry is re-read before atomic replacement to detect intervening changes.

The Linux E2E suite includes a dangling-registry-symlink case and passed. A separate E2E test with an inaccessible parent directory was not run; that branch is covered by the reviewed error handling but is not claimed as directly exercised.

## Dependency and distribution boundaries

- `tempfile` remains a production dependency because interactive capture and atomic project staging use it at runtime.
- `jsonschema` remains a direct runtime dependency for Draft 2020-12 schema validation; its default features are disabled.
- Cargo metadata reported 115 locked packages with declared license expressions and none missing the metadata field.
- The Linux Release executable measured 13,454,224 bytes (about 12.83 MiB).
- The isolated clean Release build duration was not measured; the recorded 55.09 s build must not be represented as a controlled clean-build benchmark.
- The downloaded `r-efi` package directories lacked license text files despite their SPDX alternatives. This is not a blocker for the current Linux-only beta; upstream license-text and notice packaging must be verified before any future non-Linux binary distribution.

## Platform, privacy, and release status

- Linux is the only platform offered and validated for this private beta.
- Windows/macOS runtime tests, cross-platform CI, and platform binaries remain deferred.
- The repository remains private; no public release, crates.io publication, or domain action occurred.
- CI remained paused; no workflow was dispatched.
- Git synchronization remains manual. Engcrate does not commit or push on the owner's behalf.
- MCP remains local stdio and read-only.

## Remaining acceptance boundary

The technical preparation and the documented Linux verification are complete enough to begin the owner's private daily-use evaluation. Phase 5 is **not declared closed** by this report: closure requires the owner to use the beta in real work and explicitly approve that experience.

The clean-build timing, direct inaccessible-parent E2E, and `r-efi` redistribution review remain recorded limitations. The latter is relevant only before future non-Linux distribution; none is silently represented as completed.
