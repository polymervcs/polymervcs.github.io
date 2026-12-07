# Set up the server

## Creating the admin account

As soon as the server is [installed](install.md), open its web UI in a browser, at `http://<server's IP address>:3000`, such as `http://192.168.1.20:3000`. On the computer the server runs on, that's `http://localhost:3000`.

Until you [turn on HTTPS](https.md), the server can only be reached by IP address. A name such as `http://pvcs.example.com:3000` doesn't work yet.

A new server opens on **Welcome to PolymerVCS**:

1. Enter your email address.
2. Choose a password. It has to be strong enough to turn the strength bar green.
3. Click **Create Owner**.

This first account has the admin role, which can do everything. Then sign in with it.

> [!IMPORTANT]
> Until this account exists, anyone who can reach the server can create it, and take the server over. Create it right after installing, before you open the server up to your network.

## The server's web UI

Once you're signed in, the bar at the top has links to:

- **Users**, where you invite people and remove them. See [Users and invites](users.md).
- **Roles & Permissions**, where you choose what each role can do. See [Roles and permissions](roles.md).
- **Lock Rules**, where you choose which files are locked. See [Lock rules](lock-rules.md).
- **File Locks**, where you see who has which files locked, and release locks. See [Seeing and releasing locks](lock-rules.md#seeing-and-releasing-locks).

Everyone on the server can sign in to the web UI, but the links only appear for people whose role can use them. The bar also shows the server's version, when there's a newer version available, and the email address of whoever's signed in. Click that to open their account page, where they can [change their password](../user/account.md#changing-your-password). **Sign out**, at the right, signs out of the web UI.

## Next steps

1. Decide how your team will reach the server:
   - **By domain name, with HTTPS**, such as `pvcs.example.com`. [Turn on HTTPS](https.md). With a certificate from Let's Encrypt, this needs the server to be reachable from the internet on port 443. With one from Cert Warden, or your own, it only needs to be reachable by your team.
   - **By IP address, without HTTPS**, such as `192.168.1.20:3000`. Set `base_url` in the server's [configuration](configuration.md#base_url) to its IP address, such as `http://192.168.1.20`. Invite links are made from it, and until it's set, they point at `localhost`. Only do this on a network you trust, as nothing sent to the server is encrypted.

   Do this before your team creates workspaces, as each workspace remembers the address it was created with.
2. To have invites emailed, [set up email](configuration.md#email). This needs HTTPS. Without it, you copy each invite link and send it yourself.
3. [Invite your team](users.md).
4. Send them the server's address, such as `pvcs.example.com` or `192.168.1.20:3000`, and point them to [Install clients](../user/install.md) and [Getting started](../user/getting-started.md).
