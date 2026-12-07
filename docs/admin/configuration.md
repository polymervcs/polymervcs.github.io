# Configuration

The server's settings are in a file called `config.json`, in its data folder:

| Installed with | Config file |
| --- | --- |
| Linux packages | `/var/lib/polymervcs-server/.pvcs-server/config.json` |
| macOS | `/Library/Application Support/PolymerVCS Server/.pvcs-server/config.json` |
| Windows | `C:\Windows\ServiceProfiles\LocalService\.pvcs-server\config.json` |
| Docker | `/root/.pvcs-server/config.json`, in the container |
| Run by hand | `.pvcs-server/config.json`, in your home folder |

The server creates it the first time it starts:

```json
{
  "port": 3000,
  "tls_domain": null,
  "tls_port": 443,
  "tls_type": "LetsEncryptStaging",
  "cert_warden": null,
  "login_type": "SelfManaged",
  "base_url": "http://localhost/",
  "smtp": null,
  "s3": null
}
```

The file can hold email and storage passwords, and Cert Warden's API keys, so on Linux and macOS, only the server's own user can read it. Edit it as an administrator, such as with `sudo nano`.

## Applying changes

The server reads `config.json` when it starts, so restart it after changing the file:

| Installed with | Restart |
| --- | --- |
| Linux packages | `sudo systemctl restart polymervcs-server` |
| macOS | `sudo launchctl kickstart -k system/com.polymervcs.server` |
| Windows | `Restart-Service polymervcs-server`, in PowerShell as an administrator |
| Docker | `docker restart polymervcs` |

