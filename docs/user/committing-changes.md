# Committing changes

## Seeing your changes

The **Pending Changes** tab lists how your workspace differs from its working commit, in four groups:

| Group | Badge | What's in it |
| --- | --- | --- |
| Changed items | C | Files you've edited |
| Added items | A | New files and folders |
| Deleted items | D | Files and folders you've deleted |
| Renamed items | R | Files and folders you've renamed or moved |

While a workspace is open in the GUI client, PolymerVCS watches its folder, and your changes appear as you make them. Changes made while the workspace wasn't open don't appear until you click the **Refresh** button, at the top of the tab.

Files that match a pattern in a `.pvcsignore` file aren't listed. See [Ignoring files](ignoring-files.md).

## Choosing what to commit

Each item has a checkbox. The checked items are the ones the next commit includes, and the ones **Undo** reverts. New changes start out checked, so uncheck anything you want to leave out. The checkbox on a group's heading checks or unchecks everything in the group.

To select several items, click one, then Shift-click or Ctrl-click others (Cmd-click on macOS). Right-click the selection for what you can do with it.

## Committing

1. Describe your change in the **Comment** box.
2. Click **Commit**.

PolymerVCS uploads the checked changes, and records them as a new commit on your workspace's working branch. Unchecked changes stay pending.

You can only commit when your workspace is on its branch's latest commit. If it's on an older one, [create a branch](branches.md#creating-a-branch) from that commit, and commit there. To stay on the same branch when someone else commits to it, [get their changes](branches.md#getting-your-teams-latest-changes) before you start work.

## Names that can't be committed

Everyone on your team has to be able to write the repository's files, whether they use Windows, macOS or Linux. So PolymerVCS refuses a file or folder whose name:

- is a Windows device name, in any case, even with an extension: `CON`, `PRN`, `AUX`, `NUL`, `COM1` to `COM9`, `LPT0` to `LPT9`, `CONIN$` or `CONOUT$`, such as `aux.png` or `nul.txt`,
- has any of `< > : " | ? * \` in it, or a control character, such as a tab,
- ends in a dot or a space,
- is `.pvcsignore` spelled another way, such as `.PvcsIgnore`,
- isn't valid UTF-8, which can only happen on Linux.

Names that Windows or macOS read as `.pvcs`, such as `.PVCS`, are always ignored instead. See [Ignoring files](ignoring-files.md).

A folder also can't have two names that some systems treat as the same, such as `README.md` and `Readme.md`. Only Linux lets you make both, and the server refuses a commit that has both.

When you add or rename a file with a name like these, the GUI client says why, and the file isn't listed in **Pending Changes**. Rename it, or if it doesn't belong in the repository, [ignore it](ignoring-files.md). Until you do, **Refresh**, `pvcs refresh-pending` and `pvcs switch` stop with an error that names it.

## Undoing changes

**Undo** puts every checked item back the way it is in your workspace's working commit. Edits are discarded, deleted files come back, and added files are deleted.

> [!CAUTION]
> Undos cannot be undone. The edits it discards and the added files it deletes are gone for good, so uncheck anything you want to keep first.

## Comparing a file with its committed version

Right-click a changed file and click **Diff to workspace**. Your diff tool opens with the committed version on one side and yours on the other. With several files selected, it opens once for each. Choose a diff tool in [Settings](tools.md) first. Folders can't be diffed.

## Looking at a commit

In **Branch Explorer**, select a commit, then click **Details** to see what it changed. Right-click a file there to diff it with the commit before.

## Changing a commit's comment

Right-click a commit in **Branch Explorer** or **Commits** and click **Change Message**, or click **Edit** next to the message in the commit's [details](#looking-at-a-commit). Enter the new comment, and click **Save**.

What you can change depends on your role. Usually you can change the comments of your own commits, and admins can change anyone's.

## Deleting a commit

Right-click a commit in **Branch Explorer** or **Commits**, click **Delete commit**, then click **Delete**. A commit can only be deleted when:

- it's the latest commit on its branch,
- no branch has been created from it,
- it hasn't been merged into another branch, and isn't being merged from in your workspace.

If your workspace is on the commit you're deleting, commit or undo your pending changes first. The workspace then moves back to the commit before it. Other people's workspaces on the commit move back too. See [When your branch or commit is deleted](branches.md#when-your-branch-or-commit-is-deleted).

> [!CAUTION]
> Deleting a commit cannot be undone.
