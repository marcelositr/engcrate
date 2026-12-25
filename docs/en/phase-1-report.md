# Phase 1 report

**Status: APPROVED BY MUÇARELO; PHASE 1 CLOSED.** The audit approved the implementation at code head `d0aa701` together with the user's real Linux proof. At Phase 1 closure, commits added after the audited code head updated documentation only; none changed product code. Windows/macOS validation was initially scheduled for a pre-beta matrix and was later deferred by ADR 0008. PR #2 was subsequently merged into `main` on 2026-12-23 with merge commit `b2e61736f7a91c6536bb2050d90cd39673acd499`.

**Platform-validation decision (owner-directed, 2026-12-23):** Windows and macOS proof is intentionally deferred until the end of the development cycle, before beta, when one complete Linux/macOS/Windows matrix will be run after an explicit request. The Phase 1 audit evidence now includes source review, the authored tests, and the user's real local Linux proof recorded below. The absence of a current CI run is **not** approval on Windows, macOS, or all three platforms. Windows/macOS remain unverified; this is a risk explicitly accepted by the repository owner, not a portability claim.

Both repository workflows are now manual-only (workflow_dispatch): push, pull-request, and other automatic triggers have been removed. No workflow is to be dispatched without an explicit owner request. The Phase 1 workflow keeps its full three-platform matrix for the single pre-beta validation run.

Portability requirements for all remaining implementation work:
- Use Rust standard-library path types and operations such as Path, PathBuf, join, and components. Do not build paths by concatenating strings or assuming slash is the separator.
- Do not assume Unix permission bits, POSIX-only filesystem behavior, or Unix-specific metadata semantics.
- Do not rely on shell parsing, expansion, quoting, or command operators. When a subprocess is needed, invoke it through the process API with explicit arguments, not through an assumed shell.
- Keep unavoidable OS-specific behavior narrow and explicit, with platform-specific tests. These are development constraints, not evidence that Windows or macOS already work.

Muçarelo's Phase 1 audit is complete and approved against implementation head `d0aa701`, considering source review and the user's local Linux proof. At the time of the Phase 1 report, the branch head was `3926e4985541ca348c14b2a8a5ea94cb009f2b8f`; the two commits after the audited code head changed only this report documentation. No CI workflow was dispatched. PR #2 was later merged as recorded below.

## Muçarelo audit verdict

Muçarelo reviewed implementation head `d0aa701` together with the user's successful local Linux proof and approved Phase 1. The verdict was that the agreed scope was respected, capture behavior and safety properties were in place, automatic CI triggers were disabled, and the Windows/macOS deferral was correctly recorded. Phase 1 is closed.

One non-blocking dependency observation was recorded for later review: `tempfile` was a production dependency with only a partial justification identified at that time. Phase 5 traced it to two production runtime flows and retained it; the `jsonschema` footprint and resolved dependency/license inventory were also reviewed. See [the Phase 5 dependency review](dependency-review.md).

The audited product-code head was `d0aa701`. At the time this report was finalized, the branch head was `4bf9cfd3224355d0c579625b41f116edffa2ba56`. All commits after the audited code head were documentation-only. No product source changed after the audit.

## Scope delivered in source

- Checked-in instance template under `instance-template/`: README, AGENTS.md, .gitignore, directory placeholders and eight official type templates.
- Rust library: YAML frontmatter parser, Phase 0 Draft 2020-12 schema validation, UTC timestamps, UUID generation, kebab-case slugging, same-directory temporary-file writes, machine-local registry and instance resolution.
- Relative Markdown link checks: inline and reference-style links, source line diagnostics, lexical traversal checks, canonical path checks and symlink escape rejection.
- CLI commands: `init`, `capture`, `project new`, `decision new`, `validate`, basic `doctor`, and `instance register/list/use/current`.
- Unit tests, golden tests, valid/invalid fixtures and temporary-directory CLI integration tests. The E2E test uses the installed binary when `ENGCRATE_TEST_INSTALLED_BIN` is set.
- English Phase 1 command documentation and pt-BR command equivalent.
- GitHub Actions workflow with the full Linux/macOS/Windows matrix, configured for manual dispatch only.

## Files added or changed

- `Cargo.toml`
- `src/lib.rs`, `src/main.rs`
- `instance-template/**`
- `tests/golden.rs`, `tests/cli_e2e.rs`, `tests/golden/**`, `tests/fixtures/**`
- `.github/workflows/phase-1.yml`
- `docs/en/phase-1.md`, `docs/en/phase-1-report.md`
- `docs/pt-BR/comandos.md`, `docs/pt-BR/fase-1.md`
- Phase 0 reports updated to record audit approval and merge commit.

## How to test

From the repository root, with Rust 1.88 or newer:

```sh
cargo fmt --all -- --check
cargo test --all-targets -- --nocapture
cargo build --release
cargo install --path . --root target/phase-1-install --force
./target/phase-1-install/bin/engcrate --help
```

