# Concepts

## Servers and repositories

Each PolymerVCS server holds one, and only one, repository: the database containing every file, branch, commit and the entire history of the project.

## Workspaces

A workspace is a folder on your computer where you manage your ongoing work with a project, and get updates from the connected server & repository.

You can have as many workspaces as you like, on whichever machines you like, including several of the same repository.

Each workspace contains a hidden `.pvcs` folder. This is where PolymerVCS stores the behind-the-scenes workspace info, and a local copy of the repository. **Do Not** modify anything in this folder.

## Branches

Every repository starts with one branch, `main`. Each other branch is created from a commit on an existing branch, which makes it a child of that branch.

A branch's full name shows where it is in this tree. A branch called `feature`, created from a commit on `main`, has the full name `main/feature`, and a branch called `experiment` created from it is `main/feature/experiment`. No branches with the same parent can have the same name.

## Commits

A commit records a set of changes to the repository's files. Every commit lives on a given branch, and has comment describing its changes.

## Your workspace's commit

A workspace is always either working off of a given commit, or an empty branch. The GUI client shows the name of its branch at the top of the window, as `branch @ server URL`. Switching moves the workspace to another branch or commit, and rewrites its files to match.

## Pending changes

Pending changes describe what's been changed, added, deleted, moved, or renamed, from the workspace's working commit.

## Merging

Merging brings the changes from another commit into your workspace. For example, you merge a finished feature branch into `main`, or merge `main` into your own branch to catch up with your team. Changes that don't overlap are combined for you. Files that were changed on both sides are conflicts, and you choose how to resolve each one. Then you commit the result. See [Merging](merging.md).

## File locks

Some files, like textures, 3D models, and audio can't be merged. A file lock makes sure only one person changes such a file at a time: while you hold its lock, nobody else can commit changes to it. Your server's admin chooses which files are locked by setting up [lock rules](../admin/lock-rules.md), and the GUI client locks a file as soon as you save a change to it.

Each lock is *toward* a destination branch, usually `main`. Committing the file on that branch releases the lock. Committing it on another branch, such as `main/feature`, means the lock is **Retained** by your commit until you merge it into the destination branch. See [Locking files](locking-files.md).
