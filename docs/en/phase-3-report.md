# Phase 3 report: professional FTS5 search

Status: APPROVED BY MUÇARELO AND OWNER; Phase 3 merged into `main` through PR #5 on 2026-12-23, merge commit `3d15fb310316a5c80653df12830c8ea4879e98cc`. Audited implementation commit: `5854672`.

This report is a historical record of the Phase 3 implementation and its 0.2 beta dependency baseline. The exact `rusqlite 0.40.2` / `libsqlite3-sys 0.38.2` pins recorded below were superseded for the 1.0 candidate by [ADR 0011](adr/0011-dependency-refresh-1.0.md); the Phase 3 results remain valid for the code and lockfile tested at that time.

## Scope delivered

- Disposable SQLite FTS5 index at `.engcrate/index.sqlite`; Markdown remains the sole source of truth.
- Automatic index creation/recovery for missing, corrupt or incompatible regular index files; unsafe symlink/non-regular index paths are rejected.
- Incremental indexing on search, including externally edited Markdown; deleted and newly invalid documents leave the index.
- `search` with human and stable JSON output, project/type filters, documented limits, literal token handling, accent/case-insensitive matching and BM25 field weights.
- `index rebuild` for explicit full regeneration without modifying Markdown.
- Fictional, versioned search corpus and coverage for hostile/empty queries, index recovery, manual edits, and confinement.
- English and Brazilian Portuguese command documentation and this phase report.

## Latest recorded Linux results

Only the latest Release benchmark run is recorded here. Earlier Debug and Release runs are intentionally omitted from this report.

| Measurement | Latest result |
|---|---:|
| Fictional corpus recall@10 | 18/18 = 1.000 |
| Synthetic corpus generation (10,000 Markdown notes) | 199.40 ms |
| Initial index rebuild (10,000 notes) | 1.50 s |
| Search end-to-end p50 (9 real CLI invocations) | 202.94 ms |
| Search end-to-end p95 (9 real CLI invocations) | 218.33 ms |
| Clean Release build | 582.784 s |
| Release executable size | 13 MB (filesystem listing) |
| Executable text + data + bss | 10,178,541 bytes |

The benchmark uses nine real CLI processes and includes process startup, instance resolution, index compatibility checks, incremental filesystem scan and the FTS5 query. With only nine samples, p95 is a small-sample estimate, not a statistically robust service-level guarantee. The timings are specific to this Linux virtualized environment and are not cross-platform claims.

## Test and build evidence

On the final formatted source at `5854672`, Marcelo reported:

- `cargo fmt --all -- --check`: passed.
- `cargo build --release`: passed.
- `cargo test --all-targets -- --nocapture`: passed:
  - 24 library unit tests;
  - 14 CLI E2E tests;
  - 4 golden tests;
  - 2 search E2E tests;
  - 1 write-confinement test;
  - recall evaluation: 18/18 expected matches.
- One manual 10,000-note benchmark test remains marked ignored in the normal suite; it was run separately to obtain the latest measurements above.
- `git diff --check`: passed.
- Branch `phase-3-search` was pushed at `5854672`; working tree was reported clean and local/remote branch aligned.

These are Marcelo's reported local results, not a CI run. GitHub Actions remains paused/manual-only by explicit decision; no workflow was triggered for this phase.

## Measurement environment and dependency cost

- ChromeOS Chromebook, Debian GNU/Linux 13.8 container (Chrostini/KVM), x86_64.
- Intel Celeron N4020, 2 CPUs visible to the container.
- Rust/Cargo 1.100.1.
- `rusqlite 0.40.2`, resolving to `libsqlite3-sys 0.38.2`, with bundled SQLite/FTS5.
- Clean Release build after `cargo clean`: 582.784 seconds real; 975.971 seconds CPU user; 51.006 seconds CPU system.
- Release binary: 13 MB as shown by the filesystem listing; `size` reported text 9,807,253, data 368,584, bss 2,704 bytes (total 10,178,541).

The executable size is the whole Engcrate binary; a Phase 2 baseline size was not captured in the supplied measurements, so no incremental size delta is claimed. Likewise, the clean build time is a single environment measurement, not a controlled comparative build-cost study.

The dependency choice is recorded in ADR 0007: exact `rusqlite 0.40.2`, MIT-compatible Rust crates and public-domain SQLite, bundled to guarantee FTS5 rather than relying on system SQLite compile options. The exact pin has been built on Linux. Windows/macOS proof for this exact dependency is deferred under ADR 0008 until after the owner approves real-world Linux use and later decides to make the repository public; it is not a gate for the current private Linux beta.

## Known limitations and risks

- FTS5 tokenizer `unicode61 remove_diacritics 2` handles case and common diacritics, but does not implement stemming or language-specific morphology.
- At the Phase 3 implementation commit, incremental freshness used modification timestamp and byte length. An external edit preserving both exactly could evade that version's lightweight change detector; `index rebuild` forced a full scan.
- Nine benchmark samples are insufficient for strong tail-latency conclusions.
- The current evidence is Linux-only. The Phase 0 spike's prior cross-platform run does not prove the production `rusqlite 0.40.2` pin on Windows/macOS.
- CI remains paused. No CI result is claimed.

## Acceptance status

Implementation and reported Linux tests meet the phase's functional acceptance targets, including recall@10 >= 0.90 (measured 1.000). The 10,000-note benchmark and dependency/build measurements are documented with their limitations.

**Phase 3 was independently audited and approved by Muçarelo, then merged through PR #5.** Phase 4 proceeded separately and was later approved and integrated through PR #6. GitHub Actions remained paused; neither merge required a CI run.

## Superseding platform decision (2026-12-24)

This historical report records the platform schedule that applied when the phase was completed. ADR 0008 supersedes that schedule: the current private beta is Linux-only. Windows and macOS remain internal long-term product targets, and portability requirements remain mandatory, but no current or imminent support is promised to users. Cross-platform proof and binaries are deferred until the owner approves real-world Linux use and later decides to make the repository public. A complete matrix requires explicit owner authorization.

## Subsequent search-freshness correction (2026-12-25)

The limitation above describes the implementation audited for Phase 3. A later correction changed incremental scanning: each readable managed Markdown candidate is read and fingerprinted on every search. Cached metadata is reused only when modification timestamp, byte length and content fingerprint all match. Therefore, an external edit that preserves timestamp and byte length is still detected. `index rebuild` remains available for explicit full regeneration, but is not required for that case. The trade-off is that unchanged files are still read to verify their content, even though matching files are not reparsed or unnecessarily written back to the index.

