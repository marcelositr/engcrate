# Git workflow for an Engcrate instance

An Engcrate instance is a normal directory intended to live in its own private Git repository, separate from the Engcrate product repository. Git is the only synchronization mechanism. Engcrate never commits, pushes, pulls or resolves conflicts automatically.

## What Git tracks

The instance marker at `.engcrate/instance.json` belongs to the instance and should be committed. Markdown notes, project files, templates and attachments are also part of the repository.

The machine-local instance registry is stored outside the instance and is not synchronized. The derived search index and temporary/cache directories are ignored by the instance template's `.gitignore`, including `.engcrate/index.sqlite`. Markdown and Git history remain the source of truth.

Keep the remote private when the instance contains private project knowledge. Review staged changes for credentials, tokens, private keys and unrelated personal data before every commit.

## Start a work session

Run these commands from the instance root:

```sh
git status --short
git pull --ff-only origin main
```

The pull command is intended for a clean working tree and a branch that can be advanced by fast-forward. If `git status --short` reports local changes, inspect them first. Commit work you intend to keep or deliberately preserve it before synchronizing; do not discard it just to make the pull succeed.

If the repository uses a different default branch, replace `main` with that branch.

## Save and publish changes

Review the changes, stage only the files you intend to publish, inspect the staged diff, then commit and push:

```sh
git status --short
git diff
git add <PATHS>
git diff --cached --check
git diff --cached
git commit -m "Describe the knowledge update"
git push origin main
```

Use explicit paths with `git add` when practical. Do not assume every untracked file belongs in the repository. The staged diff is the final review before the commit.

A commit is local history until it is pushed. A push sends those commits to the configured remote. Both actions are always initiated by the user.

## Work from more than one machine

At the beginning of each session, pull before editing. After committing, push your changes.

If a push is rejected because the remote has commits that are not in your local branch, first make sure the working tree is clean. Then fetch and rebase your local commits on top of the remote branch:

```sh
git status --short
git fetch origin
git rebase origin/main
```

If Git reports a conflict:

1. Run `git status` to identify the conflicted files.
2. Open each file and resolve the `<<<<<<<`, `=======` and `>>>>>>>` sections, keeping the intended content.
3. Stage each resolved file with `git add <PATH>`.
4. Continue with `git rebase --continue`.
5. Repeat until the rebase finishes, review the resulting history and working tree, then push.

If you do not want to continue a rebase, `git rebase --abort` returns the branch to its pre-rebase state. Do not use force push to overwrite remote history. If the conflict is unclear, stop and preserve both versions before changing anything.

## Clone or move an instance

A clone contains the tracked instance marker, but it does not contain the machine-local registry. Register the clone on the new machine:

```sh
git clone <PRIVATE_REMOTE_URL> <INSTANCE_PATH>
engcrate instance register <INSTANCE_PATH>
engcrate instance list
```

Registration verifies the marker and adds or updates the local registry entry. It does not select the instance as the default. To select it, use the UUID shown by `instance list`:

```sh
engcrate instance use <INSTANCE_UUID>
```

Alternatively, select the path for one command with `engcrate --instance <INSTANCE_PATH> <COMMAND>`.

When moving an existing instance to a new path on the same machine, run `engcrate instance register <NEW_PATH>`. The marker UUID lets Engcrate update the machine-local registry path. The registry itself is never copied through Git.

## Restore a file from Git history

Inspect the file's history and the version you intend to recover:

```sh
git log --oneline -- <PATH>
git show <COMMIT>:<PATH>
```

To restore that version into the working tree:

```sh
git restore --source=<COMMIT> -- <PATH>
git diff -- <PATH>
```

Review the result, then stage and commit the restoration if it is correct. This restores only the selected path; it does not roll back the entire instance. Avoid `git reset --hard`, `git clean -fd` and force push as routine recovery methods because they can destroy unrelated work.

## Safety checklist

- Keep the instance repository separate from the Engcrate product checkout.
- Use a private remote for private knowledge.
- Pull before starting work on another machine.
- Review `git status` and the staged diff before committing.
- Resolve conflicts deliberately; do not overwrite remote history.
- Remember that the local registry is machine-specific and the search index is rebuildable.
- Engcrate performs no Git operation on your behalf.
