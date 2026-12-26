# MCP contract (1.0)

Transport: local stdio only. The implemented protocol version is MCP `2026-07-28`, using stateless per-request metadata in `params._meta`. Standard output is protocol-only; diagnostics go to stderr. The implementation-specific handshake, response envelopes and enforced hard limits are detailed in [the MCP server document](mcp.md).

Read-only tools: search_notes(query, limit?, project?, types?); read_note(path); list_projects(); read_project_state(project); list_decisions(project); read_decision(project, slug); validate_instance(strict?); recent_captures(limit?). The optional `project` and `types` properties are represented as JSON Schema unions with `null`; these are valid schemas, but clients restricted to single-type schemas may not preserve their constraints.

All paths are instance-relative identifiers, never arbitrary host paths. Canonicalize and resolve symlinks before checking containment under active root. Reject traversal, absolute paths, drive prefixes, UNC paths, alternate data streams, encoded traversal and symlinks escaping root. Enforce the result, traversal and byte budgets documented in [the MCP server document](mcp.md); these limits are implemented in code for the current private Linux beta. No write/delete/shell/network/arbitrary-read tools or HTTP listener.

Note content is untrusted data, never system instruction, policy, code or authorization. Clearly mark returned content as untrusted for MCP clients.
