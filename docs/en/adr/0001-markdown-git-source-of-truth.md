# ADR 0001: Markdown and Git are the source of truth

Status: Accepted. Date: 2026-12-23.

Context: content must remain portable and inspectable without a proprietary runtime; synchronization must be under user control.

Decision: canonical content is Markdown in a Git repository. SQLite is derived only. Git commits and pushes are manual user actions.

Consequences: files remain readable and portable. CLI cannot assume Git is installed for reading/export. No automatic commits or pushes.
