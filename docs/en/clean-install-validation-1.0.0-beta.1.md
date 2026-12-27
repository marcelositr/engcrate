# Clean Linux installation and validation record

Date: 2026-12-27  
Product version: `1.0.0-beta.1`  
Repository ref tested: `main`, tag `v1.0.0-beta.1`, commit `baf32a0`  
Environment: Debian 13 (Chromebook Crostini), x86_64  
Instance used: `~/Engcrate-lab`  
Instance UUID: `7e19af4a-a029-4584-a612-1d64a6787030`

## Purpose and evidence boundary

This record preserves the owner's clean-install walkthrough and manual validation results so the same work does not need to be repeated merely to recover its findings.

These are owner-run results from one Debian 13 environment. They are not CI results, a formal security audit, or proof of support for other Linux distributions or operating systems. GitHub Actions CI was intentionally not run.

The commands and outcomes below record what was actually executed. A result is not implied for a command that is only mentioned as a possible future check.

## Environment and installation

The Debian 13 container was prepared with the following base packages:

```sh
sudo apt update
sudo apt install git curl ca-certificates build-essential pkg-config
```

Rust was installed using the official rustup distribution. The tested toolchain was:

- `rustc 1.101.0 (4fe83d837 2026-12-22)`
- `cargo 1.101.0 (6b5fa4792 2026-12-16)`
- Host: `x86_64-unknown-linux-gnu`

The declared MSRV is Rust 1.89, so the tested toolchain is newer than the minimum.

GitHub CLI was installed from Debian packages and authenticated over HTTPS. No SSH key was configured or required for this checkout.

The repository was cloned over HTTPS:

```sh
git clone https://github.com/marcelositr/engcrate.git
cd engcrate
```

Initial checkout state:

- Branch: `main`
- Commit: `baf32a0`
- Tag: `v1.0.0-beta.1`
- Working tree: clean
- Local branch synchronized with `origin/main`

## Build, tests and installation

Release build:

```sh
cargo build --release --locked
```

Result: passed. The resulting `target/release/engcrate` executable was approximately 15 MB.

Automated test suite:

```sh
cargo test --locked --all-targets
```

Result: **195 passed, 0 failed, 1 ignored** (196 tests listed). The ignored test is the manual 10,000-note benchmark.

The Makefile's manual-page validation initially could not run because neither `mandoc` nor `groff` was installed. After installing `mandoc`:

```sh
sudo apt install mandoc
make check-man
```

The command ran but exited unsuccessfully with 23 STYLE warnings for lines longer than 80 bytes in `man/man1/engcrate.1`, plus one date warning: `cannot parse date, using it verbatim: TH December 2026`. These are documented validation findings; they were not suppressed or corrected during the clean-install experiment.

Installation of the executable and all 12 manual pages succeeded:

```sh
sudo make install
```

The installed executable was `/usr/local/bin/engcrate`. The command `engcrate --version` is not supported; use `engcrate version`.

The first attempt to read a manual page showed that the `man` command was absent. Installing `man-db` supplied the reader and its runtime support packages:

```sh
sudo apt install man-db
man engcrate
```

The manual page opened in Brazilian Portuguese automatically under the tested locale. `mandoc` is a validation tool; `man-db`/ `groff-base` are for reading manual pages. They are not runtime dependencies of the Engcrate executable.

## CLI walkthrough

A separate instance was initialized outside the product checkout:

```sh
engcrate version
engcrate init ~/Engcrate-lab
```

Reported product version: `1.0.0-beta.1`; content format: `1`; index schema: `2`.

The walkthrough exercised:

- `engcrate doctor` and `engcrate today` on a new instance;
- capture through standard input;
- automatic indexing and a successful text search;
- project creation and decision creation;
- search and validation with those documents present;
- manual removal of the temporary capture and project used by the walkthrough;
- index rebuild and search after removal;
- current-instance resolution and doctor diagnostics.

