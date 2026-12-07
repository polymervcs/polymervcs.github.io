# HTTPS

The server can serve HTTPS, with a certificate that it gets from [Let's Encrypt](https://letsencrypt.org) and renews itself, one that it downloads from a [Cert Warden](https://www.certwarden.com) server you run, or one of your own. With HTTPS:

- everything sent to the server, including passwords, is encrypted,
- the server can [send email](configuration.md#email),
- PolymerVCS clients talk to it over HTTP/3, which copes better with slow and unreliable networks.

Without HTTPS, the server only speaks plain HTTP. Everything sent to it crosses the network unencrypted, so only run it that way on a network you trust, such as an office network or a VPN.

## Domain names and IP addresses

How people reach the server decides whether it uses HTTPS:

| Reached by | Uses | People enter | Example |
| --- | --- | --- | --- |
| Domain name | HTTPS, always | The domain name, without a port | `pvcs.example.com` |
| IP address | Plain HTTP | The IP address and the server's [`port`](configuration.md#port) | `192.168.1.20:3000` |

A server without HTTPS turns away anyone who reaches it by name rather than by IP address, including a computer's network name such as `nas` or `server.local`. Only `localhost` works by name.

PolymerVCS clients work this out from the address, so people don't need to type `http://` or `https://`. If they do, it's ignored.

## Where the certificate comes from

[`tls_type`](configuration.md#tls_type) in the server's configuration decides:

| | Let's Encrypt | Cert Warden | Your own certificate |
| --- | --- | --- | --- |
| `tls_type` | `LetsEncryptStaging` for a trial run, then `LetsEncryptProduction` | `CertWarden` | `Custom` |
| Reachable from the internet | Needed, on TCP port 443 | Not needed | Not needed |
| Getting and renewing the certificate | The server does it | Cert Warden does it, and the server picks up each new one | You do, then restart the server |

Use Let's Encrypt for a server that's on the internet. Use Cert Warden for a server that people only reach over a private network or a VPN, so that it still gets certificates and renews them by itself, or when you already use Cert Warden for your other servers. Use your own certificate when your organization gives you certificates of its own.

## What you need

- **A domain name** that people's computers find the server at. It has to be one name, such as `pvcs.example.com`, not a wildcard. With Let's Encrypt, it needs a public DNS record pointing at the server's public IP address. With Cert Warden or your own certificate, it only has to work on the network people reach the server over, such as a VPN's own DNS.
- **TCP and UDP port 443, reachable by everyone who uses the server.** PolymerVCS clients connect to UDP port 443 for HTTP/3, and can't connect without it. Browsers use TCP. See [Listening on port 443](#listening-on-port-443) and [Opening the firewall](#opening-the-firewall).
- **Nothing else on the computer using port 443**, such as another web server. See [Checking that port 443 is free](#checking-that-port-443-is-free).

## Using a certificate from Let's Encrypt

Let's Encrypt connects to the server on TCP port 443 to check that the domain is yours, when it first gives you a certificate and every time it renews it. So the server has to be reachable from the internet on that port, and if it's behind a router, the router has to forward TCP and UDP port 443 to it. A server that can only be reached from a private network or a VPN can't get a certificate this way. [Use Cert Warden](#using-a-certificate-from-cert-warden), or [your own certificate](#using-your-own-certificate), instead.

1. Make sure the server can use port 443. See [Listening on port 443](#listening-on-port-443) and [Opening the firewall](#opening-the-firewall).
2. Set [`tls_domain`](configuration.md#tls_domain) in the server's [configuration](configuration.md) to the domain name:

   ```json
   "tls_domain": "pvcs.example.com"
   ```

3. Restart the server. See [Applying changes](configuration.md#applying-changes).

   While [`tls_type`](configuration.md#tls_type) is `LetsEncryptStaging`, as it is to begin with, the server does a trial run with Let's Encrypt's staging service, then stops. Let's Encrypt only allows a few failed attempts an hour with its real service, so this checks that everything is set up without using them up. Look in the [logs](maintenance.md#logs) for:

   - `Received staging TLS certificate for pvcs.example.com, exiting` when it worked. The server stays stopped.
   - `Failed to get a staging TLS certificate for pvcs.example.com, exiting`, followed by why, when it didn't. The service starts the server again a few seconds later to retry, until you stop it. Usually the DNS record doesn't point at the server yet, or port 443 isn't reachable from the internet.

4. Once the trial run works, set `tls_type` to `LetsEncryptProduction`, and start the server again:

   ```json
   "tls_type": "LetsEncryptProduction"
   ```

   It gets its real certificate, logs `Received a new TLS certificate for pvcs.example.com`, and serves HTTPS.

Then open the web UI at `https://pvcs.example.com`, with no port, to check it.

With Docker, give the settings as environment variables, `TLS_DOMAIN` and `TLS_TYPE`. Docker restarts the container after the trial run whether it worked or not, so check `docker logs polymervcs` for the result, then recreate the container with `TLS_TYPE=LetsEncryptProduction`. See [Docker](install.md#docker).

The certificate, and the Let's Encrypt account it was issued to, are kept in `cert/` in the server's [data folder](data.md). The server renews the certificate automatically before it expires. If a renewal fails, it logs why and tries again later, waiting longer after each failure. Keep `cert/` in your [backups](data.md#backing-up-the-server), so a restored server doesn't need a new certificate.

## Using a certificate from Cert Warden

[Cert Warden](https://www.certwarden.com) is a server of its own that gets certificates from Let's Encrypt, keeps them renewed, and hands each one out to the servers that use it. With [`tls_type`](configuration.md#tls_type) set to `CertWarden`, the PolymerVCS server downloads its certificate from Cert Warden when it starts, then checks for a renewed one every hour, and serves it as soon as there is one, without a restart.

Cert Warden can prove to Let's Encrypt that the domain is yours with a DNS challenge, by adding a record to the domain's DNS through your DNS provider. Then nothing has to reach Cert Warden or the PolymerVCS server from the internet, so it suits a server on a private network or a VPN. The domain itself still has to be a real, public one, such as `pvcs.example.com`, so that Let's Encrypt can check its DNS, even if its DNS records only point at private addresses.

The PolymerVCS server only needs to be able to reach Cert Warden. Cert Warden can run anywhere it can reach, such as on the same computer. See [Running Cert Warden alongside the server with Docker Compose](#running-cert-warden-alongside-the-server-with-docker-compose) for both together.

### Getting the certificate in Cert Warden

See [Cert Warden's documentation](https://www.certwarden.com) for installing it and for each of these steps. In Cert Warden's web UI:

1. Add an ACME account with **Let's Encrypt**, not Let's Encrypt's staging service. Certificates from the staging service aren't trusted by PolymerVCS clients or browsers.
2. Set up a challenge provider for the domain. Cert Warden starts with an HTTP challenge for every domain, which only works if Let's Encrypt can reach Cert Warden from the internet on port 80. For a server on a private network, replace it with a DNS provider, such as Cloudflare, or any provider that acme.sh supports.
3. Add a private key for the certificate.
4. Add a certificate, with:
   - its **name** set to the PolymerVCS server's domain, such as `pvcs.example.com`. To give it another name, set [`cert_warden.cert_name`](configuration.md#cert-warden) to that, or `CERT_WARDEN_CERT_NAME` with Docker.
   - its **subject**, the domain it covers, set to the PolymerVCS server's domain. A wildcard certificate, such as one for `*.example.com`, works too.
   - the private key from step 3.
5. Order the certificate, and wait for Cert Warden to say it's valid.

Each certificate and each private key in Cert Warden has its own API key, shown on its page. The PolymerVCS server needs both, the certificate's and its private key's, to download them. Anyone who has both can download the private key, so keep them as private as the key itself.

Have Cert Warden serve HTTPS before the PolymerVCS server downloads from it, or the private key crosses the network unencrypted. Until Cert Warden has a certificate of its own, it only serves plain HTTP, on port 4050. Give it one by adding and ordering a certificate for its own domain, such as `certwarden.example.com`, named `serverdefault`, then restart it. It then serves HTTPS on port 4055. If you can only reach Cert Warden over plain HTTP, the server warns about it in its [logs](maintenance.md#logs) each time it starts.

### Turning it on

1. Make sure the server can use port 443. See [Listening on port 443](#listening-on-port-443) and [Opening the firewall](#opening-the-firewall).
2. Set [`tls_domain`](configuration.md#tls_domain), [`tls_type`](configuration.md#tls_type), and the [Cert Warden settings](configuration.md#cert-warden) in the server's [configuration](configuration.md):

   ```json
   "tls_domain": "pvcs.example.com",
   "tls_type": "CertWarden",
   "cert_warden": {
     "url": "https://certwarden.example.com:4055",
     "cert_name": null,
     "cert_api_key": "the certificate's API key",
     "key_api_key": "the private key's API key"
   }
   ```

3. Restart the server. See [Applying changes](configuration.md#applying-changes).

   There's no trial run. The server logs `Downloaded the TLS certificate for pvcs.example.com from Cert Warden`, and serves HTTPS. If it can't, it logs `Failed to download the TLS certificate for pvcs.example.com from Cert Warden`, with why, and stops. The service keeps trying to start it again until you fix it. Usually:

   - the URL, or a port in it, is wrong, or Cert Warden isn't reachable from the server,
   - Cert Warden's certificate isn't trusted, such as when it's one from Let's Encrypt's staging service,
   - `401 Unauthorized`: one of the API keys is wrong, or the private key's API key is turned off in Cert Warden,
   - `404 Not Found`: no certificate in Cert Warden has that name, or it hasn't been issued yet.

Then open the web UI at `https://pvcs.example.com`, with no port, to check it.

With Docker, give the settings as environment variables, `TLS_TYPE=CertWarden`, `CERT_WARDEN_URL`, `CERT_WARDEN_CERT_API_KEY` and `CERT_WARDEN_KEY_API_KEY`. See [Configuration](configuration.md#environment-variables-and-command-line-options).

### Renewals, and when Cert Warden is down

Cert Warden renews the certificate before it expires. The server checks for it every hour, and when it's changed, logs `Received a new TLS certificate for pvcs.example.com from Cert Warden` and serves it to new connections.

The server keeps a copy of the certificate and its private key in `cert/pvcs.example.com.certwarden.pem`, in its [data folder](data.md), which only the server's own user can read. If it can't reach Cert Warden when it starts, it serves that copy instead, and logs `Serving the stored TLS certificate for pvcs.example.com until Cert Warden can be reached`. If it can't reach Cert Warden on an hourly check, it logs `Failed to check Cert Warden for a new TLS certificate`, keeps serving the certificate it has, and tries again an hour later. Clients refuse to connect once that certificate has expired, so check the [logs](maintenance.md#logs) if Cert Warden is down for long.

### Running Cert Warden alongside the server with Docker Compose

This runs Cert Warden and the PolymerVCS server together, on the same computer. Cert Warden's web UI is on ports 4050 and 4055, and PolymerVCS on 443 and 80. Here, the PolymerVCS server is `pvcs.example.com` and Cert Warden is `certwarden.example.com`, and both names point at the computer running Docker. Put these two files in one folder.

`compose.yaml`:

```yaml
services:
  certwarden:
    image: ghcr.io/gregtwallace/certwarden:latest
    restart: unless-stopped
    ports:
      - "4050:4050" # web UI and API, over HTTP
      - "4055:4055" # web UI and API, over HTTPS
    volumes:
      - ./certwarden:/app/data
    networks:
      default:
        # The PolymerVCS server reaches Cert Warden by its domain directly
        # through Docker, so that its certificate matches.
        aliases:
          - certwarden.example.com

  polymervcs:
    image: ghcr.io/polymervcs/polymervcs:latest
    restart: unless-stopped
    depends_on:
      - certwarden
    ports:
      - "443:443"
      - "443:443/udp"
      - "80:80"
    environment:
      TLS_DOMAIN: pvcs.example.com
      TLS_TYPE: CertWarden
      PORT: 80
      CERT_WARDEN_URL: https://certwarden.example.com:4055
      CERT_WARDEN_CERT_API_KEY: ${CERT_WARDEN_CERT_API_KEY}
      CERT_WARDEN_KEY_API_KEY: ${CERT_WARDEN_KEY_API_KEY}
    volumes:
      - polymervcs-data:/root/.pvcs-server

volumes:
  polymervcs-data:
```

`.env`, which Docker Compose reads the API keys from, so they're kept out of `compose.yaml`:

```ini
CERT_WARDEN_CERT_API_KEY=
CERT_WARDEN_KEY_API_KEY=
```

Only the folder's owner should be able to read `.env`, as the keys in it let anyone download the private key. Run `chmod 600 .env`.

1. Start only Cert Warden:

   ```bash
   docker compose up -d certwarden
   ```

   It keeps its data, including its database of keys and certificates, in the `certwarden` folder next to `compose.yaml`. Keep that folder private, and back it up.

2. Open `http://certwarden.example.com:4050` and sign in. Cert Warden's first sign-in is `admin`, with the password `password`. Change it straight away.
3. Get a certificate for Cert Warden itself, named `serverdefault`, for `certwarden.example.com`, then restart it so that it serves HTTPS:

   ```bash
   docker compose restart certwarden
   ```

   Cert Warden is now at `https://certwarden.example.com:4055`, and `http://certwarden.example.com:4050` sends browsers there.

4. Get a certificate for `pvcs.example.com`, named `pvcs.example.com`. See [Getting the certificate in Cert Warden](#getting-the-certificate-in-cert-warden).
5. Copy the API keys of that certificate and of its private key into `.env`.
6. Start the PolymerVCS server:

   ```bash
   docker compose up -d
   ```

   Then check that it got its certificate, in `docker compose logs polymervcs`, and open `https://pvcs.example.com` to [set it up](setup.md).

The PolymerVCS server saves the environment variables in its `config.json`, so to change an API key later, change it in `.env`, then run `docker compose up -d` again to recreate the container with it.

With a DNS challenge, Cert Warden needs no ports from the internet. To use its HTTP challenge instead, Let's Encrypt has to reach it on port 80 from the internet, and its challenge server listens on port 4060. Since the PolymerVCS server uses port 80 here, change its `80:80` to another port, or leave it out along with `PORT`, publish `"80:4060"` from Cert Warden, and forward port 80 on your router to the computer.

## Using your own certificate

With [`tls_type`](configuration.md#tls_type) set to `Custom`, the server serves a certificate that you give it, instead of getting one from Let's Encrypt. Nothing has to reach the server from the internet, so it suits a server on a private network or a VPN.

### The certificate files

The server reads two files from `cert/` in its [data folder](data.md), named after `tls_domain`. For `pvcs.example.com`, they're:

| File | What it holds |
| --- | --- |
| `cert/pvcs.example.com.crt` | The certificate, followed by any intermediate certificates, in PEM format. Certificate authorities often call this file `fullchain.pem`. |
| `cert/pvcs.example.com.key` | The certificate's private key, in PEM format. |

- The certificate has to cover `tls_domain`. A wildcard certificate, such as one for `*.example.com`, is fine, though `tls_domain` itself still has to be one name, such as `pvcs.example.com`. The server doesn't check this when it starts, but clients and browsers refuse to connect if it doesn't match.
- Include the intermediate certificates after the server's own. Without them, many computers can't tell who issued it, and refuse to connect.
- The key can't have a password. To remove one, run `openssl pkey -in encrypted.key -out pvcs.example.com.key`, which asks for it.
- PolymerVCS clients trust the same certificate authorities as the computer they run on. A certificate from a public authority works everywhere. One from your organization's own authority only works on computers that trust that authority, which is usually every computer the organization manages. Avoid self-signed certificates, which you'd have to install as trusted on every computer that uses the server.

Certificates from other tools need renaming, or converting:

- **certbot**, or another ACME client: copy `fullchain.pem` as `pvcs.example.com.crt` and `privkey.pem` as `pvcs.example.com.key`. certbot keeps them in `/etc/letsencrypt/live/pvcs.example.com/`. A DNS challenge lets it get a certificate for a server that isn't reachable from the internet.
- **Tailscale**, for a server that people reach over your tailnet: with HTTPS certificates turned on for the tailnet in Tailscale's admin console, run `tailscale cert` on the server with the server's full name in the tailnet, such as `tailscale cert vcs.example-tailnet.ts.net`. It writes `vcs.example-tailnet.ts.net.crt` and `vcs.example-tailnet.ts.net.key`, already named the way the server needs, so set `tls_domain` to that same name. Its certificates come from Let's Encrypt, so run it again, and copy the files over, about once a month. See [Renewing it](#renewing-it).
- **A `.pfx` or `.p12` file**, as Windows and many organizations use: split it with OpenSSL, which asks for its password:

  ```bash
  openssl pkcs12 -in vcs.pfx -clcerts -nokeys -out pvcs.example.com.crt
  openssl pkcs12 -in vcs.pfx -cacerts -nokeys >> pvcs.example.com.crt
  openssl pkcs12 -in vcs.pfx -nocerts -nodes -out pvcs.example.com.key
  ```

### Turning it on

1. Make sure the server can use port 443. See [Listening on port 443](#listening-on-port-443) and [Opening the firewall](#opening-the-firewall).
2. Put the two files in `cert/`, where the server's own user can read them. See [Putting the files in place](#putting-the-files-in-place).
3. Set [`tls_domain`](configuration.md#tls_domain) and [`tls_type`](configuration.md#tls_type) in the server's [configuration](configuration.md):

   ```json
   "tls_domain": "pvcs.example.com",
   "tls_type": "Custom"
   ```

4. Restart the server. See [Applying changes](configuration.md#applying-changes).

   There's no trial run. The server logs `Loaded the TLS certificate for pvcs.example.com from`, followed by where the certificate is, and serves HTTPS. If it can't use the files, it logs one of these, with why, and stops. The service keeps trying to start it again until you fix them.

   - `Failed to read the TLS certificate` or `Failed to read the TLS key`: the file is missing, its name doesn't match `tls_domain`, the server's user can't read it, or it isn't in PEM format.
   - `Failed to use the TLS certificate … with the key …`: the key isn't the one that goes with the certificate.

Then open the web UI at `https://pvcs.example.com`, with no port, to check it.

### Putting the files in place

The commands below copy `pvcs.example.com.crt` and `pvcs.example.com.key` from the current folder. Run them again whenever you renew the certificate.

**Linux packages.** The server runs as a user that systemd makes up for it, so give the files to whoever owns its data folder:

```bash
sudo mkdir -p /var/lib/polymervcs-server/.pvcs-server/cert
sudo cp pvcs.example.com.crt pvcs.example.com.key /var/lib/polymervcs-server/.pvcs-server/cert/
sudo chown -R --reference=/var/lib/polymervcs-server/.pvcs-server /var/lib/polymervcs-server/.pvcs-server/cert
sudo chmod 600 /var/lib/polymervcs-server/.pvcs-server/cert/pvcs.example.com.key
```

**macOS.** The server runs as `_polymervcs`:

```bash
cert="/Library/Application Support/PolymerVCS Server/.pvcs-server/cert"
sudo mkdir -p "$cert"
sudo cp pvcs.example.com.crt pvcs.example.com.key "$cert/"
sudo chown -R _polymervcs:_polymervcs "$cert"
sudo chmod 600 "$cert/pvcs.example.com.key"
```

**Windows.** In PowerShell, as an administrator:

```powershell
$cert = "C:\Windows\ServiceProfiles\LocalService\.pvcs-server\cert"
New-Item -ItemType Directory -Force $cert
Copy-Item pvcs.example.com.crt, pvcs.example.com.key $cert
```

Copy the files rather than moving them, so they take on the folder's permissions, which let the Local Service account read them.

**Docker.** Keep the files in a folder on the computer running Docker, such as `/srv/polymervcs/cert`, and mount it as the container's `cert` folder:

```bash
docker run -d --name polymervcs --restart unless-stopped \
  -p 443:443 -p 443:443/udp -p 80:80 \
  -v polymervcs-data:/root/.pvcs-server \
  -v /srv/polymervcs/cert:/root/.pvcs-server/cert:ro \
  -e TLS_DOMAIN=pvcs.example.com \
  -e TLS_TYPE=Custom \
  -e PORT=80 \
  ghcr.io/polymervcs/polymervcs:latest
```

With Docker Compose, add `/srv/polymervcs/cert:/root/.pvcs-server/cert:ro` under `volumes`, and `TLS_TYPE: Custom` under `environment`. See [Docker](install.md#docker).

**Run by hand.** Put them in `.pvcs-server/cert` in your home folder.

### Renewing it

The server only reads the certificate when it starts, so after you replace the files with a renewed certificate, restart it. See [Applying changes](configuration.md#applying-changes). Renew it before it expires, as clients refuse to connect once it has. Certificates from Let's Encrypt last 90 days, so renew them about once a month.

## Listening on port 443

PolymerVCS clients, browsers given just the domain, invite links and Let's Encrypt all use port 443, so the server needs to be reachable there. Normally it listens on port 443 itself, which [`tls_port`](configuration.md#tls_port) is set to unless you change it.

Most operating systems only let administrators listen on ports below 1024, but the way the server is installed usually takes care of that:

| Installed with | What to do |
| --- | --- |
| Linux packages | Nothing. The service is allowed to listen on ports below 1024. |
| macOS | Nothing. macOS lets any user listen on port 443, including the server's `_polymervcs` user. |
| Windows | Nothing. Windows lets any program listen on port 443, including the Local Service account the server runs as. |
| Docker | Nothing, as long as Docker runs as root, as it usually does, or is Docker Desktop. Publish the port with `-p 443:443 -p 443:443/udp`. |
| Rootless Docker, or Podman | Let users publish port 443. See [Rootless Docker and Podman](#rootless-docker-and-podman). |
| Run by hand on Linux | Let `pvcsserver` listen on port 443. See [Running by hand on Linux](#running-by-hand-on-linux). |
| Run by hand on macOS or Windows | Nothing. |

Then check that nothing else is already using port 443. See [Checking that port 443 is free](#checking-that-port-443-is-free).

### Rootless Docker and Podman

Rootless Docker, and Podman run as a user other than root, can only publish ports from 1024 up. Lower that limit to 443 with:

```bash
echo "net.ipv4.ip_unprivileged_port_start=443" | sudo tee /etc/sysctl.d/50-polymervcs.conf
sudo sysctl --system
```

Then recreate the container. This lets any user on the computer listen on port 443 and above. To publish port 80 as well, for the redirect to HTTPS, use `80` instead of `443`.

### Running by hand on Linux

Let the program listen on ports below 1024 as your own user:

```bash
sudo setcap cap_net_bind_service=+ep /usr/lib/polymervcs-server/pvcsserver
```

Use the path to your copy of `pvcsserver`. Updating the server replaces the program, which removes this, so run it again after each update. Or lower the limit for every program, as in [Rootless Docker and Podman](#rootless-docker-and-podman).

### Checking that port 443 is free

If something else is listening on port 443, the server can't start, and logs `Failed to serve HTTPS on 0.0.0.0:443`. To see what's using it:

| Operating system | Command |
| --- | --- |
| Linux | `sudo ss -tulpn 'sport = :443'` |
| macOS | `sudo lsof -nP -i :443` |
| Windows | `Get-NetTCPConnection -LocalPort 443 -State Listen` and `Get-NetUDPEndpoint -LocalPort 443`, in PowerShell |

The usual culprits are:

- **Another web server**, such as nginx, Apache or Caddy. Stop it, move it to another port, or run PolymerVCS on another computer.
- **On Windows, IIS or another program using HTTP.sys**, which shows up as process ID 4, **System**. Remove the HTTPS binding on port 443 from the site in IIS Manager, or stop the program that uses it, such as Remote Desktop Gateway or Windows Admin Center.
- **A NAS's own web interface**, such as on Synology, QNAP, Unraid or TrueNAS, which often uses port 443 itself. Move the NAS's web interface to another HTTPS port in its settings, if it lets you. Otherwise give the container its own IP address on your network, with a Docker `macvlan` network, so that it has a port 443 of its own.

### When the server can't listen on port 443

If the server has to listen on another port, set [`tls_port`](configuration.md#tls_port) to it, and have something forward port 443 to it, for both TCP and UDP:

- **A router**: forward its port 443 to the server's `tls_port`.
- **Docker**: publish the container's port as 443, such as `-p 443:8443 -p 443:8443/udp` with `TLS_PORT=8443`.
- **firewalld**, on Linux:

  ```bash
  sudo firewall-cmd --permanent --add-forward-port=port=443:proto=tcp:toport=8443 --add-forward-port=port=443:proto=udp:toport=8443
  sudo firewall-cmd --reload
  ```

  This only forwards connections from other computers, not from the server itself.

## Opening the firewall

The server needs TCP and UDP port 443.

- **ufw:** `sudo ufw allow 443/tcp` and `sudo ufw allow 443/udp`.
- **firewalld:** `sudo firewall-cmd --permanent --add-port=443/tcp --add-port=443/udp`, then `sudo firewall-cmd --reload`.
- **macOS:** nothing to do. The installer already lets the server accept connections.
- **Windows:** setup's **PolymerVCS Server** firewall rule covers every port, but only on domain and private networks. If the server's network is one Windows treats as public, allow it there too, in PowerShell as an administrator:

  ```powershell
  Set-NetFirewallRule -DisplayName "PolymerVCS Server" -Profile Any
  ```

- **A cloud server**, such as on AWS, Azure, Google Cloud, DigitalOcean or Hetzner: also allow TCP and UDP port 443 in the provider's own firewall, such as an AWS security group or an Azure network security group.
- **A router**, when people reach the server from the internet: forward TCP and UDP port 443 to the server.

## Ports

With HTTPS on:

- **[`tls_port`](configuration.md#tls_port)**, 443 unless you change it, serves HTTPS over TCP and HTTP/3 over UDP.
- **[`port`](configuration.md#port)**, 3000 unless you change it, only redirects plain HTTP to HTTPS. Set it to `80` so that typing `pvcs.example.com` into a browser finds the server. To turn the redirect off, set it to the same as `tls_port`.

PolymerVCS clients, invite links and Let's Encrypt always use port 443. Only change `tls_port` when something forwards port 443 to the server's port. See [When the server can't listen on port 443](#when-the-server-cant-listen-on-port-443).

## Invite links and email

With HTTPS, invite and password reset links are made from the domain, such as `https://pvcs.example.com/...`, and [`base_url`](configuration.md#base_url) isn't used.

The server only sends email when it has HTTPS. Without it, it shows each link for you to send yourself, even when email is set up.

## Before you switch an existing server

- **Workspaces remember the address they were created with.** Set up HTTPS before your team creates workspaces. If you switch later, have everyone sign in with the new address and create new workspaces.
- **Browsers remember HTTPS.** Once a browser has opened the server over HTTPS, it only opens that domain over HTTPS for a year, even after you turn HTTPS off.
