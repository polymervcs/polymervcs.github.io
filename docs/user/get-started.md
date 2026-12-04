# Get started

To start, you need:

- the PolymerVCS GUI client, [installed](install.md),
- your server's address, such as `vcs.example.com`, or an IP address and port such as `192.168.1.20:3000`,
- an invite to the server, from whoever runs it.

## Accept your invite

Your invite arrives either as an email, or as a link your admin sends you directly.

1. Open the link in a web browser.
2. Choose a strong password.
3. Click **Set password**.

That also signs you in to the server's web UI. You don't need the web UI to use PolymerVCS, so you can close it. It's where you [change your password](account.md#change-your-password), or reset it if you forget it.

The link only works once, and it expires 7 days after it was sent. If it's expired, ask your admin to resend your invite.

## Sign in to the GUI client

1. Open PolymerVCS.
2. Enter the server's address, exactly as your admin gave it to you: a domain name such as `vcs.example.com`, or an IP address and port such as `192.168.1.20:3000`. You don't need `http://` or `https://`, as PolymerVCS works out which to use.
3. Enter your email address and password, then click **Submit**.

The GUI client keeps you signed in, in your computer's keyring. See [Where settings are kept](tools.md#where-settings-are-kept). If you haven't used it for about a day, it asks you to sign in again.

## Create a workspace

On the home screen:

1. Click **Create Workspace**.
2. Enter a **Workspace Name**. That's the name of the workspace's folder.
3. Click **...** and choose the **Parent Directory**, the folder to create the workspace in.
4. Click **Create Workspace**.

PolymerVCS creates the given folder, downloads the repository database, populates it from the latest commit on `main`, and finally opens the workspace. There can't already be a workspace in that folder.

## Open a workspace

The home screen lists your recent workspaces on this server. Click one to open it. To open a workspace that isn't listed, click **Open Workspace** and choose its folder.

The sign-in screen lists your recent workspaces too, with their servers. Click one to fill in its server's address, and it opens once you've signed in.

## Find your way around

At the top of a workspace's window are:

- **Home**, which goes back to the home screen,
- your email address,
- the workspace's branch and server, as `branch @ server URL`,
- the settings button, at the right, which opens [Settings](tools.md).

Below them are tabs:

- **Pending Changes** lists what you've changed since your workspace's commit. See [Committing changes](committing-changes.md).
- **Branch Explorer** draws the repository's branches and commits over time. See [Branches](branches.md).
- **Branches** lists every branch.
- **Commits** lists every commit.
- **Merge** appears while you're resolving a merge. See [Merging](merging.md).

Most actions are in the menu you get when you right-click a file, branch or commit.

## Sign out

On the home screen, click **Sign out**. The GUI client forgets your sign-in on this computer. Your workspaces stay as they are.
