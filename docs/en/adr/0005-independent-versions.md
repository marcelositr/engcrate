# ADR 0005: Product, format and index versions are independent

Status: Accepted. Date: 2026-12-23.

Context: binary, user content schema and disposable index evolve at different rates.

Decision: version product with SemVer, content format separately, and internal index schema separately.

Consequences: index can be rebuilt without migrating notes. Format migrations require dry-run, diff, backup, atomic apply and rollback. Unknown future formats fail closed for writes.
