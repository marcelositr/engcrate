# ADR 0007: Bundled rusqlite binding for the derived FTS5 index

Status: Accepted; Phase 3 independently audited by Muçarelo and integrated into main through PR #5 (merge commit `3d15fb310316a5c80653df12830c8ea4879e98cc`). Exact dependency built on Linux. Date: 2026-12-23.

## Historical scope

This ADR records the exact dependency decision for the Phase 3 / 0.2 beta baseline. Its production pins are superseded for the 1.0 candidate by [ADR 0011](0011-dependency-refresh-1.0.md). The historical measurements and platform proof below remain records of that earlier dependency set.

## Context

ADR 0002 selects SQLite FTS5 as a disposable, rebuildable search index, but deliberately did not approve a Rust binding by inertia. The product must keep the Rust 1.88 minimum supported version, provide FTS5 consistently on Linux/macOS/Windows, and avoid depending on optional features in a host system SQLite library.

## Decision

Use the exact rusqlite 0.40.2 release, which resolves to libsqlite3-sys 0.38.2 for non-WASM targets, with:

    rusqlite = { version = "=0.40.2", default-features = false, features = ["bundled"] }

This release line supports the project's Rust 1.88 MSRV. The newer 0.44 line requires Rust 1.89, so adopting it would silently change the project's compatibility contract. Pinning the selected version makes the build choice explicit; a later upgrade requires review of MSRV, FTS5 availability, licenses and measured binary/build costs.

The bundled feature compiles SQLite with the application rather than relying on a system SQLite whose FTS5 compile option may be disabled or whose version may differ. The libsqlite3-sys 0.38.2 build script, resolved by rusqlite 0.40.2, explicitly passes `-DSQLITE_ENABLE_FTS5` to the C compiler. Default rusqlite features are disabled; only the bundled SQLite path is enabled.

## Dependency and license review

- rusqlite is an actively maintained Rust binding with subsequent upstream releases; 0.40.2 is selected for MSRV compatibility, not because it is the newest release.
- rusqlite and libsqlite3-sys use MIT-compatible licensing.
- SQLite itself is in the public domain.
- The dependency provides the Rust/SQLite boundary and the required FTS5 engine. File traversal, Markdown parsing, metadata extraction, fingerprinting, validation and query-option parsing remain in the existing code or Rust standard library.
- Using system SQLite was rejected because FTS5 availability and version are not consistently guaranteed across developer machines and target platforms.

Upstream references:
- https://crates.io/crates/rusqlite/0.40.2
- https://github.com/rusqlite/rusqlite/releases/tag/0.40.2
- https://github.com/rusqlite/rusqlite/blob/v0.40.2/Cargo.toml
- https://github.com/rusqlite/rusqlite/blob/v0.40.2/libsqlite3-sys/build.rs
- https://github.com/rusqlite/rusqlite/tree/master/libsqlite3-sys

## Relationship to the Phase 0 spike

The original disposable Phase 0 spike used `rusqlite = "0.32"` with `bundled-full`. GitHub Actions run #23 passed the FTS5 smoke test on Linux, macOS and Windows, including the Portuguese `cafe` / `Café` match and an English `deployment` query. This is evidence that the FTS5 design and Rust binding approach are feasible across the three target platforms; it is not evidence that the exact production pin 0.40.2 has already been built on all three.

Phase 3 therefore does not reuse the spike as product code or treat its dependency choice as pre-approved. The production pin is justified separately above. The exact 0.40.2 build was proven locally on Linux for Phase 3. Windows/macOS validation of this exact pin is deferred under ADR 0008 until after the owner approves real-world Linux use and later decides to make the repository public. The earlier cross-platform spike does not waive that remaining proof.

## Cost and proof

Bundling SQLite adds a native C compilation step and is expected to increase build time and executable size compared with the existing binary. Those costs were measured on Marcelo's Linux container. The clean Release build took 582.784 seconds real (975.971 seconds user CPU, 51.006 seconds system CPU). The resulting executable was listed as 13 MB; `size` reported text 9,807,253, data 368,584 and bss 2,704 bytes (10,178,541 total). The latest 10,000-note Release benchmark generated the corpus in 199.40 ms, rebuilt the index in 1.50 s, and measured end-to-end search p50 202.94 ms / p95 218.33 ms over nine real CLI invocations. Recall@10 was 18/18 (1.000).

A Phase 2 baseline executable size was not captured, so no incremental binary-size delta is claimed. The nine-sample p95 is a small-sample estimate. Full environment, test evidence and limitations are recorded in the [Phase 3 report](../phase-3-report.md). The exact dependency has only been built on Linux. Windows/macOS proof for this exact pin is deferred under ADR 0008 until after the owner approves real-world Linux use and later decides to make the repository public; it is not a pre-beta gate for the current private Linux beta. The Phase 0 evidence is recorded in [the Phase 0 report](../phase-0-report.md), run #23. Portable code remains mandatory, but no Windows/macOS runtime claim is made.
