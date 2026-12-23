# Disposable FTS5 feasibility spike

This is a throwaway Phase 0 experiment, not product code and not a library. It exists only to prove that Rust can open SQLite with FTS5 on Linux, macOS and Windows, and that the selected tokenizer can match Portuguese text without diacritics while also matching English.

The spike uses rusqlite with `bundled-full`, which builds SQLite from the crate's bundled source and enables FTS5. This avoids relying on a system SQLite build having FTS5 enabled. Dependency rationale: one narrowly scoped binding, bundled SQLite for reproducible feature availability, MIT-compatible licensing; the dependency is not approved automatically for the eventual product.

Run from this directory:
```sh
cargo run
cargo test
```

Expected output includes:
- SQLite FTS5 available: yes
- Accent-insensitive Portuguese query: PASS
- English full-text query: PASS
- SQLite version: a version string

CI runs the smoke on ubuntu-latest, macos-latest and windows-latest and uploads the captured output for each OS. A green run proves only this spike's build/runtime behavior, not production search quality or final dependency selection.

The feasibility result was accepted in the Phase 0 audit. This directory is intentionally retained only as historical, disposable evidence for now; it may be deleted as isolated cleanup. Never move its source or rusqlite dependency into the product core without a separate approved decision.