On Windows, the installed binary path is `target/phase-1-install/bin/engcrate.exe`. Set `ENGCRATE_TEST_INSTALLED_BIN` to that path before `cargo test` to make the E2E acceptance test use the installed binary; without it, the test uses Cargo's test binary.

The CLI integration test creates its own temporary instance and isolated machine-local registry. It exercises init, capture, project creation, decision creation, validate, and instance registration/selection commands without editing the user's actual configuration.

## Actual test and CI results

### User-run Linux evidence (Chromebook Debian, 2026-12-23)

- Tested local branch head: `d0aa701a12ca92cc689544acf38193fa49069669` (`phase-1-template-core`).
- `cargo fmt --all -- --check`: passed.
- `cargo install --path . --root target/phase-1-install --force`: passed; Cargo completed the optimized release profile and installed `engcrate`.
- `ENGCRATE_TEST_INSTALLED_BIN="$PWD/target/phase-1-install/bin/engcrate" cargo test --all-targets -- --nocapture`: passed, **16 passed, 0 failed**:
  - 10 library unit tests;
  - 3 CLI E2E tests, including the new-user flow using the installed binary;
  - 3 golden/fixture tests.
- The E2E new-user flow passed through init, capture, project creation, decision creation and validate. The non-empty destination protection and instance register/list/use/current flow also passed.
- `scripts/validate_phase0.py`: passed using the pinned requirements in `requirements-phase0.txt`; validated 8 Markdown fixtures, instance metadata, registry metadata and 2 relative Markdown links.
- Installed binary `engcrate --help`: passed and printed the documented command surface.
- `git diff --check`: passed. The local working tree had only rustfmt formatting changes in `src/lib.rs` and `src/main.rs`; no semantic source changes were present in that diff.
- At Phase 1 closure, `Cargo.lock` had been generated locally by Cargo but was still untracked and not committed to that branch. The proof therefore records the dependency resolution used by that local run, not a committed lockfile.
- No workflow was dispatched. This is Linux evidence only; it does not validate Windows or macOS.