If the new settings don't work, such as a file that isn't valid JSON, or a domain name in `base_url` without HTTPS, the server logs why and stops. The service keeps trying to start it again until you fix the file. Check the [logs](maintenance.md#logs) after a change.

## Environment variables and command-line options

Each setting can also be given as an environment variable, or as an option when you run `pvcsserver`. When the server starts, it takes the settings in `config.json`, replaces them with any environment variables, then with any options, and saves the result back to `config.json`.

That means environment variables and options are remembered: removing one later doesn't change the setting back. Edit `config.json` to do that. It also means they apply again at every start, so if one is set, change it there rather than in `config.json`, or the file's change only lasts until the next restart.

Environment variables are how you configure the [Docker image](install.md#docker). For a systemd service, add them with:

```bash
sudo systemctl edit polymervcs-server
```

```ini
[Service]
Environment=TLS_DOMAIN=pvcs.example.com
```

Then restart the server, as in [Applying changes](#applying-changes).

## Settings

| Setting | Environment variable | Option | Default |
| --- | --- | --- | --- |
| `port` | `PORT` | `--port` | `3000` |
| `tls_domain` | `TLS_DOMAIN` | `--tls-domain` | |
| `tls_port` | `TLS_PORT` | `--tls-port` | `443` |
| `tls_type` | `TLS_TYPE` | `--tls-type` | `LetsEncryptStaging` |
| `cert_warden.url` | `CERT_WARDEN_URL` | `--cert-warden-url` | |
| `cert_warden.cert_name` | `CERT_WARDEN_CERT_NAME` | `--cert-warden-cert-name` | `tls_domain` |
| `cert_warden.cert_api_key` | `CERT_WARDEN_CERT_API_KEY` | `--cert-warden-cert-api-key` | |
| `cert_warden.key_api_key` | `CERT_WARDEN_KEY_API_KEY` | `--cert-warden-key-api-key` | |
| `base_url` | `BASE_URL` | `--base-url` | `http://localhost/` |
| `login_type` | `LOGIN_TYPE` | `--login-type` | `SelfManaged` |
| `smtp.server_url` | `SMTP_SERVER_URL` | `--smtp-server-url` | |
| `smtp.username` | `SMTP_USERNAME` | `--smtp-username` | |
| `smtp.password` | `SMTP_PASSWORD` | `--smtp-password` | |
| `s3.endpoint` | `S3_ENDPOINT` | `--s3-endpoint` | |
| `s3.bucket_name` | `S3_BUCKET_NAME` | `--s3-bucket-name` | |
| `s3.access_key_id` | `S3_ACCESS_KEY_ID` | `--s3-access-key-id` | |
| `s3.secret_access_key` | `S3_SECRET_ACCESS_KEY` | `--s3-secret-access-key` | |
| `s3.region` | `S3_REGION` | `--s3-region` | |
| `s3.prefix` | `S3_PREFIX` | `--s3-prefix` | |

### `port`

The TCP port the server listens on for plain HTTP, on every network interface.

Without HTTPS, people include it in the server's address, such as `192.168.1.20:3000`. With HTTPS, it only redirects to HTTPS. See [Ports](https.md#ports).

### `tls_domain`

The domain name to serve HTTPS for, such as `pvcs.example.com`. Setting it turns HTTPS on, with a certificate from Let's Encrypt or your own, as [`tls_type`](#tls_type) says. See [HTTPS](https.md).

### `tls_port`

The port the server serves HTTPS and HTTP/3 on, when `tls_domain` is set. Leave it at `443` unless something forwards port 443 to another one. See [When the server can't listen on port 443](https.md#when-the-server-cant-listen-on-port-443).

### `tls_type`

Where the certificate for `tls_domain` comes from:

- `LetsEncryptStaging` (`lets-encrypt-staging` as an option) only does a trial run with Let's Encrypt: the server checks that it can get a certificate, logs whether it could, and stops. It's the default. See [Using a certificate from Let's Encrypt](https.md#using-a-certificate-from-lets-encrypt).
- `LetsEncryptProduction` (`lets-encrypt-production` as an option) gets a real certificate from Let's Encrypt, keeps it renewed, and serves HTTPS with it.
- `CertWarden` (`cert-warden` as an option) downloads the certificate from a Cert Warden server, set up with the [Cert Warden settings](#cert-warden), and serves each renewed one as soon as Cert Warden has it. See [Using a certificate from Cert Warden](https.md#using-a-certificate-from-cert-warden).
- `Custom` (`custom` as an option) serves your own certificate, from `<tls_domain>.crt` and `<tls_domain>.key` in the `cert` folder in the server's data folder. See [Using your own certificate](https.md#using-your-own-certificate).

It has no effect without `tls_domain`.

### Cert Warden

Where the server downloads its certificate from, when [`tls_type`](#tls_type) is `CertWarden`. See [Using a certificate from Cert Warden](https.md#using-a-certificate-from-cert-warden).

```json
"cert_warden": {
  "url": "https://certwarden.example.com:4055",
  "cert_name": null,
  "cert_api_key": "the certificate's API key",
  "key_api_key": "the private key's API key"
}
```

- `url` is where Cert Warden is reached, with its port, such as `https://certwarden.example.com:4055`. Use its HTTPS port, as the private key is downloaded from it. With an `http://` URL, the server warns about it each time it starts.
- `cert_name` is the certificate's name in Cert Warden. Leave it out, or `null`, when the name is the same as `tls_domain`.
- `cert_api_key` is the certificate's API key in Cert Warden.
- `key_api_key` is the API key of the certificate's private key in Cert Warden.

`url` and both API keys are all needed. Giving only some of them stops the server from starting, and so does setting `tls_type` to `CertWarden` without them. They have no effect with any other `tls_type`.

### `base_url`

The address people reach the server at, when it doesn't have HTTPS. Invite links, and the update emails sent to admins, are made from it.

Without HTTPS, it has to be the server's IP address, such as `http://192.168.1.20`. The server always adds its own `port` to it, so leave the port out. One given here is ignored. A domain name here stops the server from starting unless `tls_domain` is set, as domain names are only served over HTTPS.

With HTTPS, links are made from `tls_domain` instead, and `base_url` isn't used.

### `login_type`

How people sign in. The only choice so far is `SelfManaged` (`self-managed` as an option), where the server keeps its own accounts and passwords.

## Email

With email set up, the server emails invites and password reset links, lets people [reset a forgotten password](../user/account.md#resetting-a-forgotten-password) themselves, and tells admins when there's a new version. Without it, nothing is emailed, you send each link yourself, and only admins can reset passwords.

The server only sends email when it has [HTTPS](https.md). Without HTTPS, it ignores these settings, and logs that no emails will be sent.

```json
"smtp": {
  "server_url": "smtp.example.com",
  "username": "vcs@example.com",
  "password": "the account's password"
}
```

- `server_url` is the host name of your mail provider's SMTP server. The server connects to it on port 465, with TLS, and checks its certificate. Mail servers that only offer port 587 with STARTTLS aren't supported yet.
- `username` is the account to sign in to the mail server as. It has to be an email address, as it's also the address the emails come from, with "PolymerVCS" as the sender's name.
- `password` is that account's password. Providers that use two-factor sign-in usually need an app password here.

All three are needed. Giving only some of them stops the server from starting.

### Sending email from a Gmail account

Gmail doesn't let the server sign in with your Google password. Give it an app password instead, a separate password made just for the server.

1. Turn on [2-Step Verification](https://myaccount.google.com/signinoptions/twosv) for the Google account, if it isn't on already. App passwords can't be made without it.
1. Go to [App passwords](https://myaccount.google.com/apppasswords), and sign in again if you're asked to.
1. Type a name to remember it by, such as "PolymerVCS server", and click **Create**.
1. Copy the 16-letter password Google shows. It's only shown once, so put it in `config.json` straight away.

```json
"smtp": {
  "server_url": "smtp.gmail.com",
  "username": "you@gmail.com",
  "password": "abcdefghijklmnop"
}
```

- Leave the spaces out of the password. Google shows it in groups of four, but they aren't part of it.
- `username` is the whole Gmail address, and the emails come from it.
- Changing the Google account's password removes its app passwords. Make a new one and put it in `config.json` if that happens.
- If there's no **App passwords** page, the account can't have them. That happens when it only signs in with security keys, uses Advanced Protection, or is a Google Workspace account whose admin has turned them off.
- Gmail limits how many emails an account sends each day, about 500 for a personal account. That's plenty for invites and update emails, but a large team invited all at once can reach it.

## File storage

The server keeps file contents in its data folder unless you give it an S3-compatible bucket, such as Amazon S3, Cloudflare R2, Backblaze B2 or MinIO. Its databases stay in the data folder either way.

```json
"s3": {
  "endpoint": "https://s3.us-east-1.amazonaws.com",
  "bucket_name": "example-polymervcs",
  "access_key_id": "AKIA...",
  "secret_access_key": "...",
  "region": "us-east-1",
  "prefix": "polymervcs"
}
```

- `endpoint` is the storage provider's URL. It has to start with `https://`. Buckets are addressed by path, as `<endpoint>/<bucket_name>`.
- `bucket_name`, `access_key_id` and `secret_access_key` are the bucket and the keys to reach it with. The keys need to be able to read, write and delete objects in the bucket.
- `region` is optional. It's `us-east-1` when it's left out.
- `prefix` is optional. It's a folder in the bucket to keep everything in, so one bucket can hold several servers' files.

The endpoint, bucket and both keys are all needed. Giving only some of them stops the server from starting.

Changing where files are stored doesn't move the ones already stored. Set up S3 before anyone commits, or see [Data and backups](data.md#moving-files-to-s3) to move them.
