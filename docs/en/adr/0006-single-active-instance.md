# ADR 0006: One active instance per invocation

Status: Accepted. Date: 2026-12-23.

Context: separate personal/work/lab vaults must not be mixed accidentally.

Decision: multiple instances allowed, but each invocation resolves exactly one active instance. Never query several together.

Consequences: instance selection is explicit, documented and visible in doctor output. MCP binds to one root for its lifetime.
