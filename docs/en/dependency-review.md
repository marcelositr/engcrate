# Dependency review: private Linux beta baseline and 1.0 candidate

Status: the sections before **1.0 candidate dependency snapshot** are a historical record of the 0.2 private Linux beta lockfile and its measurements. They are not the current 1.0 dependency inventory. The candidate snapshot at the end of this document is authoritative for `fix/import-recovery-roll-forward`. A documentation/source-text follow-up for `r-efi` remains open for any future non-Linux distribution.

## Direct dependencies

| Dependency | Product use | Decision |
|---|---|---|
| jsonschema | Runtime validation of the checked-in Draft 2020-12 schemas for documents, instance markers and registry data. | Keep. Default features are disabled. Its runtime role and resolved dependency tree were inspected. |
| serde / serde_json | Typed metadata, registry and JSON command/MCP contracts. | Keep. |
| serde_yaml_ng | YAML frontmatter parsing. | Keep. |
| rusqlite 0.40.2 with bundled SQLite | Derived FTS5 search index. | Keep under ADR 0007; exact version is pinned. |
| tempfile | Secure editor scratch file for interactive capture, plus same-filesystem staging directories for atomic project creation and instance initialization. | Keep as a production dependency. It is used by three runtime flows, not only tests. |
| time | UTC RFC3339 timestamps. | Keep. |
| uuid | Stable instance/document identifiers. | Keep. |

No new runtime dependency is introduced by Phase 5.

## tempfile source review

The production CLI imports `tempfile::Builder` in `src/main.rs`. It creates:
- a temporary Markdown file for the configured editor during interactive capture;
- a temporary directory beside the projects directory so a complete project tree can be published with a same-filesystem rename; and
- a temporary directory beside the instance destination so the complete instance can be published with a same-filesystem rename.

All three are runtime operations. The dependency therefore remains under `[dependencies]`. Existing atomic-write code and no-overwrite behavior remain separate controls; this review does not claim tempfile alone makes every filesystem operation atomic.

## jsonschema footprint

The lockfile resolves **115 packages**, including target-specific packages. Cargo metadata reports a license expression for all 115 packages and none with a missing `license` field.

The Linux dependency tree confirms `jsonschema 0.63.2` is a direct runtime dependency. It is required to validate the product's normative Draft 2020-12 schemas. `Cargo.toml` disables its default features. The reverse dependency tree also shows its transitive dependencies, including `referencing`, `jsonschema-value`, `ahash`, and shared utility crates. The feature-tree inspection was performed; it does not provide a controlled measurement of the binary contribution of jsonschema.

Measured Linux beta artifacts:
- Installed from a fresh temporary Cargo home using the private Git branch: **7 min 52 s** end-to-end, including fetching **91 crates / 16.2 MiB** and compiling. This is an installation measurement, not an isolated clean-build duration.
- Release executable: **13,454,224 bytes** (about **12.83 MiB**).
- A later local release build completed incrementally in about **0.226 s**; this was a no-op/incremental build and is not reported as clean-build time.

Do not claim a jsonschema-only binary delta: no controlled comparison build was performed.

## License inventory

The resolved Cargo metadata inventory contains **115 packages; 115 have declared SPDX license expressions and 0 are missing the metadata field**. This confirms metadata completeness, not by itself the legal compatibility of every redistributed package.

Selected findings from the inventory and local registry source inspection:

| Package | Declared license | Inspection |
|---|---|---|
| `jsonschema 0.63.2` | MIT | MIT license file present. |
| `tempfile 3.27.0` | MIT OR Apache-2.0 | MIT and Apache license files present. |
| `libsqlite3-sys 0.38.2` | MIT | Declared license recorded. |
| `foldhash 0.2.0` | Zlib | License file present; used through both `serde_yaml_ng` and `jsonschema`. |
| `unicode-ident 1.0.27` | (MIT OR Apache-2.0) AND Unicode-3.0 | MIT, Apache and Unicode license files present; Unicode-3.0 condition must remain visible in redistribution review. |
| `borrow-or-share 0.2.4` | MIT-0 | License file present. |
| `ryu 1.0.23` | Apache-2.0 OR BSL-1.0 | Apache and Boost/BSL license texts present. |
| `windows-link 0.2.1`, `0.101.0` | MIT OR Apache-2.0 | Both versions are target-specific; both package directories contain MIT and Apache license texts. |
| `r-efi 5.3.0`, `7.2.0` | MIT OR Apache-2.0 OR LGPL-2.1-or-later | Target-specific through `getrandom`; neither downloaded package directory contains a license text file. |

The `--target all` dependency tree identifies the exact paths: `r-efi 5.3.0` is reached through `getrandom 0.3.4` from `jsonschema`; `r-efi 7.2.0` is reached through `getrandom 0.4.4` from `ahash` (used by `jsonschema`), `tempfile`, and `uuid`. `windows-link 0.2.1` is reached through `windows-sys 0.61.2` (including `parking_lot_core` and `rustix` paths); `windows-link 0.101.0` is reached through `windows-sys 0.101.0` via `rustix`/`tempfile`. These packages do not appear in the default Linux target tree, but remain part of the full cross-target lockfile inventory.

The `r-efi` SPDX expression offers permissive alternatives (MIT or Apache-2.0), but the packaged source inspected locally contains no corresponding license text. This is **not a blocker for the private Linux beta**. Before any non-Linux binary distribution, inspect the upstream source/release package and confirm the required license texts and notices are included. Do not treat the declared SPDX expression alone as proof that redistribution packaging is complete.

Other reviewed expressions include permissive MIT/Apache combinations, Apache-2.0, Zlib, BSL-1.0, MIT-0, Unlicense OR MIT, and Apache-2.0 WITH LLVM-exception alternatives. The generated metadata inventory is retained as the basis for a package-by-package notice review; this document does not claim to be a legal opinion.

