# PolymerVCS documentation

PolymerVCS is a version control system for game development, and for other projects that mix text with large binary files.

> [!WARNING]
> PolymerVCS is in alpha. Expect bugs, feature changes, and irrecoverable data loss.\
> DO NOT use it for production workloads.

> [!NOTE]
> PolymerVCS was developed with the assistance of LLMs and other generative AI tools.\
> For more information, please see the [AI Disclosure](misc/ai-disclosure.md) page.

## Where to start

If someone has invited you to their server, [install a client](user/install.md) then [get started](user/getting-started.md).

If you want to run a server, [install it](admin/install.md) and [set it up](admin/setup.md).

## Current Limitations

- HTTPS requires a domain name, and is only served to clients on port 443. A certificate from Let's Encrypt also needs the server to be reachable from the internet. A server only reachable on a private network or VPN needs a certificate from [Cert Warden](admin/https.md#using-a-certificate-from-cert-warden), or [its own certificate](admin/https.md#using-your-own-certificate).
- Your own certificate isn't reloaded when you renew it, and you must restart the server. See [Renewing it](admin/https.md#renewing-it).
- Email needs HTTPS, and therefore your own domain name. See [Invite links and email](admin/https.md#invite-links-and-email).
- Sending email through mail servers that only offer port 587 with STARTTLS isn't supported yet. See [Configuration](admin/configuration.md#email).
