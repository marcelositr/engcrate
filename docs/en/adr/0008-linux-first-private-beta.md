# ADR 0008: Linux-first private beta and deferred cross-platform proof

- Status: Accepted
- Date: 2026-12-24
- Decision owner: Marcelo

## Context

The product's success criterion is sustained daily use by its owner. Attempting to prove all target platforms before the owner has used the product in a real workflow delays the most important validation. The repository is private and GitHub Actions CI is paused by explicit owner decision.

## Decision

1. Phase 5 is a private beta on Linux only. Linux is the only platform offered and validated during this stage.
2. Windows and macOS remain long-term product targets, but this is internal project intent, not a user-facing support promise. Public product documentation must not claim current or imminent support, publish dates, or say "coming soon".
3. Source code must remain portable from the start. Use Rust standard-library path APIs and portable standard-library file locking (the registry uses `File::lock`, available at the declared Rust 1.89 MSRV); do not assume Unix separators, permissions, process/shell behavior or filesystem semantics. Hostile Windows path forms must continue to be tested as input even when tests run on Linux. Unix-specific hardening may be used behind `cfg(unix)` when a safe portable equivalent is unavailable, but core product operations must not be disabled solely because the target is non-Unix.
4. Cross-platform proof, the full Linux/macOS/Windows CI matrix and platform binaries are deferred until after Marcelo approves real-world Linux use and later decides to make the repository public. These steps require explicit owner authorization. This is a sequencing decision, not abandonment of the platform targets.
5. The repository remains private during Phase 5. Preparing community files does not publish the repository or make it public. CI remains paused and must not be dispatched without explicit owner authorization.

## Consequences

- The Phase 5 acceptance gate is installation and end-to-end real use on Linux by the owner, including capture, search and MCP client connection.
- Current support statements are Linux-only. Historical phase reports retain accurate records of what was planned at the time and carry this superseding decision.
- Portability remains an architectural requirement, but no Windows/macOS runtime compatibility claim is made until the deferred proof is completed.
- Public release, crates.io publication, multi-platform distribution and CI matrix execution are outside Phase 5.
