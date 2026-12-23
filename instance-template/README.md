# Engcrate instance

This directory is an Engcrate knowledge instance. Markdown files are the source of truth. Git is the only synchronization mechanism.

## Start here

- Capture unclassified context with `engcrate capture`.
- Create a project with `engcrate project new <slug>`.
- Keep current status and next step in `projects/<slug>/state.md`.
- Record decisions in `projects/<slug>/decisions/`.
- Run `engcrate validate` before committing changes.

The templates in `templates/` are starting points. Replace all placeholder values before using a template as a managed note.

## Instance metadata

The `.engcrate/instance.json` marker identifies this instance. The machine-local registry is stored outside this directory and is not synchronized through Git.
