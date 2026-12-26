# Engcrate — 24 approved product decisions

- **Status:** Normative and approved
- **Decision owner:** Marcelo
- **Approval date:** 2026-12-23
- **Canonical language:** English for product, command, directory and code identifiers; this document is also maintained in Brazilian Portuguese.

This document is the durable repository record of the 24 product decisions approved by Marcelo on 2026-12-23. It is part of the Engcrate 1.0 contract. It supersedes informal summaries and conversation context. Historical ADRs remain valid unless a later accepted ADR explicitly changes them. In particular, ADR 0008 controls the platform-validation sequence.

## The 24 decisions

1. **Product name.** The product and command are named `engcrate`. The alternatives `brainbox`, `knowbox` and `engbox` were discarded because of naming collisions. Perform a final name-availability check before any public release.
2. **Canonical language.** English is canonical for product identifiers, commands, directory names and source code. Complete documentation must also be available in Brazilian Portuguese.
3. **License and ownership.** The software is MIT-licensed. The contents of notes belong to their user.
4. **Implementation.** Rust and a single binary are the chosen implementation. The accepted trade-offs are a steeper learning curve and slower compilation.
5. **Platforms.** The intended platform scope is Linux, macOS and Windows. ADR 0008 changes the validation sequence: cross-platform proof happens only after real-world use and the later repository-opening decision. Code must remain portable from the start. Documentation must not promise platform support before it is validated and approved.
6. **MCP.** MCP is read-only in version 1.0. Write capabilities may be considered later, only as opt-in operations with a reviewable diff.
7. **Search.** Version 1.0 provides strong textual search. SQLite FTS5 is a derived, disposable and rebuildable index. Embeddings are deferred.
8. **Product focus.** Engcrate focuses on engineering and projects. State, decision, runbook and postmortem are first-class knowledge records.
9. **Distribution.** Once the repository is opened, the intended distribution channels are GitHub Releases with checksums and `cargo install`. Homebrew and winget are deferred until the beta demonstrates real use.
10. **Contributions and support.** Contributions are welcome. Support is provided without a guarantee or service-level commitment.
11. **Obsidian.** Obsidian is an optional viewer. Portable relative Markdown links are canonical. Engcrate will not provide its own editor, and wikilinks are not the canonical link format.
12. **Synchronization.** Git is the only synchronization mechanism provided by Engcrate. Obsidian Sync, if used, is the user's responsibility and carries no Engcrate promise.
13. **AI neutrality.** Engcrate remains neutral toward AI providers and clients. Any CLI may consume context through MCP and `AGENTS.md`. There is no embedded AI, API key management or local AI runtime.
14. **Privacy.** Zero telemetry. Product data and workflows remain local.
15. **Business model.** Engcrate is free and open source. There is no paid plan.
16. **Import.** Import supports generic Markdown directories and Obsidian vaults. It must produce a report identifying what was imported, converted and excluded.
17. **User model.** Version 1.0 is for individual use. Sharing is performed by the user through Git.
18. **Attachments.** Attachments are local and stored in a dedicated directory. The normative allowlist, content-based identification, per-file limit and aggregate-growth warning are defined in [ADR 0010](adr/0010-attachment-policy.md): JPEG, PNG, GIF, WebP, PDF and plain text; no executable formats or SVG; 10 MiB maximum per attachment; warn when aggregate attachments exceed 100 MiB, without blocking.
19. **No task manager.** Engcrate is not a task manager. The next step for a project belongs in `state.md`.
20. **Manual Git operations.** Git commits are manual. Engcrate may warn that changes are pending and suggest a commit message, but it must never commit or push automatically.
21. **Multiple instances.** Multiple instances are allowed, with exactly one active instance per invocation.
22. **Obsidian import and Git hygiene.** Resolvable wikilinks are converted during import and conversion results are reported. The `.obsidian/` directory is ignored by Git.
23. **Accent-insensitive search.** Search ignores diacritics and supports Portuguese and English.
24. **Validation.** Validation warnings identify the file, line and suggested correction. Strict mode is optional.

## Precedence and change control

These 24 decisions are binding product constraints. An implementation or documentation change that conflicts with one of them requires an explicit, accepted ADR before the change is made. ADR 0008 remains the authoritative record for the Linux-first private-beta validation sequence and the deferred cross-platform proof. The attachment policy is further specified by ADR 0010.

A future public release requires a final availability check for the product name and distribution identifiers. This document does not authorize opening the repository, publishing packages, creating public releases or promising platform support.

## Related records

- [ADR index and architectural decisions](adr/)
- [ADR 0008: Linux-first private beta and deferred platform proof](adr/0008-linux-first-private-beta.md)
- [ADR 0010: attachment policy](adr/0010-attachment-policy.md)
- [ADR 0011: dependency refresh for the 1.0 candidate](adr/0011-dependency-refresh-1.0.md)
- [Product specification](specification.md)
