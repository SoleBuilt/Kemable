---
description: "Requirements, installing from the Microsoft Store or GitHub, where Kemable keeps its data, updates, and uninstalling."
---

## Requirements

| | |
|---|---|
| Windows | Windows 10 (version 1809 or later) or Windows 11, 64-bit |
| WebView2 | The WebView2 Runtime, part of Windows 11 and most Windows 10 PCs |
| Rights | No administrator rights |

## Install from the Microsoft Store

1. Open [Kemable in the Microsoft Store](https://apps.microsoft.com/detail/9P243QCM9PZC?mode=direct) and select **Get** or **Install**.
2. Start **Kemable** from the Start menu.

The Store installs Kemable for your Windows account and keeps it up to date. This is the recommended way.

## Or install from GitHub

Each release on GitHub also has an installer, for PCs without the Microsoft Store:

1. Download it from the [latest release](https://github.com/SoleBuilt/Kemable/releases/latest).
2. Run it. It asks whether to install **just for you** or **for anyone using this computer** (that one, into Program Files, asks for administrator rights), then where to put Kemable. It fetches the WebView2 Runtime when it is missing.
3. On the last page, choose to start Kemable and to add a desktop shortcut.

> The GitHub installer is not signed with a code-signing certificate, so Windows SmartScreen may say "Windows protected your PC". If you downloaded it from Kemable's GitHub releases, select **More info**, then **Run anyway**. The Microsoft Store version has no such warning.

## Where Kemable keeps your data

Everything Kemable remembers sits in one folder:

| File | What it holds |
|---|---|
| `connections.json` | Saved connections: engine, host, port, user, database, colour. Never a password. |
| `profiles.json` | Credential profiles: a name and a user, never the password |
| `queries.json` | Saved queries |
| `history.db` | Query history: the 20,000 latest statements |
| `ui.json`, `pages/` | Settings, recent files, and each connection's query tabs |
| `known_hosts` | The SSH servers you trusted |

Where the folder is depends on how you installed Kemable:

- **From the Microsoft Store**: a folder named `.kemable` in your Windows profile, `%USERPROFILE%\.kemable`.
- **From GitHub**: a folder named `data` beside `Kemable.exe`. Copying the install folder elsewhere takes everything with it. If Kemable cannot write there (an old install in Program Files, for example), it uses `%APPDATA%\kemable.app` instead.

**Settings › Data** shows the folder and opens it. Passwords, API tokens and SSH passphrases are not in it: they stay in Windows Credential Manager, under your Windows account.

Installed from GitHub for everyone, the PC's users share the saved connections and tabs, but each user's passwords and trusted SSH servers remain their own.

## Updates

**From the Microsoft Store**, the Store installs new versions, as it does for its other apps. Kemable itself asks nothing. On Windows 11 24H2 and later, the Store waits until you close Kemable, so an update never stops a query; the new version starts the next time you open it.

**From GitHub**, Kemable asks GitHub once when it opens whether a newer version exists. The request reads one file and sends nothing about you or your databases. When there is one, a notice shows its release notes, with three choices:

- **Update** downloads the new version, checks its signature, closes Kemable and installs it in place. Kemable opens again on its own, with your connections, tabs and settings as they were. If a `.sql` file has unsaved changes or a Live tab is listening, Kemable lists them first and lets you go **Back**.
- **Later** asks again in a few days.
- **Skip this version** does not ask about this version again.

An update that is not signed by Kemable is refused and nothing is installed. Turn off the check in **Settings › Updates › Check for a new version when Kemable opens**; **Check now** asks at any time.

## Uninstall

Uninstall from **Windows Settings › Apps › Installed apps › Kemable**.

- A Store install keeps `%USERPROFILE%\.kemable`, so installing it again brings everything back. Delete the folder by hand to remove it.
- A GitHub install keeps the `data` folder unless you tick **Delete the application data**.

Passwords stay in Credential Manager either way; remove them there by hand if you wish (their names end in `.Kemable`).
