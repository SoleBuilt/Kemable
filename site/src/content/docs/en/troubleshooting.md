---
description: "What Kemable's messages mean and what to do about them."
---

Kemable's messages say what happened in a few words; the details below them hold the server's own words. When you ask for help, copy both.

## Connecting

| Message | Try |
|---|---|
| **Could not connect** | Check the host and port, and that the server is running and reachable from this PC: a VPN, a firewall or a proxy may be in the way ([SSH tunnels and proxies](/docs/en/network)). |
| **The server took too long** | The server did not answer in time. A suspended Neon compute may need a second try. |
| **Access denied** | Wrong user, password, token or key. For D1, check the token has **Account · D1 · Edit**. |
| **The connection settings are not valid** | A field the engine needs is missing or wrong; the details name it (a key file that cannot be read, a `socks5://` proxy). |
| **The secure connection failed** | TLS failed. With **Verify full**, the server's certificate is not trusted by Windows or does not match the host. Give the CA file as `sslrootcert` in the URL, or use **Require**, which encrypts without checking. |
| **This SSH server's key has changed** | See [Trust the server's key](/docs/en/network#trust-the-servers-key). |

## Running

| You see | Means |
|---|---|
| **Stopped at 1,000 rows** | The result keeps that many rows. **Fetch all** reads the rest; **Ctrl+Alt+Enter** runs with no limit. |
| **Not supported by this database** | The statement is not one this engine's console takes; the details say what it does take. |
| **The connection was lost** | The server or the network dropped the link. Run again: Kemable connects again. |
| A statement runs in an unexpected database | Each tab runs in the database the toolbar shows for it. After `CREATE DATABASE`, the rest of the script runs in the new one ([Settings](/docs/en/settings#running)). |
| `NOTIFY` sends, the Live tab hears nothing | An open transaction holds notifications until `COMMIT`; the Live tab may listen in another database ([Live tabs](/docs/en/live)). |

## Saving edits

| You see | Means |
|---|---|
| **Read-only: no primary key** | Kemable needs a key to name the row it changes. Add one, or change the rows with SQL. |
| **A row being saved is no longer there; nothing was saved** | Someone deleted or changed the row meanwhile. Your changes are still in the grid: read the table again, or discard. |
| **Save or discard the table's edits first (Ctrl+S)** | Sorting, paging and disconnecting wait while a tab has unsaved changes. |

## Kemable itself

| You see | Try |
|---|---|
| Windows SmartScreen warns about the installer | The GitHub installer is not code-signed. Install from the Microsoft Store instead, or see [Install](/docs/en/install#or-install-from-github). |
| Kemable does not start, with a message about WebView2 | Install the [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) from Microsoft. |
| A second Kemable window does not open | Kemable runs once per Windows user; opening it again brings the open window forward. |
| **The update is not signed by Kemable** | The download did not match Kemable's signature, so nothing was installed. Try again later, or install from the Microsoft Store. |

## Still stuck

[Open an issue on GitHub](https://github.com/SoleBuilt/Kemable/issues/new) with the message, its details and the engine's version, or write to [solebuilt.sb@gmail.com](mailto:solebuilt.sb@gmail.com). Security problems go privately: see [Security](/security).
