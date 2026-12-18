# Merging

Merging brings the changes from another commit into your workspace's branch. You might merge a finished feature branch into `main`, or merge `main` into your own branch to catch up with your team.

Changes are merged *into* your workspace, so first switch to the branch that should get them, at its latest commit.

## Starting a merge

1. Commit or undo your pending changes. A merge can't start while you have any.
2. [Switch](branches.md#switching-branches) to the branch you're merging into.
3. Right-click the commit to merge from, usually the latest commit of the other branch, in **Branch Explorer** or **Commits**, and click **Merge from this commit**.

PolymerVCS compares both sides with the last commit they have in common, and opens the **Merge** tab. A workspace can only have one merge in progress at a time.

There's nothing to merge from a commit that's already part of your branch's history, such as a commit you've merged before, or the commit on `main` that your branch was created from. PolymerVCS says **Commit … is already in the history of commit …**, and doesn't start a merge.

## Resolving conflicts

The top of the **Merge** tab says which branch you're merging from, and how many of the conflicts are resolved. Below that are:

- **Conflicting items**, which were changed on both sides, or which have [the same name as one of yours](#files-with-the-same-name). You resolve each of these.
- **Changed items**, **Added items** and **Deleted items**, which were only changed on the other side. They're merged for you when you apply the merge.

To resolve conflicts, select them, right-click, and choose one of:

- **Keep incoming changes**, to use the version from the branch you're merging from.
- **Keep workspace changes**, to keep your branch's version.
- **Merge in external tool**, to combine the two in your merge tool. It opens with your version, the incoming version, and the version both started from. The conflict is resolved once you save the merged file and close the tool. If you close it without saving, the conflict stays unresolved. Choose a merge tool in [Settings](tools.md) first.

A resolved conflict is written to your workspace straight away, and listed in the **Pending Changes** tab under **Merged changed items**, **Merged added items** or **Merged deleted items**. To see what you've changed in one since resolving it, right-click it there and click **Diff to merge resolution**. To change your mind about one, right-click it there and click **Undo resolution**. That's only there until you apply the merge. After that, to start over, [cancel the merge](#cancelling-a-merge).

### Files with the same name

Some systems, such as Windows and macOS, treat names that only differ in case as the same name, like `README.md` and `Readme.md`. Some also treat different forms of the same accented letter as the same. So a folder can't have both, and a commit can't either.

If the branch you're merging from adds a file or folder with the same name as one your branch has in the same folder, it's a conflict. It's listed with the name of yours after it, such as `Readme.md (same name as README.md)`. Only one of the two can be kept, so choose:

- **Keep incoming changes**, to delete your file or folder, along with any ignored files in it, and use the incoming one.
- **Keep workspace changes**, to keep yours, and leave the incoming one out of the merge.

These can't be merged in an external tool.

## Applying and committing the merge

Once every conflict is resolved, click **Apply Merge**. PolymerVCS writes the rest of the other side's changes into your workspace, and the **Merge** tab closes.

Like starting a merge, applying it needs no pending changes. That includes changes you've made since starting the merge, even to the files whose conflicts you've resolved. Undo them first. To keep one, copy the file somewhere safe before you undo it, and make the change again once you've applied the merge.

The merged changes are now pending changes. Check that everything works, then [commit](committing-changes.md#committing) as usual. A merge commit has to include every pending change, so leave them all checked. In **Branch Explorer**, an arrow shows where the merge came from.

## Cancelling a merge

Click the **Cancel merge** button next to the name of the branch you're merging from. Each file the merge wrote goes back to how it was before the merge. If you've changed one of them since, undo that change first.

## From the command line

`pvcs merge-from-branch <branch>` starts a merge from the latest commit of a branch, given by its full name. Resolve and apply it in the GUI client.
