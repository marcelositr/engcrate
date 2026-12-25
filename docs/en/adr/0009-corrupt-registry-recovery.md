# ADR 0009: Explicit recovery of a corrupt instance registry

- Status: Accepted
- Date: 2026-12-25
- Decision owner: Marcelo

## Context

The registry is machine-local metadata used to discover and select Engcrate instances. When its JSON or schema is invalid, `doctor` can diagnose the problem, but the current `instance register` command also loads the registry and therefore cannot recover from that corruption. Advising the user to re-register an instance is consequently not an actionable recovery path.

The registry is not the source of truth for instance contents. Each instance has its own marker and Markdown data. A corrupt registry may, however, contain the only recorded paths and labels for multiple instances.

## Decision

1. Add an explicit command: `engcrate instance recover <PATH> [--label LABEL]`.
2. Recovery is allowed only when a registry file exists and its bytes are readable, but UTF-8 decoding, JSON parsing, schema validation or semantic validation fails. If the file cannot be read at the filesystem level, recovery must fail without changing it; the user must restore read access and retry. If the registry is absent, normal registration remains the correct operation. If the registry is valid, recovery must refuse and direct the user to `instance register`.
3. Before changing registry state, canonicalize the supplied path and fully validate the existing Engcrate instance marker, including its supported format version and UUID. An invalid, missing, or inaccessible instance must cause a failure with no registry modification.
4. Preserve the corrupt registry byte-for-byte in a uniquely named backup beside the registry file. Backup creation must be exclusive and must never overwrite an existing file. The backup must be completely written and synchronized before replacing the registry.
5. After the backup is safely preserved, atomically replace the registry with a schema-valid version-1 registry containing the supplied instance as its sole entry and selecting it as the active instance. The optional label is applied only to this entry.
6. Do not attempt to infer or scan for other instances. The corrupt registry may have contained additional entries that cannot be reconstructed reliably. The command must report that those instances need to be registered again individually with `instance register`.
7. Report the exact backup path and the recovered instance UUID on success. On failure, provide an actionable error and never silently discard the backup.
8. Recovery must not modify instance markers, Markdown content, attachments, Git repositories, or any data inside the supplied instance.
9. Add tests for invalid instance paths and markers, malformed JSON, schema-invalid registries, exact backup preservation, backup-name collisions, successful active-instance selection, re-registration of additional instances, and failure safety.

## Consequences

- A user can recover from a corrupt registry without manually editing a system configuration file.
- Recovery is deliberately explicit and conservative: it restores one validated instance, not an unknowable set of registrations.
- The original corrupt bytes remain available for inspection or manual recovery.
- Other instances are not deleted, but they are no longer registered until the user registers them again.
- The command is a local registry operation; it does not introduce network access, automatic Git operations, or changes to the read-only MCP contract.

## Approval

Accepted by the decision owner on 2026-12-25. Implementation is authorized within the scope and guarantees defined above.
