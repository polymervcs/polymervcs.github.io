# Getting started

You need:

- [The PolymerVCS GUI client](install.md)
- A server invite

## Accepting your invite

Your invite arrives either as an email, or as a link your admin sends you directly.

1. Open the link in a web browser.
2. Choose a strong password.
3. Click **Set password**.

That also signs you in to the server's web UI on your browser, but you can close it for now. It's where you can [change or reset your password](account.md#changing-your-password) if you forget it.

Each invite link only works once, and it expires 7 days after it was sent. If it expired, ask your admin to resend your invite.

## Signing in

1. Open PolymerVCS.
2. Enter the server's address, exactly as your admin gave it to you: a domain name such as `ppvcs.example.com`, or an IP address and port such as `192.168.1.20:3000`. You don't need `http://` or `https://`, as PolymerVCS works out which to use.
3. Enter your email address and password, then click **Submit**.

The GUI client keeps you signed in using your computer's secure storage. See [Where settings are kept](tools.md#where-settings-are-kept). If you've been inactive for about a day, the GUI client will ask you to sign in again.

## Creating a workspace

On the home screen:

1. Click **Create Workspace**.
2. Enter a **Workspace Name**. That's the name of the workspace's folder.
3. Click **...** and choose the **Parent Directory**, the folder to create the workspace in.
4. Click **Create Workspace**.

PolymerVCS creates the given folder, downloads the repository database, creates all necessary files and folders from the latest commit on `main`, and then finally opens the workspace. There cannot already be a workspace in that folder.

## Opening a workspace

The home screen lists your recent workspaces on this server. Click one to open it. To open a workspace that isn't listed, click **Open Workspace** and choose its folder.

The sign-in screen lists your recent workspaces too, with their servers. Click one to fill in its server's address, and it opens once you've signed in.

## Finding your way around

The workspace's window top bar includes:

- **Home**, which goes back to the home screen,
- Your email address,
- The workspace's branch and server, as `branch @ server_url`,
- The settings button, at the right, which opens [Settings](tools.md).

Below that, is the workspace window's tabs:

- **Pending Changes** lists what you've changed since your workspace's working commit. See [Committing changes](committing-changes.md).
- **Branch Explorer** shows the repository's branches and commits over time. See [Branches](branches.md).
- **Branches** lists every branch.
- **Commits** lists every commit.
- **Merge** only appears while you're resolving a merge. See [Merging](merging.md).

Most actions are in the menu you get when you right-click a file, branch or commit.

## Signing out

On the home screen, click **Sign out**. The GUI client forgets your sign-in on this computer, and your workspaces stay as they are.
