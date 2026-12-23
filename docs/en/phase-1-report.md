# Phase 1 report

**Status: NOT READY FOR AUDIT.**

**Platform-validation decision (owner-directed, 2026-12-23):** Windows and macOS proof is intentionally deferred until the end of the development cycle, before beta, when one complete Linux/macOS/Windows matrix will be run after an explicit request. Phase 1 audit evidence will consist of source review, the authored tests, and the user's real local Linux proof. The user's Linux proof has not yet been recorded in this report. The absence of a current CI run is **not** approval on Linux, Windows, macOS, or all three platforms. Windows/macOS remain unverified; this is a risk explicitly accepted by the repository owner, not a portability claim.

Both repository workflows are now manual-only (workflow_dispatch): push, pull-request, and other automatic triggers have been removed. No workflow is to be dispatched without an explicit owner request. The Phase 1 workflow keeps its full three-platform matrix for the single pre-beta validation run.

Portability requirements for all remaining implementation work:
- Use Rust standard-library path types and operations such as Path, PathBuf, join, and components. Do not build paths by concatenating strings or assuming slash is the separator.
- Do not assume Unix permission bits, POSIX-only filesystem behavior, or Unix-specific metadata semantics.
- Do not rely on shell parsing, expansion, quoting, or command operators. When a subprocess is needed, invoke it through the process API with explicit arguments, not through an assumed shell.
- Keep unavoidable OS-specific behavior narrow and explicit, with platform-specific tests. These are development constraints, not evidence that Windows or macOS already work.

Implementation files and test cases are present on branch `phase-1-template-core`. Partial Rust test evidence exists from run #119, but the E2E suite failed and the current branch head has no completed CI result. Do not merge PR #2. The acceptance workflow remains unverified.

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

- Local Rust execution: **not run**. The execution environment used for this work has no `rustc` or `cargo`.
- [Run #66](https://github.com/marcelositr/engcrate/actions/runs/51399451978) was an earlier rustfmt-only failure. Its formatting differences were applied and the strict check subsequently passed in run #119.
- [Run #119](https://github.com/marcelositr/engcrate/actions/runs/51401856373): Ubuntu and Windows passed rustfmt and compiled the Rust test targets. Nine library unit tests passed on Ubuntu and eight on Windows (the symlink-specific test is Unix-only). The CLI E2E target ran three tests on each platform: two passed and one failed because the test selected `inbox/.gitkeep` instead of a Markdown capture. The test was corrected to select only `.md` files.
- Run #119 did not reach release build, `cargo install`, installed-binary acceptance or Phase 0 Python revalidation. The macOS job failed without logs.
- [Run #148](https://github.com/marcelositr/engcrate/actions/runs/51403160445), which included the editor implementation, failed without job logs or step output. The current branch head has no completed CI run.
- The [Ubuntu evidence artifact](https://github.com/marcelositr/engcrate/actions/runs/51401856373/artifacts/17690409616) contains the generated `Cargo.lock` and test output. The lockfile has not been committed to the branch.
- No complete test suite, release build, install smoke or three-platform pass is claimed. Both workflows now contain only workflow_dispatch; push and pull-request events do not launch jobs. No workflow run is authorized unless the owner explicitly requests it.
- Later attempts (#174 and #180) were blocked before any runner started. GitHub's annotation reported recent account-payment failures or a spending-limit issue; those attempts produced no test evidence and are not code failures or passes.
- Phase 0 validation evidence remains valid only for Phase 0: [run #23](https://github.com/marcelositr/engcrate/actions/runs/51395675021). It is not evidence that the Phase 1 Rust code passes.

## Acceptance checklist

- [x] Complete template files and eight official type templates are present in the branch.
- [ ] The user has executed and inspected init locally on Linux; proof is pending.
- [x] Frontmatter parser and schema-validation implementation are present.
- [ ] Parser and validator pass the complete unit/fixture suite on Linux; run #119 is only partial because the CLI E2E target failed.
- [x] Atomic-write implementation uses same-directory temporary files and no-clobber creation for new notes.
- [ ] Atomic replacement/no-clobber behavior is covered by a passing Linux test run; user proof is pending.
- [x] Stable kebab-case filename generation is implemented, including common Portuguese diacritic folding.
- [ ] Filename generation and collision behavior are covered by a passing Linux test run; user proof is pending.
- [x] Relative link resolution includes root confinement and symlink checks.
- [ ] Link tests pass on Linux; user proof is pending.
- [x] All requested Phase 1 commands are implemented in source.
- [ ] The central new-user workflow passes end-to-end on Linux; user proof is pending.
- [x] Unit, golden, valid/invalid fixture and CLI integration tests are authored.
- [ ] The complete test suite has run and passed on Linux; only partial success is currently recorded in run #119.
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

The direct dependency licenses are MIT-compatible. The transitive license/security inventory has not yet been generated because no Cargo.lock is versioned.

## Decisions made within the approved contract

- The declared MSRV is Rust 1.88 because the resolved `time 0.3.55` release requires 1.88. Phase 0 did not set an MSRV; the manifest states the dependency floor.

- Manual argument parsing instead of a CLI framework: keeps the command surface small and avoids another runtime dependency. Global `--instance` is placed before the command so capture text is not consumed as an option.
- The instance template is checked in and embedded at compile time; `init` copies it without relying on a source checkout at runtime.
- The validator checks managed Markdown in inbox, projects, reference and archive. It does not require frontmatter on the instance README or AGENTS.md, and skips editable templates.
- Missing relative-link targets are warnings; `--strict` promotes them to errors.
- With no TEXT, capture reads redirected stdin or opens VISUAL (preferred) / EDITOR when stdin is a terminal. Editor command parsing supports quoted arguments and launches directly without a shell.

## Risks and limitations

- **Blocking for the Phase 1 audit:** the complete Linux test/build/install evidence and the user's real Linux proof have not yet been recorded. No Cargo.lock is committed. A CI-generated lockfile is present in the run #119 artifact, but it has not been committed to the branch. This remains not ready for audit or merge until the Linux evidence is supplied and reviewed.
- **Owner-accepted platform risk:** Windows and macOS are intentionally unverified during Phase 1. One complete three-platform matrix run is deferred until immediately before beta and requires an explicit request. The absence of CI is not approval on those platforms.
- The current development baseline must follow the portability requirements above: standard-library path APIs, no assumed Unix separator or permission model, no assumed shell behavior, and narrow platform-specific adaptations.
- The Markdown link parser covers common inline links and reference definitions, not the entire CommonMark grammar or every Obsidian extension.
- The validator currently focuses on frontmatter schemas and relative links. Attachment allowlists and secret-pattern scanning are not implemented in this phase.
- Cross-platform behavior of atomic persistence, registry locations, path handling, symlinks, and editor process launching remains unverified. This is the risk accepted for the current phase; the matrix is deferred to the pre-beta gate.
- Editor command parsing is intentionally a small quoting parser, not a full shell grammar; shell expansions and operators are not supported.
- FTS5 product search, MCP, import/export, upgrade, embeddings, agent write access, sync, task management and telemetry remain out of scope.

## Pull request

Draft PR #2: https://github.com/marcelositr/engcrate/pull/2

Keep it unmerged. The Muçarelo audit for Phase 1 is based on source review, authored tests, and the user's real Linux proof. Windows/macOS evidence is explicitly deferred to one complete matrix run before beta. Phase 2 has not started.
