# PolymerVCS documentation

PolymerVCS is a version control system for game development, and for other projects that mix text with large binary files.

> [!WARNING]
> PolymerVCS is in alpha. Expect bugs, feature changes, and irrecoverable data loss.\
> DO NOT use it for production workloads.

> [!NOTE]
> PolymerVCS was developed with the assistance of LLMs and other generative AI tools.\
> For more information, please see the [AI Disclosure](misc/ai-disclosure.md) page.

## PolymerVCS apps

- **GUI Client** allows users to commit changes, create and switch branches, and merge to a repository.
- **CMD Client** is for those who don't want to use a GUI, and for scripting & CI/CD pipelines.
- **Server** holds the repository and user accounts. Its web UI allows admins to set up users, roles, and permissions.

Everything is on the [downloads page](/downloads), and every app works on Linux, macOS, and Windows.

## Where to start

If someone has invited you to their server, [install a client](user/install.md), then [get started](user/get-started.md). [Concepts](user/concepts.md) explains how workspaces, branches and commits fit together.

If you're setting up a server for your team, [install the server](admin/install.md), then [set it up](admin/setup.md).

## Current Limitations

- HTTPS needs a domain name, and is only served to clients on port 443. A certificate from Let's Encrypt also needs the server to be reachable from the internet. A server only reachable on a private network or VPN needs a certificate from [Cert Warden](admin/https.md#use-a-certificate-from-cert-warden), or [its own certificate](admin/https.md#use-your-own-certificate), for HTTPS.
- Your own certificate isn't reloaded when you renew it. Restart the server afterwards. See [Renew it](admin/https.md#renew-it).
- Email needs HTTPS. See [Invite links and email](admin/https.md#invite-links-and-email).
- Sending email through mail servers that only offer port 587 with STARTTLS isn't supported yet. See [Configuration](admin/configuration.md#email).