Earlier CI results (historical; superseded for Linux test status by the local run above):
- [Run #66](https://github.com/marcelositr/engcrate/actions/runs/51399451978) was an earlier rustfmt-only failure. Its formatting differences were applied and the strict check subsequently passed in run #119.
- [Run #119](https://github.com/marcelositr/engcrate/actions/runs/51401856373): Ubuntu and Windows passed rustfmt and compiled the Rust test targets. Nine library unit tests passed on Ubuntu and eight on Windows (the symlink-specific test is Unix-only). The CLI E2E target ran three tests on each platform: two passed and one failed because the test selected `inbox/.gitkeep` instead of a Markdown capture. The test was corrected to select only `.md` files.
- Run #119 did not reach release build, `cargo install`, installed-binary acceptance or Phase 0 Python revalidation. The macOS job failed without logs.
- [Run #148](https://github.com/marcelositr/engcrate/actions/runs/51403160445), which included the editor implementation, failed without job logs or step output. At that historical point, the branch head had no completed CI run.
- The [Ubuntu evidence artifact](https://github.com/marcelositr/engcrate/actions/runs/51401856373/artifacts/17690409616) contains the generated `Cargo.lock` and test output. At Phase 1 closure, the lockfile had not yet been committed to the branch; it was added in a later phase.
- The complete local Linux test suite, optimized release-profile installation and installed-binary help smoke are now recorded above. No three-platform pass is claimed. Both workflows contain only workflow_dispatch; push and pull-request events do not launch jobs. No workflow run is authorized unless the owner explicitly requests it.
- Later attempts (#174 and #180) were blocked before any runner started. GitHub's annotation reported recent account-payment failures or a spending-limit issue; those attempts produced no test evidence and are not code failures or passes.
- Phase 0 validation evidence remains valid only for Phase 0: [run #23](https://github.com/marcelositr/engcrate/actions/runs/51395675021). It is not evidence that the Phase 1 Rust code passes.

## Acceptance checklist

- [x] Complete template files and eight official type templates are present in the branch.
- [x] The user ran the init/new-user E2E flow locally on Linux; the test verified the generated instance structure, capture, project, decision and validation.
- [x] Frontmatter parser and schema-validation implementation are present.
- [x] Parser and validator pass the complete local Linux unit, E2E, golden and fixture suite (16 tests total).
- [x] Atomic-write implementation uses same-directory temporary files and no-clobber creation for new notes.
- [x] No-clobber behavior is covered by the passing Linux unit test `atomic_write_refuses_to_overwrite_user_content`; the implementation also uses same-directory temporary files.
- [x] Stable kebab-case filename generation is implemented, including common Portuguese diacritic folding.
- [x] Portuguese slug normalization and stable separators pass the local Linux unit suite; E2E verified distinct filenames for repeated captures.
- [x] Relative link resolution includes root confinement and symlink checks.
- [x] Markdown target extraction, parent traversal rejection, Windows absolute-path rejection and symlink escape rejection pass on local Linux.
- [x] All requested Phase 1 commands are implemented in source.
- [x] The central new-user workflow passes end-to-end on the user's Linux machine.
- [x] Unit, golden, valid/invalid fixture and CLI integration tests are authored.
- [x] The complete local Linux suite passed: 10 unit + 3 E2E + 3 golden/fixture tests, 16 total.
- [x] English and pt-BR command documentation is present.
- [x] The full Linux/macOS/Windows matrix remains configured and both workflows are manual-only.
- [deferred] Windows/macOS validation and the single complete three-platform matrix run are scheduled for the pre-beta gate, by explicit request only. This is not a pass on either platform.

## Dependency decisions

- `serde` and `serde_json`: typed registry metadata and JSON values; MIT OR Apache-2.0.
- `serde_yaml_ng 0.10.0`: YAML frontmatter parsing through Serde; MIT.
- `jsonschema` (Cargo constraint `0.63.1`, resolved `0.63.2` in the CI-generated lock): validation against the exact Phase 0 Draft 2020-12 schemas; MIT. Format assertions are enabled and UUID is checked with the existing `uuid` crate. Default features are disabled because the product does not need remote HTTP or filesystem reference resolution.
- `uuid`: UUID generation; MIT OR Apache-2.0.
- `time`: UTC RFC3339 timestamp formatting; MIT OR Apache-2.0.
- `tempfile`: secure same-directory temporary files and atomic persistence; MIT OR Apache-2.0.
- No dependency from the FTS5 spike is reused.

The direct dependency licenses are MIT-compatible. At Phase 1 closure, the transitive license/security inventory had not yet been generated because Cargo.lock was not versioned. Phase 5 later committed the lockfile and generated the resolved package/license inventory; see [the Phase 5 dependency review](dependency-review.md).

## Decisions made within the approved contract

- The declared MSRV is Rust 1.88 because the resolved `time 0.3.55` release requires 1.88. Phase 0 did not set an MSRV; the manifest states the dependency floor.

- Manual argument parsing instead of a CLI framework: keeps the command surface small and avoids another runtime dependency. Global `--instance` is placed before the command so capture text is not consumed as an option.
- The instance template is checked in and embedded at compile time; `init` copies it without relying on a source checkout at runtime.
- The validator checks managed Markdown in inbox, projects, reference and archive. It does not require frontmatter on the instance README or AGENTS.md, and skips editable templates.
- Missing relative-link targets are warnings; `--strict` promotes them to errors.
- With no TEXT, capture reads redirected stdin or opens VISUAL (preferred) / EDITOR when stdin is a terminal. Editor command parsing supports quoted arguments and launches directly without a shell.

## Risks and limitations

- **Dependency reproducibility note:** At Phase 1 closure, `Cargo.lock` was untracked and not part of that branch. The successful local evidence used the Chromebook's generated lockfile. This historical reproducibility gap was resolved in a later phase by committing the application lockfile; Phase 5 records the current dependency inventory.
- **Non-blocking dependency follow-up (resolved in Phase 5):** trace the production use of `tempfile` and measure the footprint of `jsonschema`, as noted by Muçarelo. Phase 5 completed both reviews; see [the dependency review](dependency-review.md).
- **Owner-accepted platform risk:** Windows and macOS are intentionally unverified during Phase 1. One complete three-platform matrix run is deferred until immediately before beta and requires an explicit request. The absence of CI is not approval on those platforms.
- The current development baseline must follow the portability requirements above: standard-library path APIs, no assumed Unix separator or permission model, no assumed shell behavior, and narrow platform-specific adaptations.
- The Markdown link parser covers common inline links and reference definitions, not the entire CommonMark grammar or every Obsidian extension.
- The validator currently focuses on frontmatter schemas and relative links. Attachment allowlists and secret-pattern scanning are not implemented in this phase.
- Cross-platform behavior of atomic persistence, registry locations, path handling, symlinks, and editor process launching remains unverified. This is the risk accepted for the current phase; the matrix is deferred to the pre-beta gate.
- Editor command parsing is intentionally a small quoting parser, not a full shell grammar; shell expansions and operators are not supported.
- FTS5 product search, MCP, import/export, upgrade, embeddings, agent write access, sync, task management and telemetry remain out of scope.

## Pull request

PR #2: https://github.com/marcelositr/engcrate/pull/2 — merged into `main` on 2026-12-23; merge commit `b2e61736f7a91c6536bb2050d90cd39673acd499`.

Muçarelo approved Phase 1 against implementation head `d0aa701` using source review and the user's real Linux proof. Phase 1 is closed. The original pre-beta Windows/macOS matrix schedule was superseded by ADR 0008. Phase 2 subsequently proceeded as a separately authorized phase.

## Superseding platform decision (2026-12-24)

This historical report records the platform schedule that applied when the phase was completed. ADR 0008 supersedes that schedule: the current private beta is Linux-only. Windows and macOS remain internal long-term product targets, and portability requirements remain mandatory, but no current or imminent support is promised to users. Cross-platform proof and binaries are deferred until the owner approves real-world Linux use and later decides to make the repository public. A complete matrix requires explicit owner authorization.