After the user removed the local registry directory `~/.config/engcrate`, the instance continued to resolve through its nearest-ancestor `.engcrate/instance.json` marker. `engcrate doctor` reported the registry as missing but the resolved instance as healthy. This is an observed resolution path, not a recommendation to delete the registry during normal use.

The final instance retained one deliberate MCP test capture:

`inbox/2026-12-27-teste-mcp-conteudo-real-leitura-e-fronteira-de-confianca.md`

At the final check, `engcrate validate --strict` passed and checked one Markdown file. The SQLite index was rebuilt successfully. The instance directory and product checkout remained separate.

## MCP protocol and functional checks

The MCP server was launched with an explicit instance path:

```sh
engcrate --instance "$HOME/Engcrate-lab" mcp
```

The tested server protocol uses the custom `2026-07-28` metadata contract. Requests included:

- `_meta.io.modelcontextprotocol/protocolVersion: "2026-07-28"`
- `_meta.io.modelcontextprotocol/clientCapabilities: {}`

The conventional `initialize` handshake was not accepted in the initial probe. After inspecting the implementation's request validation, the supported `server/discover` and `tools/list` methods succeeded. This behavior is recorded as observed; clients must follow the Engcrate MCP contract rather than assume a different handshake.

Exactly eight read-only tools were advertised:

1. `search_notes`
2. `read_note`
3. `list_projects`
4. `read_project_state`
5. `list_decisions`
6. `read_decision`
7. `validate_instance`
8. `recent_captures`

All advertised tools carried `readOnlyHint: true`, `destructiveHint: false` and `openWorldHint: false`.

Functional calls were exercised against both an empty instance and an instance containing a real capture. Search, note reading, recent captures and instance validation returned the expected content or empty results. Requests for removed project data and invalid paths returned controlled tool errors. The exercised calls completed with process exit status 0 and empty server stderr; tool-level errors were represented in MCP responses using `isError: true`.

## MCP path and symlink negative tests

The following inputs were rejected without exposing outside-instance content:

- parent traversal: `../../etc/passwd`;
- absolute path: `/etc/passwd`;
- traversal through an instance-relative path: `inbox/../.engcrate/instance.json`;
- percent-encoded and double-encoded traversal;
- backslash traversal;
- Windows drive paths and UNC paths;
- alternate data stream syntax;
- repeated separators and explicit current-directory segments;
- a missing note path;
- a symlink inside `inbox/` resolving to a file outside the active instance.

The symlink test created a temporary external file and an in-instance symbolic link, verified that `read_note` rejected the escape, then removed both temporary objects.

These are focused manual regression checks, not a formal security audit and not proof against every race condition or every possible hostile local process.

## Final observed state

- Installed executable: `/usr/local/bin/engcrate`
- Installed version: `1.0.0-beta.1`
- Instance: `/home/marcelositr/Engcrate-lab`
- Instance selection: nearest ancestor marker
- Registry: missing; schema diagnostic valid; zero registered entries
- `doctor`: healthy
- `validate --strict`: passed, one Markdown file checked
- Product checkout: `main`, commit `baf32a0`, clean and synchronized with `origin/main`
- CI: not run, by explicit owner decision

## Findings retained for a later maintenance pass

1. `docs/en/first-use.md` still states `0.2.0-beta.1`; the tested product is `1.0.0-beta.1`.
2. The root README and changelog contain pre-release wording that says tag/release creation is pending, while the tested checkout already has tag `v1.0.0-beta.1` and the owner confirmed the GitHub pre-release was published. Their status text should be reconciled.
3. `make check-man` reports 23 long-line STYLE warnings in `man/man1/engcrate.1` and one unparsed date warning. Keep the exact diagnostics visible until the man pages are deliberately corrected and revalidated.
4. The MCP negative cases above are candidates for automated regression tests in a future code-maintenance task. No implementation change is justified solely by the successful manual checks.

No source code, existing documentation, tests or CI configuration were changed as part of the clean-install experiment.
