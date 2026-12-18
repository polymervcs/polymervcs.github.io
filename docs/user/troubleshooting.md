# Troubleshooting

## Signing in

**Sign in Failed. Please check your username and password.**\
Check the server's address as well as your email address and password. A server with a domain name, such as `pvcs.example.com`, needs no port. One reached by IP address needs its port, such as `192.168.1.20:3000`. If you haven't [accepted your invite](getting-started.md#accepting-your-invite) yet, do that first. If you've forgotten your password, [reset it](account.md#resetting-a-forgotten-password). If it still fails, check with your admin that the server is running and that your computer can reach it.

**Enter a domain name, or an IP address for a server without TLS**, **Enter a server address, like …**, **… isn't a server address**\
The server's address is empty, or isn't in a form PolymerVCS understands. Enter a domain name, such as `pvcs.example.com`, or an IP address and port, such as `192.168.1.20:3000`, without anything after it.

**I can't reach a server by its name.**\
PolymerVCS only reaches a server by name over HTTPS. If your server doesn't have [HTTPS](../admin/https.md), use its IP address and port instead. If it does, check with your admin that UDP port 443 is open, as PolymerVCS connects over HTTP/3.

**Couldn't reach the server at …**\
PolymerVCS checks that it can reach the server before it uploads a commit, and couldn't. Your changes are still pending, so commit again once it can. Check your network connection, and with your admin that the server is running. For a server reached by name, UDP port 443 has to be open too, as above.

**Your session for … has expired. Please sign in again.**\
You haven't used PolymerVCS for a while. Sign in again in the GUI client, or with [`pvcs signin`](command-line.md#pvcs-signin).

**You are not signed in to …**\
`pvcs` has no sign-in for that server. Sign in with the GUI client, or with `pvcs signin`. On Linux without a Secret Service running, such as over SSH, sign-ins are forgotten when the computer restarts. See [Where settings are kept](tools.md#where-settings-are-kept).

**Please unlock your Keyring and try again**, **Keyring Locked**\
On Linux, the Secret Service that keeps your sign-ins is locked. Unlock it, such as with your desktop's passwords app, then run the command again, or click **Try Again** in the GUI client.

**No keyring is available to keep your session in**, **Couldn't open the macOS Keychain …**, **Couldn't open the Windows Credential Manager …**\
PolymerVCS couldn't reach your computer's keyring, so it can't keep you signed in. On Linux, check that GNOME Keyring, KWallet or another Secret Service is running, or that the kernel keyring is available. See [Where settings are kept](tools.md#where-settings-are-kept).

**Your saved session for … couldn't be read. Please sign in again.**\
The sign-in in your keyring is damaged. Sign in again to replace it.

**No server URL given: set PVCS_SERVER_URL or enter it when asked**, **No email given …**, **No password given …**\
`pvcs signin` ran out of input before it had everything it needed. Set the environment variable it names, or give it one line of input for each value that isn't set. See [`pvcs signin`](command-line.md#pvcs-signin).

**Server URL is empty**, **Email is empty**, **Password is empty**\
`pvcs signin` got a blank line, or a variable or line with only spaces in it. In a script, check that each variable or line has a value, such as a CI secret that's actually set.

**Email is invalid**\
What `pvcs signin` was given isn't an email address, so it wasn't sent to the server. Check for a typo, or a `PVCS_EMAIL` that holds the wrong value.

**No commands specified**\
`pvcs` was run without a command. Run <code class="copy">pvcs --help</code> to list them.

## Passwords

**There's no Forgot your password? link.**\
The server can't send email, so it can't send you a reset link. Ask your admin to [reset your password](../admin/users.md#resetting-someones-password).

**I didn't get a password reset email.**\
Check your spam folder. The server sends at most one link every 5 minutes, and none to an account that hasn't [accepted its invite](getting-started.md#accepting-your-invite). If it still doesn't arrive, ask your admin to check the server's [logs](../admin/maintenance.md#logs), or to reset your password for you.

**This password reset link is not valid**, **This password reset link has expired**\
The link has already been used, a newer one has replaced it, or it's more than 24 hours old. [Ask for a new one](account.md#resetting-a-forgotten-password), and use the newest email.

**This server cannot send emails, ask an administrator to reset your password**\
The server can't email you a reset link. Ask your admin to [reset your password](../admin/users.md#resetting-someones-password).

**Your current password is incorrect**\
To change your password, enter the one you use now first. If you've forgotten it, [reset it](account.md#resetting-a-forgotten-password) instead.

**Your new password must be different from your current one**\
Choose a password you aren't already using.

**Password is too weak**\
Choose a stronger password, until the strength bar turns green. A longer one, of several unrelated words, works well.

## Pending changes

**A change I made isn't listed.**\
Changes made while the workspace wasn't open in the GUI client, or with `pvcs`, only appear once you click **Refresh** in **Pending Changes**. If it's still missing, check whether a [`.pvcsignore`](ignoring-files.md) pattern matches it.

**None of the pending changes are marked to be committed**\
Check at least one item in **Pending Changes** before you commit.

**Nothing to commit**\
Your workspace has no pending changes. If you made changes while the workspace wasn't open in the GUI client, or with `pvcs`, click **Refresh** in **Pending Changes**, or run [`pvcs refresh-pending`](command-line.md#pvcs-refresh-pending), then commit.

**… can't be committed: …**\
A file or folder has a name that some systems can't write, such as `aux.png` or `notes?.txt`. The end of the message says what's wrong with it. Rename it, or [ignore it](ignoring-files.md) if it doesn't belong in the repository. See [Names that can't be committed](committing-changes.md#names-that-cant-be-committed).

**… isn't valid UTF-8**\
On Linux, a file or folder's name has bytes in it that aren't text. Rename it, or [ignore it](ignoring-files.md).

**… and … can't both be in a commit: some systems read them as one name**\
A folder has two names that only differ in case, such as `README.md` and `Readme.md`, which Windows and macOS can't have side by side. Rename or delete one of them. See [Names that can't be committed](committing-changes.md#names-that-cant-be-committed).

**Changes made in the workspace won't show until it's refreshed**\
The GUI client couldn't watch the workspace's folder for changes. Click **Refresh** in **Pending Changes** to see your changes, and again after making more. Reopening the workspace tries watching it again. The GUI client's [logs](tools.md#logs) say why it couldn't.

**A commit on this branch already has this parent. Commit from the branch's latest commit or create a new branch**\
Your workspace is on an older commit of its branch, usually because someone else has committed to it since, and new commits only go on a branch's latest commit. Create a branch from your workspace's commit and commit there. To switch to the new branch, you need to have no pending changes, so if you've already made changes, copy the changed files somewhere safe, undo them, create and switch to the branch, then copy them back.

## Commits

**The workspace is on this commit, so its pending changes must be committed or undone before it can be deleted**\
Deleting the commit your workspace is on moves the workspace back to the commit before it, which can't be done while you have pending changes. Commit or undo them first. See [Deleting a commit](committing-changes.md#deleting-a-commit).

**This commit is being merged from and cannot be deleted**\
Your workspace has a merge in progress from this commit. Finish the merge by applying and committing it, or [cancel it](merging.md#cancelling-a-merge), then delete the commit.

## Branches

**Branch … not found**, **Branch named … not found**\
`pvcs` was given a branch that doesn't exist. Give the branch's full name, such as `main/feature`, not just `feature`. Run [`pvcs find branches`](command-line.md#pvcs-find-branches) to list them.

**Enter a branch name**, **Branch names can't contain /, which separates the names in a full name like main/feature**\
A new name for a branch has to be just its own name, such as `feature`, not a full name like `main/feature`. To make a branch under another one, create it from a commit on that branch. See [Creating a branch](branches.md#creating-a-branch).

**The workspace's branch no longer exists**\
Someone has deleted the branch your workspace is on, and your workspace hasn't caught up with the server yet. Try again. Once it catches up, it moves off the deleted branch. See [When your branch or commit is deleted](branches.md#when-your-branch-or-commit-is-deleted).

## Switching

**Cannot switch while the workspace has pending changes**\
Commit or undo your pending changes, then switch. `pvcs switch` looks through the workspace for changes first, so it also finds ones the GUI client hasn't listed yet.

**Cannot switch while a merge is in progress**\
Finish the merge by applying and committing it, or cancel it.

## Merging

**Branch does not exist**, **Workspace has no commit to merge into**\
You can't merge into a branch that doesn't have any commits yet. Commit something on it first.

**Branch named … has no commits**\
`pvcs merge-from-branch` was given a branch that doesn't have any commits yet, so there's nothing to merge from it.

**Merge already in progress**\
A workspace has one merge at a time. Finish or cancel the current one first.

**Cannot start a merge while the workspace has pending changes**\
Commit or undo your pending changes, then start the merge again. See [Starting a merge](merging.md#starting-a-merge).

**Cannot merge commit into itself**\
You chose to merge from the commit your workspace is already on, such as by running `pvcs merge-from-branch` with your workspace's own branch. Merge from a commit on the other branch.

**Commit … is already in the history of commit …**\
The commit you chose to merge from is already part of your branch, so there's nothing to merge. You may have merged it before, or your branch may have been created from it. Only commits made on the other branch since then can be merged. See [Starting a merge](merging.md#starting-a-merge).

**… has already been resolved, so undo its resolution first**\
You chose how to resolve a conflict that's already resolved. To change how it's resolved, right-click it under **Merged changed items**, **Merged added items** or **Merged deleted items** in **Pending Changes**, click **Undo resolution**, then resolve it again.

**… and … can't both be kept, as some systems read them as one name, so keep one side**\
The conflict is between two files or folders with the same name, which can't be merged in an external tool. Choose **Keep incoming changes** or **Keep workspace changes** instead. See [Files with the same name](merging.md#files-with-the-same-name).

**… has been deleted or renamed, so undo that before resolving …**\
The conflict is in a folder you've deleted or renamed in your workspace, so resolving it would bring the folder back. [Undo](committing-changes.md#undoing-changes) the folder's deletion or rename first, then resolve the conflict.

**… has been changed since the merge, so undo that first**\
You're cancelling the merge, or undoing a resolution, and would lose a change you've made since to a file the merge wrote. Undo your change to that file first. To keep it, copy the file somewhere safe before you undo it.

**All conflicts must be resolved before applying a merge**\
Resolve every item under **Conflicting items** in the **Merge** tab.

**Cannot apply a merge while the workspace has pending changes**\
You've changed something since starting the merge, such as a file whose conflict you resolved. Undo your changes in **Pending Changes**, then apply the merge. To keep a change, copy the file somewhere safe before you undo it, and make the change again once the merge is applied. See [Applying and committing the merge](merging.md#applying-and-committing-the-merge).

**The merge must be resolved before it can be committed**\
Resolve every conflict and click **Apply Merge** in the **Merge** tab, then commit. See [Applying and committing the merge](merging.md#applying-and-committing-the-merge).

**A merge can only be committed when all pending changes are marked to be committed**\
A merge commit includes every pending change. Check them all, then commit.

**The merge tool closed without saving**\
The conflict is only resolved once you save the merged file in your merge tool. Try again, and save before closing it.

## Locking files

**… is locked by someone else, in their workspace …**, **… can only be changed from its latest version, which is on …**\
See [When a file can't be locked](locking-files.md#when-a-file-cant-be-locked).

**No lock rule covers … on …**\
`pvcs lock` or `pvcs unlock` was given a file that no [lock rule](../admin/lock-rules.md) covers on your workspace's branch, so it can't be locked. Check the file's path, such as `art/hero.png`. A rule's excluded branches can leave a file uncovered on some branches. If the file should be locked, ask your admin to add a rule for it.

**… isn't in the workspace**\
`pvcs lock` or `pvcs unlock` was given a path outside the workspace, such as one with too many `..` in it. Give each file's path from the workspace's top folder, such as `art/hero.png`, and run the command from there.

**The lock on … has changed hands. Try again**, **One of the locks no longer exists**\
While you were releasing or removing a lock, someone else took it, or it was released or removed. Nothing was released. Try again, which picks up the lock as it is now. On the **File Locks** page of the server's web UI, reload the page first. See [Releasing a lock](locking-files.md#releasing-a-lock).

**The changes were undone, but their file locks couldn't be released: …**\
The undo worked, but you still hold the locks on the files it undid, so nobody else can change them. The end of the message says why. As the files are no longer pending changes, release their locks with [`pvcs unlock`](command-line.md#pvcs-unlock-paths), or on the **File Locks** page of the server's web UI. See [Releasing a lock](locking-files.md#releasing-a-lock).

**… has no lock toward …**\
`pvcs unlock` was given a file that nobody holds a lock on, so there's nothing to release. Run [`pvcs locks --all`](command-line.md#pvcs-locks) to see which files are locked.

## Diff and merge tools

**No diff tool is set. Choose one in Settings.**, **No merge tool is set in …**\
Choose a diff or merge tool in [Settings](tools.md).

**Couldn't run Beyond Compare (bcomp or bcompare)**, **Couldn't run Meld (meld)**\
The tool isn't installed, or isn't on your `PATH`. See [Diff and merge tools](tools.md#beyond-compare-and-meld).

**The diff tool command is empty**, **The merge tool command is empty**\
The tool is set to **Custom**, but has no command. Enter one in [Settings](tools.md#custom-tools).

**Couldn't parse the diff tool command …**, **Couldn't parse the merge tool command …**\
On Linux and macOS, the **Custom** command can't be split into arguments, usually because a quote has no closing quote to match it. Check that each `"` and `'` has a partner. See [Custom tools](tools.md#custom-tools).

**Couldn't run diff tool …**, **Couldn't run merge tool …**\
The first word of the **Custom** command isn't a program PolymerVCS can find. Use the program's full path, or add its folder to your `PATH`.

## Permissions

**You do not have permission to do that**\
Your role on the server doesn't allow it. Ask your admin.

## Workspaces

**A version control repo already seems to exist at …**\
There's already a workspace in that folder. Open it with **Open Workspace**, or choose another name or parent folder.

**A workspace is missing from my recent workspaces.**\
The GUI client drops workspaces it can't find, such as ones that were moved or deleted. To add one back, open it with **Open Workspace**.

**The blob download ended partway through a blob**, **Received blob … which wasn't requested, or was corrupted in transit**\
The download of file contents from the server was cut off or damaged, such as by a dropped connection. Try again. Files that were already downloaded aren't downloaded again, so it carries on from where it stopped.

**The server is missing … of the requested blobs**\
The server couldn't find the contents of some files. Trying again won't help. Ask your admin to check the server's [logs](../admin/maintenance.md#logs), and that its [file storage](../admin/configuration.md#file-storage) is set up the same as when those files were committed. Files can go missing after storage moves to S3 before the existing ones are [copied over](../admin/data.md#moving-files-to-s3).
