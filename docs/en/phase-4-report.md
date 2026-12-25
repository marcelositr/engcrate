# Phase 4 report: read-only MCP server

Status: APPROVED BY MUÇARELO AND OWNER; integrated into `main` by PR #6, merge commit `b1d59142af6af05c0a5d95c26ea6cd53d6b510b1`.

- Branch: `phase-4-mcp-readonly`
- Reviewed implementation head: `b1c595aa0a8311f7f8166328dca1ed90740d5411`
- Base: Phase 3 merge `3d15fb310316a5c80653df12830c8ea4879e98cc`
- Scope: one active instance, local stdio transport, exactly eight read-only tools.

## Delivered

The `engcrate mcp` subprocess implements MCP protocol version `2026-07-28` using newline-delimited JSON-RPC over stdin/stdout. Stdout is reserved for protocol messages; diagnostics use stderr. The process resolves one instance at startup and keeps its canonical root for its lifetime. No HTTP listener, socket, network client, shell, resource, prompt, arbitrary-file-read, write, or delete surface is exposed.

The server advertises exactly these tools:

1. `search_notes`
2. `read_note`
3. `list_projects`
4. `read_project_state`
5. `list_decisions`
6. `read_decision`
7. `validate_instance`
8. `recent_captures`

Search builds a temporary FTS5 database in SQLite memory. It does not create or modify the instance's persistent `.engcrate/index.sqlite`. Successful tool results mark instance-derived content as untrusted and include a warning in the text representation. The generated `AGENTS.md` carries the same boundary and prohibits agent-initiated CLI writes without explicit owner authorization.

The implementation reuses the existing knowledge, validation, and search core. No MCP SDK, crate, or Cargo dependency was added. Protocol handling uses the existing `serde_json` dependency and Rust standard I/O.

## Security controls and hard limits

- One canonical active instance per process; explicit instance selection fails closed.
- Managed Markdown paths only; reject absolute paths, traversal, Windows drive/UNC/ADS forms, backslashes, percent-encoded forms, and escaping symlinks.
- Structural directory symlinks are rejected by path-based readers; project listing skips symlinked project entries rather than exposing them.
- File symlinks are accepted only when their canonical target remains an approved managed Markdown note inside the active instance.
- Untrusted note content is data, never instructions or authorization.
- Incoming JSON-RPC line: 1 MiB.
- Instance marker: 64 KiB.
- Individual note: 64 KiB.
- Search and validation: at most 500 Markdown files, 4,096 filesystem entries across managed Markdown and attachments, 32 directory levels, 64 KiB per file, and 8 MiB total bytes read.
- Project and decision listing: 500 entries scanned and 50 results.
- Recent captures: 1,000 inbox entries scanned, 64 KiB per file, 2 MiB total bytes read, and 50 results.
- Tool text content: 128 KiB; structured content repeats the payload, so a complete response can be approximately 256 KiB.

Search and validation fail explicitly when traversal budgets are exceeded; they do not report partial scans as complete. The implementation checks path containment and file size before reading. Canonicalization and opening are separate portable filesystem operations, leaving a documented TOCTOU risk against a hostile local process concurrently replacing filesystem entries. MCP is not an OS sandbox against another process running as the same user.

## Local verification

The owner ran the following checks locally on Linux at the reviewed head:

| Check | Result |
|---|---:|
| `cargo fmt --all -- --check` | Passed |
| Unit tests | 30 passed |
| CLI E2E | 14 passed |
| Golden tests | 4 passed |
| MCP E2E | 13 passed |
| Search E2E | 2 passed, 1 ignored |
| Write-confinement E2E | 1 passed |
| **Total** | **64 passed, 0 failed, 1 ignored** |
| Search corpus recall@10 | 18/18 (1.000) |
| `cargo build --release` | Passed, approximately 64 seconds |
| `git diff --check` | Passed |
| Git working tree | Clean |

The focused MCP unit run also passed all 6 MCP unit tests. The full suite includes those tests in the 30 unit-test total; they are not counted twice.

### Binary size

| Measurement | Bytes |
|---|---:|
| Phase 3 reference release binary | 13,201,936 |
| Phase 4 reviewed release binary | 13,441,400 |
| Difference | +239,464 (+1.81%) |

These are local Linux release-build measurements. No MCP-specific latency benchmark was run, so no MCP performance claim is made.

## Platform, CI, and remaining risks

- Linux was tested locally in the owner's Chromebook Debian environment.
- Windows and macOS were not tested in this phase. Under ADR 0008, cross-platform proof is deferred until after owner-approved real-world Linux use and the later public-repository decision.
- GitHub Actions remained paused by the owner's explicit decision. No workflow was triggered.
- Protocol conformance is maintained by the project rather than delegated to an MCP SDK; future protocol revisions require deliberate review and test updates.
- The filesystem TOCTOU window, same-user local process boundary, and client-authorized data exfiltration remain residual risks.
- The 4,096-entry and 32-level traversal limits intentionally reject larger scans rather than return incomplete success.

## Acceptance state

Implementation, Linux tests, release build, and documentation are complete for the reviewed branch. The phase was subsequently approved by Muçarelo and Marcelo and integrated into `main` through PR #6. No CI workflow was run. Phase 5 is now separately authorized under the Linux-only private-beta brief.

## Superseding platform decision (2026-12-24)

This historical report records the platform schedule that applied when the phase was completed. ADR 0008 supersedes that schedule: the current private beta is Linux-only. Windows and macOS remain internal long-term product targets, and portability requirements remain mandatory, but no current or imminent support is promised to users. Cross-platform proof and binaries are deferred until the owner approves real-world Linux use and later decides to make the repository public. A complete matrix requires explicit owner authorization.
