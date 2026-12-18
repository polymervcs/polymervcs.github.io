# Command line

`pvcs` is the PolymerVCS command-line client. It's installed along with the GUI client on Windows and macOS, and in its own package on Linux. See [Install clients](install.md).

`pvcs` uses the GUI client's sign-ins, so once you've signed in to a server in the GUI client, `pvcs` is signed in to it too.

Run the commands that work on a workspace from the workspace's top folder, the one with `.pvcs` in it. Running them from a folder inside it doesn't work.

> [!NOTE]
> `pvcs` only covers part of what the GUI client does so far. Use the GUI client for diffs, resolving merges, undoing changes, and deleting commits.

## Getting started

```bash
pvcs signin
pvcs create-workspace pvcs.example.com my-game
cd my-game
```

## Commands

### `pvcs signin`

Signs in to a server. It asks for the server's address, such as `pvcs.example.com` or `192.168.1.20:3000`, then your email address, then your password, which isn't shown as you type it. Each one is checked before the next is asked for, so a mistyped address doesn't cost you a password. See [Signing in](getting-started.md#signing-in).

```text
$ pvcs signin
Server URL: pvcs.example.com
Email: you@example.com
Password:
```

To sign in without being asked, such as in a script or CI, set any of these environment variables. `pvcs signin` only asks for the ones that aren't set. An empty variable counts as not set.

| Variable | Holds |
| --- | --- |
| `PVCS_SERVER_URL` | The server's address |
| `PVCS_EMAIL` | Your email address |
| `PVCS_PASSWORD` | Your password |

When `pvcs` isn't run in a terminal, it reads whatever it still needs from its input instead, one per line in the order above, so they can be piped in:

```bash
printf '%s\n' "$PASSWORD" | PVCS_SERVER_URL=pvcs.example.com PVCS_EMAIL=you@example.com pvcs signin
```

Your sign-in is kept in your computer's keyring, shared with the GUI client. See [Where settings are kept](tools.md#where-settings-are-kept). If you haven't used PolymerVCS for about a day, the sign-in expires, and commands stop with **Your session for … has expired**. Run `pvcs signin` again.

#### In CI

A CI job usually starts on a fresh machine or container, with no sign-in, and runners can sit unused for longer than a sign-in lasts. So run `pvcs signin` at the start of every job, with the variables above set from your CI's secrets:

```bash
pvcs signin
pvcs create-workspace "$PVCS_SERVER_URL" build
cd build
```

On Linux, CI machines rarely run a Secret Service, so `pvcs` keeps the sign-in in the kernel keyring instead. If that isn't available either, as in some containers, `pvcs signin` fails with **No keyring is available to keep your session in**. Then run the job somewhere the kernel keyring can be used.

### `pvcs signout`

Signs out of the current workspace's server on this computer, in the GUI client as well. Like the other workspace commands, run it from a workspace's top folder. To sign out of a server you have no workspace for, use **Sign out** in the GUI client.

### `pvcs create-workspace <server-url> <name>`

Creates a workspace in a new folder called `<name>`, in the current folder, and fills it with the files from the latest commit on `main`.

### `pvcs status`

Shows the workspace's name and which branch it's on. It doesn't list pending changes yet, so ignore the **No changes detected** at the end, and use the GUI client's **Pending Changes** tab to see them.

### `pvcs refresh-pending`

Looks through the workspace for changes, and updates its pending changes. The GUI client does this as you work, but `pvcs` doesn't, so run this before you commit with `pvcs`.

### `pvcs commit <comment>`

Commits the checked pending changes, with `<comment>` as the commit's comment. Put the comment in quotes when it has spaces in it:

```bash
pvcs refresh-pending
pvcs commit "Add the forest level"
```

### `pvcs find branches`

Lists every branch, by its full name.

### `pvcs find commits`

Lists every commit, as its ID, then `/`, then its comment.

### `pvcs branch <name>`

Creates a branch called `<name>` from the workspace's commit. The workspace stays where it is.

### `pvcs rename-branch <branch> <new-name>`

Renames a branch, given by its full name, such as `main/feature`. `<new-name>` is just the branch's own name, not a full name, so this turns `main/feature` into `main/forest`:

```bash
pvcs rename-branch main/feature forest
```

See [Renaming a branch](branches.md#renaming-a-branch).

### `pvcs delete-branch <branch>`

Deletes a branch, given by its full name. The rules are the same as in the GUI client, and if the branch can't be deleted, it says why. See [Deleting a branch](branches.md#deleting-a-branch).

> [!CAUTION]
> `pvcs delete-branch` doesn't ask you to confirm first, and deleting a branch cannot be undone.

### `pvcs switch <branch>`

Moves the workspace to the latest commit of a branch, given by its full name, such as `main/feature`, and rewrites its files to match. Files that a `.pvcsignore` ignores are left as they are.

It looks through the workspace for changes first, like [`pvcs refresh-pending`](#pvcs-refresh-pending), and doesn't switch while you have pending changes, or while a merge is in progress. See [Switching branches](branches.md#switching-branches).

Give it the branch the workspace is already on to move up to that branch's latest commit, with the commits others have made since. See [Getting your team's latest changes](branches.md#getting-your-teams-latest-changes).

### `pvcs merge-from-branch <branch>`

Starts merging from the latest commit of a branch, given by its full name. Like in the GUI client, the workspace can't have pending changes. Resolve and apply the merge in the GUI client. See [Merging](merging.md).

### `pvcs lock <paths>`

Locks one or more files, given by their paths in the workspace, such as `art/hero.png`. Either every file is locked or none is: if one of them can't be, it says which and why. Unlike the GUI client, `pvcs` doesn't lock files as you change them, so lock them before you start. See [Locking files](locking-files.md).

```bash
pvcs lock art/hero.png levels/forest.umap
```

### `pvcs locks`

Lists the files that are locked, with who has each one, in which workspace, and the branches it's locked toward and held on. Add `--mine` to list only your locks, and `--all` to list **Retained** locks too.

### `pvcs unlock <paths>`

Releases the locks on one or more files. Add `--remove` to delete the locks, even where a commit retains them. See [Releasing a lock](locking-files.md#releasing-a-lock).

### `pvcs update`

Checks whether there's a newer version of PolymerVCS.

### `pvcs --help` and `pvcs --version`

Lists the commands, or shows which version you have.

## Exit status

For scripts and CI, `pvcs` exits with:

| Status | When |
| --- | --- |
| `0` | The command worked. |
| `1` | The command failed. Why is printed to standard error. |
| `2` | The command or its arguments weren't understood, such as a misspelled command or a missing argument. |

Output that a command lists, such as `pvcs find branches`, goes to standard output. `pvcs update` exits with `0` whether or not there's a newer version, so check what it prints instead.

## Not available yet

`pvcs --help` also lists `merge-resolve`, which doesn't work yet.
