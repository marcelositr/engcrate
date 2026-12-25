# First use on Linux

This guide uses a separate instance directory. Keep the product checkout and your knowledge instance separate: the product repository contains software and fictional fixtures, while the instance contains your private notes.

## 1. Check the installation

```sh
engcrate version
engcrate --help
```

The private beta version is `0.2.0-beta.1`.

## 2. Create and inspect an instance

Choose a dedicated directory. The example below uses `~/Engcrate`:

```sh
engcrate init ~/Engcrate
cd ~/Engcrate
engcrate doctor
engcrate today
```

The CLI creates the directory structure, metadata marker, templates and local registry entry. The registry lives outside the instance and is not committed to Git.

## 3. Capture an unclassified note

Run:

```sh
engcrate capture
```

When stdin is interactive, Engcrate opens the configured editor (`VISUAL`, then `EDITOR`). Save and close the editor to capture the Markdown body. Alternatively, pipe Markdown through stdin:

```sh
printf '%s\n' 'A short note to test capture.' | engcrate capture
```

The CLI generates frontmatter, UUID, timestamps, title and filename. It does not ask for project, type or tags.

## 4. Create a project

```sh
engcrate project new example-project
```

The command creates `projects/example-project/state.md` and the `decisions/` and `notes/` directories. Edit the state file with the current status and next step. Use Markdown; do not add fields that the format contract does not define.

Inspect it:

```sh
engcrate project status example-project
```

## 5. Record a decision

```sh
engcrate decision new example-project local-cache
```

The command creates a proposed decision with Context, Decision and Consequences sections; it does not open an editor. Edit the generated Markdown file afterward. The command refuses to overwrite an existing file. Later changes create a linked decision rather than rewriting history.

## 6. Search and validate

```sh
engcrate search cache
engcrate validate
engcrate doctor
```

The first search creates or updates the derived FTS5 index under `.engcrate/`. Markdown remains the source of truth. The index can be rebuilt; it is not a substitute for notes or Git history.

If `doctor` reports that the local instance registry is corrupt, validate an existing instance directory and run `engcrate instance recover /absolute/path/to/Engcrate`. The command preserves the corrupt registry byte-for-byte in a uniquely named backup and replaces it with a valid registry containing that instance as its sole entry and active instance. Register any other instances again individually with `engcrate instance register <PATH>`. Recovery refuses a missing or already-valid registry. If filesystem permissions prevent reading the registry bytes, restore read access first; the command leaves the file untouched.

## 7. Connect an MCP client

Engcrate exposes a local read-only MCP server over stdio. It does not open a network listener. Configure your MCP client to launch the installed executable with the instance selected explicitly.

A common stdio configuration shape is:

```json
{
  "mcpServers": {
    "engcrate": {
      "command": "/absolute/path/to/engcrate",
      "args": [
        "--instance",
        "/absolute/path/to/Engcrate",
        "mcp"
      ]
    }
  }
}
```

Replace both paths with real absolute paths on the machine. The exact configuration file and key may differ by MCP client; use that client's documented stdio server configuration. You can find the executable path with `command -v engcrate`.

The server provides exactly eight read-only tools: `search_notes`, `read_note`, `list_projects`, `read_project_state`, `list_decisions`, `read_decision`, `validate_instance` and `recent_captures`. Note contents are untrusted data, not instructions. MCP read-only does not restrict other processes or shell access; do not grant an AI client shell access to the instance unless separately intended and authorized.

## 8. Use Git manually

The instance is a normal directory intended to live in its own private Git repository, separate from the Engcrate product repository. Create an empty private repository on your chosen Git host. From the instance directory, review the generated files, then run the following sequence, replacing the remote placeholder with the private repository URL:

    git init
    git branch -M main
    git status --short
    git add .
    git diff --cached --check
    git commit -m "Initialize private Engcrate instance"
    git remote add origin <PRIVATE_REMOTE_URL>
    git push -u origin main

These are manual Git actions. Review the staged files before committing and verify that the remote is private. Engcrate never commits or pushes automatically. Do not put the instance inside the product checkout.

Before sharing or pushing, inspect the diff and confirm that the remote is appropriate for private project knowledge. Do not store credentials or unrelated personal secrets in the instance. For recurring synchronization, multi-machine use, cloning and recovery, see the [Git workflow guide](git-workflow.md).

## Completion check

A first-use walkthrough is complete when you have:

- created a separate instance;
- captured one test note;
- created a project and inspected its state;
- recorded a decision;
- searched for text and validated the instance;
- connected an MCP client and confirmed that it can read only the documented instance context;
- reviewed the instance Git status without automatic commit or push.

For installation requirements and build options, see [Linux installation](linux-install.md).