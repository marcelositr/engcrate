# ADR 0011: dependency refresh for the 1.0.0-beta.1 release

- Status: Accepted for the 1.0.0-beta.1 release
- Date: 2026-12-26
- Decision owner: Marcelo
- Supersedes: the exact production dependency pins recorded in ADR 0007 for the 1.0.0-beta.1 release only

## Context

ADR 0007 records the production dependency choice made for the Phase 3 / 0.2 beta baseline. The 1.0.0-beta.1 release requires a refreshed SQLite binding and YAML parser. The prior `libsqlite3-sys 0.38.2` release was affected by the advisory tracked as RUSTSEC-2026-0459 / CVE-2026-119375. The old YAML dependency also brought the `unsafe-libyaml` implementation into the dependency tree.

## Decision

The 1.0.0-beta.1 release uses:

- `rusqlite = "=0.41.0"`, with default features disabled and `bundled` enabled.
- `libsqlite3-sys 0.39.1`, resolved by the selected rusqlite release.
- `serde-saphyr = "=3.2.0"`, with default features disabled and serialization/deserialization enabled.
- Rust 1.89 as the package MSRV, matching the `rust-version` declaration.

The old `serde_yaml_ng` dependency and `unsafe-libyaml` are removed. SQLite remains bundled with FTS5 enabled. The internal metadata representation remains `serde_json::Value`; the parser and serializer preserve the established frontmatter contract, including strict boolean handling, leading-zero numeric strings, duplicate-key rejection, merge-key support and rejection of unsupported tags.

This ADR updates the dependency choice for the 1.0.0-beta.1 release. It does not rewrite the historical Phase 3 decision or claim that the new exact dependency set has been validated on Windows or macOS.

## Verification record

The `1.0.0-beta.1` lockfile records the resolved dependency set. The owner ran `cargo audit` against the current tree: 130 crate dependencies were scanned without reporting an advisory. The exact selected dependencies were built and tested on Linux. Windows/macOS runtime and packaging proof remain deferred under ADR 0008.

## Consequences

- The 1.0.0-beta.1 release requires Rust 1.89 or newer.
- Future SQLite or YAML dependency changes require a new review of MSRV, FTS5 behavior, parser compatibility, licenses, security advisories and build cost.
- Dependency inventory counts are tied to a specific lockfile revision and must not be presented as timeless package counts.
