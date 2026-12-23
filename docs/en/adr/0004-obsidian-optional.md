# ADR 0004: Obsidian is optional

Status: Accepted. Date: 2026-12-23.

Context: vault must not depend on one editor or proprietary link syntax.

Decision: standard Markdown and relative links. Obsidian is optional. Ignore .obsidian/ by default and convert resolvable wikilinks during import.

Consequences: vault works in any Markdown editor. Ambiguous/unresolved links are reported, never guessed.
