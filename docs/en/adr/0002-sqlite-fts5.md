# ADR 0002: SQLite FTS5 is a disposable index

Status: Accepted subject to Phase 0 feasibility spike. Date: 2026-12-23.

Context: search should be fast, local, bilingual enough for Portuguese and English, and independent of external services.

Decision: use SQLite FTS5 as a derived index over Markdown text and tags. Never store canonical user content only in SQLite. No embeddings or vector search.

Consequences: index rebuild is mandatory and safe. Product code must handle stale/corrupt indexes and schema versioning. Rust binding and FTS5 must pass Linux/macOS/Windows spike before product implementation.
