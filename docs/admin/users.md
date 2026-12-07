# Users and invites

People join a server by invite. Manage them on the **Users** page of the server's web UI, which lists everyone's email address, role, when they were added, and whether they're **Active** or still **Invited**.

What you can do there depends on your role. See [Roles and permissions](roles.md).

## Inviting someone

1. Under **Invite a user**, enter their email address.
2. Click **Send invite**.

Everyone you invite gets the **developer** role. To give them another, [change their role](#changing-someones-role), which you can do before they've accepted the invite.

If [email is set up](configuration.md#email), the server emails them a link, and the page says the invite is on its way. Otherwise, or if the email couldn't be sent, the page shows the link instead. Copy it and send it to them yourself.

The link takes them to a page where they choose a password. It works once, and expires after 7 days. Once they've used it, they show as **Active**, and can sign in to the GUI client. Send them the server's URL too, and point them to [Getting started](../user/getting-started.md).

Each email address can only have one account on a server.

## Resending an invite

If someone's invite expired, or they lost it, click **Resend invite** in their row. They get a new link, and the old one stops working.

## Removing someone

Click **Remove user** in their row, then **Remove**. They're signed out everywhere straight away, and can't sign in again. The commits and branches they made stay. You can't remove your own account.

## Changing someone's role

Choose their new role from the list in the **Roles** column of their row. It's saved straight away, and they can do what the new role allows from then on. See [Roles and permissions](roles.md).

You can only change someone's role when neither their current role nor their new one can do anything yours can't. So only someone with every permission, such as an admin, can make someone an admin, or move an admin to another role.

You can't change your own role. The server always needs at least one admin who has accepted their invite, so the last one can't be moved to another role.

## Resetting someone's password

When the server can [send email](configuration.md#email), people who forget their password can reset it themselves, with **Forgot your password?** on the web UI's sign-in page. See [Reset a forgotten password](../user/account.md#resetting-a-forgotten-password). Without email, they need you to do it.

If someone has forgotten their password, or you think it's been stolen, click **Reset password** in their row, then choose:

- **Send reset link**, when they've forgotten it. They get a link to choose a new password, which works once and expires after 24 hours. Their current password keeps working until they use it.
- **Force reset**, when you think someone else knows it. They're signed out everywhere straight away, and their password stops working. They get a link to choose a new one, which works once and expires after 7 days. Until they use it, they show as **Invited**, and **Resend invite** gets them a new link.

Either way, choosing a new password signs them out everywhere else, and they keep their account, with its commits, branches and role.

As with invites, the server emails the link if [email is set up](configuration.md#email). Otherwise, or if the email couldn't be sent, the page shows the link instead, for you to send them yourself.

You can only reset the password of someone who has accepted their invite, and whose role can't do anything yours can't. You can't reset your own password here. Change it on your account page instead. See [Change your password](../user/account.md#changing-your-password).

> [!IMPORTANT]
> Without email, only an admin can reset a forgotten password. If you're the server's only admin and you forget yours, nobody can reset it. Set up email, or invite a second admin.

## Sign-ins

People stay signed in to the GUI client and `pvcs`, which share a sign-in on each computer, until they haven't used PolymerVCS for about a day. Signing out of the server's web UI, with **Sign out** in the bar at the top, ends that sign-in on the server too.

To sign everyone out at once, such as when you think a sign-in has been stolen, stop the server, delete `auth/auth.secret` in its [data folder](data.md), and start it again. The server makes a new one, and every sign-in ends.
