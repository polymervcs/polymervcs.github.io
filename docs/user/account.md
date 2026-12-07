# Your account

Your account is on your team's server, and you manage it in the server's web UI. Open the server's address in a web browser, such as `https://vcs.example.com` or `http://192.168.1.20:3000`, and sign in with the same email address and password as the GUI client.

## See your account

Click your email address in the bar at the top of the web UI. Your account page shows:

- **Role**: what you're allowed to do on the server. See [Roles and permissions](../admin/roles.md).
- **Member since**: when you accepted your invite.
- **Last signed in**: when you last signed in, in the GUI client, `pvcs` or the web UI, in UTC.
- **Signed in on**: how many sign-ins you have, such as one for each computer's GUI client and one for the web UI.

## Change your password

1. On your account page, under **Change password**, enter your current password.
2. Enter a new one. It has to be strong enough to turn the strength bar green, and different from your current one.
3. Click **Change password**.

Changing your password signs you out everywhere else, including the GUI client and `pvcs` on every computer. Sign in to them again with your new password. The web UI you changed it in stays signed in.

## Reset a forgotten password

1. Open the server's web UI, and click **Forgot your password?** under **Sign in**.
2. Enter your email address, and click **Send reset link**.
3. Open the link in the email the server sends you, choose a new password, and click **Set password**.

The link works once, and expires after 24 hours. Your old password keeps working until you use it. Choosing a new password signs you out everywhere, so sign in to the GUI client again with it.

If you don't get an email, check your spam folder. The server sends at most one link every 5 minutes, and only to accounts that have [accepted their invite](getting-started.md#accept-your-invite). If you haven't, ask your admin to resend your invite instead.

**Forgot your password?** only appears when the server can send email, which needs [email set up](../admin/configuration.md#email) and [HTTPS](../admin/https.md). Without it, ask your admin to [reset your password](../admin/users.md#reset-someones-password).

> [!IMPORTANT]
> On a server that can't send email, only an admin can reset a forgotten password. If the server has only one admin, and they forget theirs, nobody can. [Set up email](../admin/configuration.md#email), or keep a second admin account.
