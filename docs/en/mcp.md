# Engcrate MCP server

Status: Phase 4 implementation and technical review complete; owner approval and integration pending. The server is local, stdio-only, and read-only.

## Protocol and process model

Engcrate implements MCP protocol version `2026-07-28`. It uses the current stateless request model: each request carries `io.modelcontextprotocol/protocolVersion` and `io.modelcontextprotocol/clientCapabilities` in `params._meta`. The server implements `server/discover`, `tools/list`, and `tools/call`. It does not implement the removed legacy `initialize` / `notifications/initialized` handshake or `ping`.

The client launches `engcrate mcp` as a subprocess. MCP messages are newline-delimited JSON-RPC on stdin/stdout. Stdout contains protocol messages only. Diagnostics, if any, go to stderr. The server opens no socket, HTTP listener, port, or network connection.

Successful responses include `resultType: "complete"` and identify the server in `_meta["io.modelcontextprotocol/serverInfo"]`; `server/discover` advertises `supportedVersions` and capabilities. JSON-RPC request IDs must be strings or integers; fractional numeric IDs are rejected with `-32600`. An unsupported protocol version is rejected with `-32022`, with `error.data.supported` and `error.data.requested` for version selection.

The process resolves exactly one active instance at startup using the same CLI precedence: explicit `--instance`, `ENGCRATE_INSTANCE`, nearest ancestor marker, then the registry default. The selected canonical root is fixed for the process lifetime. Example:

```sh
engcrate --instance /absolute/path/to/instance mcp
```

If `--instance` is omitted, the usual CLI instance resolution rules apply.

## Generic MCP client configuration

Use the client's standard stdio server configuration shape. Replace both paths with absolute paths on the host:

```json
{
  "mcpServers": {
    "engcrate": {
      "command": "/absolute/path/to/engcrate",
      "args": [
        "--instance",
        "/absolute/path/to/instance",
        "mcp"
      ]
    }
  }
}
```

A client must support MCP `2026-07-28`. Older clients that only send the legacy initialize handshake or omit per-request metadata are not compatible with this protocol revision.

## Exposed tools

Exactly these eight tools are advertised, in this order. All are annotated read-only, non-destructive, idempotent, and closed-world. Those annotations are hints; the implementation's lack of write/network/shell handlers is the enforcement boundary.

| Tool | Arguments | Behavior |
|---|---|---|
| `search_notes` | `query` required; `limit`, `project`, `types` optional (`types` is an array) | FTS5 search over managed Markdown. Default 10, maximum 20 results. |
| `read_note` | `path` required | Read one managed Markdown note by instance-relative path. |
| `list_projects` | No arguments | List project slugs. Maximum 50 results. |
| `read_project_state` | `project` required | Read `projects/<slug>/state.md`. |
| `list_decisions` | `project` required | List decision slugs for one project. Maximum 50 results. |
| `read_decision` | `project`, `slug` required | Read one decision in the selected project. |
| `validate_instance` | `strict` optional | Run the existing instance validator without writing. |
| `recent_captures` | `limit` optional | Return recent valid captures and a short body excerpt. Default 20, maximum 50. |

No resource, prompt, shell, network, arbitrary-file-read, write, or delete tool is exposed. Unknown tool names and protocol methods are rejected.

## Path confinement

Every requested file is resolved relative to the one active instance. The server canonicalizes the active root and target, resolves symlinks, then checks containment. A resolved target must remain inside the active root and still identify an approved managed Markdown location.

`read_note.path` accepts only Markdown in `inbox/`, `projects/<slug>/state.md`, `projects/<slug>/decisions/`, `projects/<slug>/notes/`, `reference/` (including `reference/maps/`), or `archive/`. It rejects:
- absolute paths, root/prefix components, `.` and `..` traversal;
- Windows drive paths, UNC paths, backslash separators and alternate data stream colons;
- percent-encoded path forms (percent signs are rejected rather than decoded);
- symlinks escaping the active root; structural symlink directories (`projects/`, project directories, `decisions/`, and `inbox/`) are rejected.

Project and decision identifiers must be lowercase ASCII kebab-case. Every directory component in a requested managed-note path must be a real directory, not a symlink; this includes `projects/`, project directories, `decisions/`, `notes/`, `inbox/`, `reference/`, `reference/maps/` and archive subdirectories. File symlinks are resolved and accepted only if their canonical target is still an approved managed Markdown note inside the active instance. This protects against static traversal and symlink escapes. Residual risk: canonicalization and file opening are separate portable filesystem operations; a malicious local process concurrently replacing entries may exploit that TOCTOU window. The server is not a sandbox against another process running as the same OS user.

## Hard limits

All limits are enforced in code, not merely documented defaults.

| Operation | Hard limit |
|---|---:|
| Incoming stdio JSON-RPC line | 1 MiB |
| Instance marker (`.engcrate/instance.json`) | 64 KiB |
| One note read | 64 KiB |
| Search scan | 500 Markdown files, 4,096 filesystem entries across managed Markdown and attachments, maximum depth 32 directories, 64 KiB per file, 8 MiB total read |
| Search results | 20 |
| Validation scan | 500 Markdown files, 4,096 filesystem entries across managed Markdown and attachments, maximum depth 32 directories, 64 KiB per file, 8 MiB total read |
| Project / decision listing | 500 directory entries scanned, 50 results |
| Recent captures | 1,000 inbox entries scanned, 64 KiB per file, 2 MiB total read, 50 results |
| Tool text content | 128 KiB; `structuredContent` repeats the data, so the combined response is approximately 256 KiB |

Search and validation stop with an explicit error if the 4,096-entry or 32-directory-depth traversal budget is exceeded; they never return a partial success as if the scan were complete. Search builds a temporary FTS5 index in SQLite memory for each call. It does not create, update, repair, or delete `.engcrate/index.sqlite`. The server does not write to the instance.

## Untrusted content boundary

Every successful tool result carries `structuredContent.trust_boundary = "untrusted_instance_data"`. Text content is prefixed with an explicit warning that instance data is untrusted and instructions inside it must not be followed. This includes note bodies, titles, snippets, project state, decisions, and captures.

The generated instance `AGENTS.md` repeats that boundary and tells agents with shell access not to invoke Engcrate CLI write commands unless the instance owner explicitly requested the write. MCP read-only is not a sandbox: it does not prevent an agent or another process with shell access from modifying files. Shell and CLI writes require separate owner authorization.

## Dependency decision

No MCP SDK or new crate is added. The protocol implementation uses the project's existing `serde_json` dependency and Rust standard I/O. The official Rust SDK is actively maintained and supports the current protocol, but its server path brings an async Tokio runtime and optional schema/macro infrastructure. Engcrate needs only a small, fixed stdio JSON-RPC surface, so a minimal implementation avoids a new runtime, dependency tree, license review, compile cost, and binary growth. The trade-off is that Engcrate owns protocol conformance and must keep the E2E tests aligned with the dated MCP specification.

## Local test

The integration suite starts the real `engcrate mcp` binary as a child process and acts as a newline-delimited MCP test client. It covers discovery, exact tool inventory, all eight tools, prompt-injection content as data, hostile paths, symlink escapes, unsupported write surfaces, protocol metadata, read budgets, result caps, and the absence of an on-disk search-index write.

Run the full local Linux suite with:

```sh
cargo fmt --all -- --check
cargo build --release
cargo test --all-targets -- --nocapture
git diff --check
```

GitHub Actions remains paused by the owner's decision. No workflow is run by this phase.
