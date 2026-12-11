---
description: "Open a SQLite file, connect to a server with a form or a pasted URL, save the connection, and share one login among many."
---

## SQLite: a file or memory

- **Ctrl+O** (**Open file…**) opens a `.db`, `.sqlite` or `.sqlite3` file. The same dialog opens `.sql` scripts.
- **Ctrl+K › Open an in-memory database** opens an empty SQLite database that lives until you close it. It is the quickest way to try Kemable.

## A server: New connection

Press **Ctrl+N** (or **Ctrl+K › New connection…**). Pick the **Engine**: PostgreSQL, SQL Server, Redis, RabbitMQ, Cloudflare D1 or Firebase. Neon and Supabase are PostgreSQL: pick PostgreSQL and paste their address.

### Paste a URL

The **Connection URL** box fills the form from an address, so you can paste the one your provider shows:

| Engine | URL |
|---|---|
| PostgreSQL, Neon, Supabase | `postgres://user:password@host:5432/database` |
| SQL Server | `sqlserver://user:password@host:1433/database` |
| Redis | `redis://:password@host:6379/0`, or `rediss://` for TLS |
| RabbitMQ | `amqp://user:password@host:5672/vhost`, or `amqps://` for TLS |

Cloudflare D1 and Firebase have no URL: D1 takes an **Account ID** and an **API token**, Firebase a **Service account key file** ([Notes for each engine](/docs/en/engines)).

### Or fill in the form

- **Host** and **Port**. For SQL Server, `host\INSTANCE` reaches a named instance through SQL Server Browser, with no port.
- **User** and **Password**. SQL Server also signs in with your **Windows account**, with no password.
- **Database**: optional. Left empty, every database the login may see shows in the tree, and the toolbar's database picker switches between them.
- **Encryption** (PostgreSQL and SQL Server): **Disable**, **Prefer** (encrypt, do not check the certificate), **Require** (encrypt, do not check the certificate) or **Verify full** (check the certificate and the host). Cloud servers want at least Require.
- **Colour**: a dot beside the connection's name in Ctrl+K and the saved list, to tell production from the rest at a glance.

### Test, then Connect

**Test** opens the connection and closes it again, and says what it reached ("Connected", with the server's version) or why it could not. **Connect** opens it. With **Save this connection** ticked, Kemable keeps it for next time; with **Keep the password** ticked, the password goes to Windows Credential Manager.

## Saved connections

Saved connections are in **Ctrl+K**, under **Saved connections**: type a few letters of the name and press Enter. The title bar's connection menu offers **Edit this connection…**, **Duplicate**, **Disconnect** and **Delete…**.

A saved password is bound to the host, port and user it was saved for. If you change any of them, Kemable asks for the password again rather than send it somewhere new.

## Credential profiles

A credential profile is a user and a password that many connections share: change the password once and every connection that uses the profile follows. Open **Ctrl+K › Credential profiles…**, or pick **Profile** under **Credentials** in the connection form. **Save these as a profile…** turns the user and password you typed into a profile. Profiles are for PostgreSQL and SQL Server.

## Through a tunnel or a proxy

Tick **Connect through an SSH tunnel** to reach a server only a bastion can see. Kemable also goes through the HTTP proxy that `ALL_PROXY` or `HTTPS_PROXY` names. Both are in [SSH tunnels and proxies](/docs/en/network).
