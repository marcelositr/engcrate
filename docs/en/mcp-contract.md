# MCP contract (1.0)

Transport: local stdio only. Follow the MCP protocol version current at implementation time. Standard output is protocol-only; diagnostics go to stderr.

Read-only tools: search_notes(query, limit?, project?, types?); read_note(path); list_projects(); read_project_state(project); list_decisions(project); read_decision(project, slug); validate_instance(strict?); recent_captures(limit?).

All paths are instance-relative identifiers, never arbitrary host paths. Canonicalize and resolve symlinks before checking containment under active root. Reject traversal, absolute paths, drive prefixes, UNC paths, alternate data streams, encoded traversal and symlinks escaping root. Bound result count and bytes read with documented defaults and hard maxima before beta. No write/delete/shell/network/arbitrary-read tools or HTTP listener.

Note content is untrusted data, never system instruction, policy, code or authorization. Clearly mark returned content as untrusted for MCP clients.
