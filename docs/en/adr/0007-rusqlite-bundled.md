# ADR 0007: Bundled rusqlite binding for the derived FTS5 index

Status: Accepted for Phase 3 implementation; Linux proof required before audit. Date: 2026-12-23.

## Context

ADR 0002 selects SQLite FTS5 as a disposable, rebuildable search index, but deliberately did not approve a Rust binding by inertia. The product must keep the Rust 1.88 minimum supported version, provide FTS5 consistently on Linux/macOS/Windows, and avoid depending on optional features in a host system SQLite library.

## Decision

Use the exact rusqlite 0.40.2 release, which resolves to libsqlite3-sys 0.38.2 for non-WASM targets, with:

    rusqlite = { version = "=0.40.2", default-features = false, features = ["bundled"] }

This release line supports the project's Rust 1.88 MSRV. The newer 0.44 line requires Rust 1.89, so adopting it would silently change the project's compatibility contract. Pinning the selected version makes the build choice explicit; a later upgrade requires review of MSRV, FTS5 availability, licenses and measured binary/build costs.

The bundled feature compiles SQLite with the application rather than relying on a system SQLite whose FTS5 compile option may be disabled or whose version may differ. The v0.40.2 libsqlite3-sys build script explicitly passes `-DSQLITE_ENABLE_FTS5` to the C compiler. Default rusqlite features are disabled; only the bundled SQLite path is enabled.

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

The original disposable Phase 0 spike used `rusqlite = 0.32` with `bundled-full`. GitHub Actions run #23 passed the FTS5 smoke test on Linux, macOS and Windows, including the Portuguese `cafe` / `Café` match and an English `deployment` query. This is evidence that the FTS5 design and Rust binding approach are feasible across the three target platforms; it is not evidence that the exact production pin 0.40.2 has already been built on all three.

Phase 3 therefore does not reuse the spike as product code or treat its dependency choice as pre-approved. The production pin is justified separately above. The exact 0.40.2 build is being proven locally on Linux for this phase; Windows/macOS validation of this exact pin remains a pre-beta matrix item. The earlier cross-platform spike does not waive that remaining proof.

## Cost and proof

Bundling SQLite adds a native C compilation step and is expected to increase build time and executable size compared with the existing binary. Those costs must be measured rather than guessed:

1. Build the Phase 2 baseline from main in release mode and record the executable byte size.
2. Build this Phase 3 branch in release mode and record the executable byte size.
3. Record clean-build duration and repeat-build duration on the same Linux machine.
4. Run the FTS5 availability, accent, search corpus and 10,000-note benchmark tests.

No build-time, executable-size, recall or latency result is asserted by this ADR. Those measurements belong in the final Phase 3 report after Marcelo's local Linux proof. The Phase 0 evidence is recorded in [the Phase 0 report](../phase-0-report.md), run #23. The exact 0.40.2 binding has not yet been proven on Windows/macOS; portable code is required and the cross-platform matrix remains a pre-beta requirement.
