# Locking files

Files like textures, models, audio and scenes can't be merged. When two people change the same one, one of them has to throw their work away. File locks prevent that: while you hold the lock on a file, nobody else can commit changes to it.

Your server's admin chooses which files are locked by setting up [lock rules](../admin/lock-rules.md). Each lock is *toward* a destination branch, usually `main`, and lasts until your change reaches that branch.

> [!NOTE]
> A lock doesn't stop anyone editing the file on their own computer. It stops them committing it. Check a file's lock before you start work on it, so you don't make changes you can't commit.

## Locking a file

While a workspace is open in the GUI client, PolymerVCS locks a file as soon as you save a change to it, if a lock rule covers it. You don't have to do anything.

If a file can't be locked, a warning at the top of the **Pending Changes** tab says which file and why. Usually someone else has it locked, or there's a newer version of it that you don't have. See [When a file can't be locked](#when-a-file-cant-be-locked).

Changes you made while the workspace wasn't open in the GUI client aren't locked yet. To lock them, select them in **Pending Changes**, right-click, and click **Lock**. Committing a file takes its lock too, if nobody else has it.

To lock a file before you change it, use [`pvcs lock`](command-line.md#pvcs-lock-paths).

## Lock badges

In **Pending Changes**, each file that a lock rule covers has a badge:

| Badge | What it means |
| --- | --- |
| **Locked** | You hold the lock. |
| **Locked by** *someone* | Someone else holds the lock, so you can't commit this file. |
| **Retained** | A commit on another branch holds the lock, until that commit reaches the destination branch. See [How long a lock lasts](#how-long-a-lock-lasts). |
| **Not locked** | Nobody holds the lock. Committing takes it, if nobody else has taken it first. |

Hover over a badge to see the destination branch, and which workspace holds the lock.

To see every lock on the server, open the **File Locks** page in the server's web UI, or run [`pvcs locks`](command-line.md#pvcs-locks).

## How long a lock lasts

When you commit a locked file on its destination branch, the lock is released.

When you commit it on another branch, such as `main/feature` for a lock toward `main`, the lock is **Retained** by your commit. Nobody else can change the file until your version of it reaches `main`. Once you [merge](merging.md) your branch into `main` and commit the merge, the lock is released.

Someone who needs to change a retained file sooner can merge your commit into their own branch first. Once they have your version, they can lock it.

## Releasing a lock

If you decide not to change a file after all, release its lock so that others can have it. Right-click the file in **Pending Changes** and click **Release lock**. [Undoing](committing-changes.md#undoing-changes) a change also releases its lock.

If you've already committed a version of the file, releasing its lock goes back to **Retained**, so your commit keeps it until it reaches the destination branch.

Admins can release or remove anyone's lock. See [Seeing and releasing locks](../admin/lock-rules.md#seeing-and-releasing-locks).

## When a file can't be locked

The warning, or the error when you commit, says why:

- **… is locked by someone else, in their workspace …** Ask them to commit their change, or to release the lock. Their name is on the file's badge.
- **… can only be changed from its latest version, which is on …** Someone has committed a newer version of the file on the branch it names. Your change was made to an older version, and committing it would overwrite theirs. Copy your version of the file out of the workspace if you want to keep it, [undo](committing-changes.md#undoing-changes) your change, merge from that branch to get the latest version, and then make your change again.

A commit fails if any file in it is locked by someone else, or isn't based on its latest version. To commit everything else in the meantime, uncheck those files.
