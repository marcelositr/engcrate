# Dependency review for the private Linux beta

Status: source-level review completed; local footprint and full license inventory still require owner-run Linux measurements.

## Direct dependencies

| Dependency | Product use | Decision |
|---|---|---|
| jsonschema | Runtime validation of the checked-in Draft 2020-12 schemas for documents, instance markers and registry data. | Keep. Default features are disabled. Its resolved dependency footprint and binary/build cost must be measured locally. |
| serde / serde_json | Typed metadata, registry and JSON command/MCP contracts. | Keep. |
| serde_yaml_ng | YAML frontmatter parsing. | Keep. |
| rusqlite 0.40.2 with bundled SQLite | Derived FTS5 search index. | Keep under ADR 0007; exact version is pinned. |
| tempfile | Secure editor scratch file for interactive capture and same-filesystem staging directory for atomic project creation. | Keep as a production dependency. It is used by runtime code, not only tests. Moving it to dev-dependencies would break these flows. |
| time | UTC RFC3339 timestamps. | Keep. |
| uuid | Stable instance/document identifiers. | Keep. |

No new runtime dependency is introduced by Phase 5.

## tempfile source review

The production CLI imports tempfile::Builder in src/main.rs. It creates:
- a temporary Markdown file for the configured editor during interactive capture; and
- a temporary directory beside the projects directory so a complete project tree can be published with a same-filesystem rename.

Both are runtime operations. The dependency therefore remains under [dependencies]. The existing atomic-write code and no-overwrite behavior remain separate controls; this review does not claim tempfile alone makes every filesystem operation atomic.

## jsonschema footprint

The lockfile resolves 115 packages in total, including target-specific packages. jsonschema is a runtime dependency because the product validates its normative Draft 2020-12 schemas. Cargo.toml disables its default features, avoiding optional resolver capabilities not required by the product.

The package count is not a binary-size measurement. Record the following on the clean Linux beta checkout before closing this review:
- cargo tree -e normal -i jsonschema
- cargo tree -e features -i jsonschema
- cargo build --release --locked, including elapsed time
- stat byte size of target/release/engcrate

Do not claim a jsonschema-only binary delta unless a controlled comparison build is performed and its exact source changes are recorded.

## License inventory

The lockfile alone does not contain license expressions. Generate the complete resolved package/license inventory from Cargo metadata on Linux, including target-specific packages, and review every expression for MIT compatibility. Record packages with missing, ambiguous or incompatible license metadata instead of assuming a license.

Suggested metadata source: cargo metadata --format-version 1 --locked. No license conclusion is made here until the resolved inventory is reviewed. Direct dependency license statements in ADR 0007 remain scoped to those named crates and do not substitute for the transitive inventory.

## Acceptance

- [x] tempfile production use traced to two runtime flows; retain as production dependency.
- [x] jsonschema runtime purpose and disabled default features documented.
- [x] Cargo.lock committed and product package version aligned to 0.2.0-beta.1.
- [ ] Linux dependency-tree and release footprint measurements recorded.
- [ ] Full direct/transitive license inventory reviewed for MIT compatibility.