## Acceptance

- [x] `tempfile` production use traced to three runtime flows; retain as production dependency.
- [x] `jsonschema` runtime purpose and disabled default features documented.
- [x] Cargo.lock committed and product package version aligned to `0.2.0-beta.1`.
- [x] Linux normal/feature dependency trees inspected.
- [x] Fresh Cargo-home installation completed; elapsed time and downloaded crate volume recorded.
- [x] Linux Release executable byte size recorded.
- [x] Cargo metadata inventory generated: 115 packages, 0 missing license expressions.
- [x] Selected direct/transitive license expressions and available license texts inspected.
- [ ] `r-efi` upstream license-text/notice packaging confirmed before any non-Linux distribution.
- [x] Isolated clean Release build measured after `cargo clean`: **6 min 05 s (365.177 s)**.

## 1.0 candidate dependency snapshot

This section supersedes the beta dependency versions above for the `fix/import-recovery-roll-forward` / 1.0 candidate branch. The preceding 115-package inventory and its footprint measurements are historical evidence for the 0.2 beta lockfile; they are not the current 1.0 dependency inventory.

| Dependency | 1.0 candidate resolution | Product use |
|---|---:|---|
| `jsonschema` | 0.63.2 | Runtime validation of Draft 2020-12 schemas. |
| `serde` / `serde_json` | 1.0 line | Typed metadata and JSON contracts; `serde_json::Value` remains the internal metadata representation. |
| `serde-saphyr` | 3.2.0 | YAML frontmatter parsing and serialization. |
| `rusqlite` | 0.41.0 | Derived SQLite FTS5 index. |
| `libsqlite3-sys` | 0.39.1 | Bundled SQLite implementation resolved by rusqlite. |
| `tempfile` | 3.27.0 | Editor scratch files and same-filesystem staging. |
| `libc` | 0.2 line, Unix targets only | Unix filesystem and process primitives; standard-library file locking is used for the cross-platform registry lock. |
| `time` | 0.3 line | UTC RFC3339 timestamps. |
| `uuid` | 1.20 line | Stable instance/document identifiers. |

The candidate declares Rust 1.89 as its MSRV. `serde_yaml_ng` and `unsafe-libyaml` are no longer in the dependency tree. The final `cargo audit` run loaded an advisory database with 1,691 advisories and scanned 130 crate dependencies without reporting an advisory. The lockfile was unchanged by the final Unix-target scoping of the direct `libc` dependency. The current `cargo metadata` package count was not re-measured for this final report, so no new package-total claim is made. The full candidate SPDX/license metadata inventory and local cargo-deny policy results are recorded in the section below.

See [ADR 0011](adr/0011-dependency-refresh-1.0.md) for the decision and its scope. The exact candidate dependency set has been built and tested on Linux; Windows/macOS runtime and packaging checks remain deferred under ADR 0008.

## 1.0 candidate dependency policy and local verification

The `deny.toml` used for the 1.0 candidate remains a local, untracked file and is intentionally not included in the repository. This is a reproducibility/documentation debt, not a claim that the repository contains a policy file. It was checked locally with cargo-deny 0.22.3. The policy includes development dependencies and uses an explicit license allowlist:

- MIT
- Apache-2.0
- Apache-2.0 WITH LLVM-exception
- BSD-2-Clause
- BSD-3-Clause
- Unicode-3.0
- Zlib
- Unlicense

The only candidate-specific license exception is `borrow-or-share 0.2.4`, which declares MIT-0. MIT-0 is not globally allowed. The upstream package's license notice also offers a public-domain dedication/CC0 fallback and independent MIT/Apache-2.0 dual licensing; the exception is limited to the package and version resolved by this lockfile.

Cargo metadata for the candidate lockfile reports 123 package entries: the workspace package plus 122 external packages. All 122 external packages declare license metadata; none are missing the `license` field. This metadata inventory is separate from legal review of the actual license texts and redistribution notices.

Exact owner-run local verification commands and results:

- `cargo audit`: exit status 0; the advisory database contained 1,691 advisories and 130 crate dependencies were scanned without an advisory finding.
- `cargo deny check licenses`: passed.
- `cargo deny check`: advisories, bans, licenses and sources all passed. Five transitive duplicate-package warnings remain visible, as listed above.

The local `deny.toml` policy uses `confidence-threshold = 0.8`, `include-dev = true`, and `unused-allowed-license = "deny"`; its allowlist is MIT, Apache-2.0, Apache-2.0 WITH LLVM-exception, BSD-2-Clause, BSD-3-Clause, Unicode-3.0, Zlib and Unlicense. Its sole version-specific exception is `borrow-or-share 0.2.4` with MIT-0. The file itself is not tracked, so these results depend on the owner's local configuration. Reproducibility debt remains open: either version this policy in a separately approved change or preserve the exact policy text in the project before relying on it for future release gates.

The full cargo-deny check reports five duplicate-package warnings: `getrandom` (0.3.4/0.4.4), `r-efi` (5.3.0/7.2.0), `syn` (2.0.119/3.0.10), `windows-link` (0.2.1/0.101.0), and `windows-sys` (0.61.2/0.101.0). They are transitive, arise from distinct dependency paths and version requirements, and are retained as visible warnings rather than suppressed or forcibly unified. The checks do not report these duplicates as bans or vulnerabilities.

These are owner-run local results; CI was intentionally not run for this audit. The final candidate's Release build and full test suite were rerun after the final source change; see the bilingual Phase 6 report. The outstanding `r-efi` upstream license-text/notice packaging review remains required before any non-Linux binary distribution. This document records dependency metadata and tool results, not a legal opinion.
