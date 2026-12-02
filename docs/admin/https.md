# HTTPS

The server can get its own certificate from [Let's Encrypt](https://letsencrypt.org) and serve HTTPS. With HTTPS:

- everything sent to the server, including passwords, is encrypted,
- the server can [send email](configuration.md#email),
- PolymerVCS clients talk to it over HTTP/3, which copes better with slow and unreliable networks.

Without HTTPS, the server only speaks plain HTTP. Everything sent to it crosses the network unencrypted, so only run it that way on a network you trust, such as an office network or a VPN.

## Domain names and IP addresses

How people reach the server decides whether it uses HTTPS:

| Reached by | Uses | People enter | Example |
| --- | --- | --- | --- |
| Domain name | HTTPS, always | The domain name, without a port | `vcs.example.com` |
| IP address | Plain HTTP | The IP address and the server's [`port`](configuration.md#port) | `192.168.1.20:3000` |

A server without HTTPS turns away anyone who reaches it by name rather than by IP address, including a computer's network name such as `nas` or `server.local`. Only `localhost` works by name.

PolymerVCS clients work this out from the address, so people don't need to type `http://` or `https://`. If they do, it's ignored.

## What you need

- **A domain name** whose DNS record points at the server's public IP address. It has to be one name, such as `vcs.example.com`, not a wildcard.
- **Port 443 open to the internet, for both TCP and UDP.** Let's Encrypt connects to TCP port 443 to check that the domain is yours, when it first gives you a certificate and every time it renews it. PolymerVCS clients connect to UDP port 443 for HTTP/3, and can't connect without it. Browsers use TCP.
- **Nothing else on the computer using port 443**, such as another web server.

If the server is behind a router, forward TCP and UDP port 443 to it.

A server that can only be reached from a private network or a VPN can't get a certificate, as Let's Encrypt can't reach it. Use its IP address instead.

## Turn on HTTPS

1. Open port 443. See [Open the firewall](#open-the-firewall).
2. Set [`tls_domain`](configuration.md#tls_domain) in the server's [configuration](configuration.md) to the domain name:

   ```json
   "tls_domain": "vcs.example.com"
   ```

3. Restart the server. See [Apply changes](configuration.md#apply-changes).

   The first time, the server does a trial run with Let's Encrypt's *staging* service, then stops. Let's Encrypt only allows a few failed attempts an hour with its real service, so this checks that everything is set up without using them up. Look in the [logs](maintenance.md#logs) for:

   - `Received staging TLS certificate for vcs.example.com, exiting` when it worked. The server stays stopped.
   - `Failed to get a staging TLS certificate for vcs.example.com, exiting`, followed by why, when it didn't. The service starts the server again a few seconds later to retry, until you stop it. Usually the DNS record doesn't point at the server yet, or port 443 isn't reachable from the internet.

4. Once the trial run works, set the environment variable `LETS_ENCRYPT_PRODUCTION` to `1`, as below for how you installed the server, and start the server again. It gets its real certificate, logs `Received a new TLS certificate for vcs.example.com`, and serves HTTPS.

Then open the web UI at `https://vcs.example.com`, with no port, to check it.

### Linux

```bash
sudo systemctl edit polymervcs-server
```

```ini
[Service]
Environment=LETS_ENCRYPT_PRODUCTION=1
```

```bash
sudo systemctl restart polymervcs-server
```

### macOS

```bash
sudo /usr/libexec/PlistBuddy -c "Add :EnvironmentVariables:LETS_ENCRYPT_PRODUCTION string 1" /Library/LaunchDaemons/com.polymervcs.server.plist
sudo launchctl bootout system/com.polymervcs.server
sudo launchctl bootstrap system /Library/LaunchDaemons/com.polymervcs.server.plist
```

> [!IMPORTANT]
> The installer replaces the plist when you [update the server](maintenance.md#update-the-server), so run these commands again after each update.

### Windows

In PowerShell, as an administrator:

```powershell
Set-ItemProperty -Path HKLM:\SYSTEM\CurrentControlSet\Services\polymervcs-server -Name Environment -Type MultiString -Value 'LETS_ENCRYPT_PRODUCTION=1'
Restart-Service polymervcs-server
```

### Docker

Docker restarts the container after the trial run whether it worked or not, so check `docker logs polymervcs` for the result. Then recreate the container with `LETS_ENCRYPT_PRODUCTION` set. See [Docker](install.md#docker).

### Run by hand

```bash
LETS_ENCRYPT_PRODUCTION=1 pvcsserver
```

## Open the firewall

The server needs TCP and UDP port 443.

- **ufw:** `sudo ufw allow 443/tcp` and `sudo ufw allow 443/udp`.
- **firewalld:** `sudo firewall-cmd --permanent --add-port=443/tcp --add-port=443/udp`, then `sudo firewall-cmd --reload`.
- **macOS:** nothing to do. The installer already lets the server accept connections.
- **Windows:** setup's **PolymerVCS Server** firewall rule covers every port, but only on domain and private networks. If the server's network is one Windows treats as public, allow it there too, in PowerShell as an administrator:

  ```powershell
  Set-NetFirewallRule -DisplayName "PolymerVCS Server" -Profile Any
  ```

## Ports

With HTTPS on:

- **[`tls_port`](configuration.md#tls_port)**, 443 unless you change it, serves HTTPS over TCP and HTTP/3 over UDP.
- **[`port`](configuration.md#port)**, 3000 unless you change it, only redirects plain HTTP to HTTPS. Set it to `80` so that typing `vcs.example.com` into a browser finds the server. To turn the redirect off, set it to the same as `tls_port`.

Let's Encrypt and PolymerVCS clients always connect to port 443. Only change `tls_port` when something forwards port 443 to the server's port, such as a router, or Docker with `-p 443:8443`.

## Invite links and email

With HTTPS, invite and password reset links are made from the domain, such as `https://vcs.example.com/...`, and [`base_url`](configuration.md#base_url) isn't used.

The server only sends email when it has HTTPS. Without it, it shows each link for you to send yourself, even when email is set up.

## The certificate

The certificate is kept in `cert/` in the server's [data folder](data.md), and renewed automatically before it expires. If a renewal fails, the server logs why and tries again later, waiting longer after each failure. Keep `cert/` in your [backups](data.md#back-up-the-server), so a restored server doesn't need a new certificate.

## Before you switch an existing server

- **Workspaces remember the address they were created with.** Set up HTTPS before your team creates workspaces. If you switch later, have everyone sign in with the new address and create new workspaces.
- **Browsers remember HTTPS.** Once a browser has opened the server over HTTPS, it only opens that domain over HTTPS for a year, even after you turn HTTPS off.
