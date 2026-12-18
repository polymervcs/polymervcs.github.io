# Diff and merge tools

PolymerVCS compares and merges files with tools you already have. Choose them in **Settings**: click the settings button at the top right of any screen.

- The **merge tool** is what **Merge in external tool** opens, to resolve a conflict. See [Merging](merging.md).
- The **diff tool** is what **Diff to workspace** and the other **Diff** items open, to compare two versions of a file.

Each can be **None**, **Beyond Compare**, **Meld**, or **Custom**.

## Beyond Compare and Meld

PolymerVCS runs Beyond Compare as `bcomp`, or as `bcompare` where there's no `bcomp`, and Meld as `meld`. The tool has to be on your `PATH`. On Windows, Beyond Compare's installer doesn't add its folder to `PATH`, so add it yourself, or use **Custom** with the full path to `BComp.exe`.

## Custom tools

For **Custom**, enter the command to run. It's split into arguments the way programs read their command line on your system, and these placeholders are replaced with the paths of the files:

| Tool | Placeholder | Replaced with |
| --- | --- | --- |
| Merge | `$WORKSPACE` | Your version |
| Merge | `$INCOMING` | The version from the branch you're merging from |
| Merge | `$ANCESTOR` | The version both started from |
| Merge | `$MERGED` | Where to save the result |
| Diff | `$OLD` | The older version |
| Diff | `$NEW` | The newer version, or yours |

On Linux and macOS, it's split like a shell command: `"` and `'` quote, and `\` escapes the character after it. On Windows, only `"` quotes, and `\` is kept as it is, so a path like `C:\Tools\merge.exe` works as it's written. Put a path with spaces in it in `"` quotes, such as `"C:\Program Files\Beyond Compare 5\BComp.exe"`.

`$MERGED` starts out as a copy of your version. PolymerVCS waits for the merge tool to exit, and the conflict is only resolved if `$MERGED` was saved by then. So a tool that returns straight away and keeps running, like many editors, needs its wait option. The diff tool isn't waited for.

Some examples:

```text
meld "$WORKSPACE" "$ANCESTOR" "$INCOMING" --output "$MERGED"
code --wait --merge "$WORKSPACE" "$INCOMING" "$ANCESTOR" "$MERGED"
```

```text
meld "$OLD" "$NEW"
code --diff "$OLD" "$NEW"
```

## Checking for updates

The top of **Settings** shows which version you have. Click **Check for update** to see whether there's a newer one. To update, see [Install clients](install.md#updates).

## Logs

The bottom of **Settings** shows the GUI client's logs, as it works. They're a good place to look when something goes wrong, as they often say more than the error did.

- Choose which levels to show from the list. **TRACE and up** shows every line, and **ERROR and up** only the errors.
- **Clear** empties the list.

The GUI client keeps the last 5000 lines, until you close it. Every level from PolymerVCS itself is kept, but only **INFO** and up from the libraries it uses. To keep more of theirs, start the GUI client with the `RUST_LOG` environment variable set, such as `RUST_LOG=debug`.

## Where settings are kept

The GUI client's settings and your list of recent workspaces are in `.pvcs/config.json` in your home folder (`%USERPROFILE%\.pvcs\config.json` on Windows). `pvcs` uses the same file. On Linux and macOS, only you can read it.

If the file can't be read, the GUI client renames it to `config.json.bak` and starts again with default settings.

Sign-ins are stored securely in your computer's keyring: One for each server, under **PolymerVCS**:

| Platform | Keyring |
| --- | --- |
| Windows | Credential Manager |
| macOS | Keychain |
| Linux | The Secret Service, such as GNOME Keyring or KWallet. Where none is running, such as over SSH, the kernel keyring, which forgets your sign-ins when the computer restarts. |

On Linux, the Secret Service has to be unlocked for PolymerVCS to use it. It usually is once you've logged in to your desktop. If it's locked, PolymerVCS asks you to unlock it rather than prompting for its password, so unlock it yourself, such as with your desktop's passwords app, then try again.
