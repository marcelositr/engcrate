# ADR 0003: MCP is local stdio and read-only in 1.0

Status: Accepted. Date: 2026-12-23.

Context: AI clients need context, but the context server must not gain silent authority over a vault.

Decision: local stdio MCP with bounded read-only tools. No HTTP listener, write/delete tool, shell execution or arbitrary filesystem access in 1.0.

Consequences: client launch is explicit. Root confinement, symlink checks, size limits and untrusted-content labeling are mandatory.
