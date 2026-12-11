---
description: "Reach a database only a bastion can see through an SSH tunnel, and go through your company's HTTP proxy."
---

## SSH tunnels

An SSH tunnel reaches a database through an SSH server (a bastion), the way `ssh -L` does, with nothing to run by hand. It works for PostgreSQL, SQL Server, Redis and RabbitMQ, and everything goes through it: queries, Stop, every database's session and Live tabs.

### Set it up

1. In the connection form (**Ctrl+N**), fill in **Host** and **Port** of the database **as the SSH server sees them**: often `localhost`, or a private name such as `db.internal`.
2. Tick **Connect through an SSH tunnel**.
3. Fill in **SSH host**, **SSH port** (22) and **SSH user**.
4. Pick how to sign in under **SSH sign-in**:
   - **Password**: the SSH password.
   - **Private key**: **Browse…** to the key file (not the `.pub`), and its **Key passphrase** if it has one.
5. **Test**.

For SQL Server through a tunnel, give the port (1433); `host\INSTANCE` does not go through a tunnel.

### Trust the server's key

The first time, Kemable stops before it signs in and shows the server's key: "bastion.example.com is not a known SSH server", with its fingerprint (`ED25519 SHA256:…`). Compare it with the one your administrator gives you, or with `ssh-keygen -lf` on the server, then select **Trust this key**. Kemable keeps it in `known_hosts` in its [data folder](/docs/en/install#where-kemable-keeps-your-data) and does not ask again.

If the key changes later, Kemable refuses to connect: "This SSH server's key has changed", with no button to trust it. That is what an attacker in the middle would look like. When the change is expected (the server was rebuilt), remove its line from Kemable's `known_hosts`, and Kemable asks again as the first time.

SSH passwords and key passphrases are kept in Windows Credential Manager, bound to the SSH server they were saved for.

### When it fails

| Message | Means |
|---|---|
| Could not reach the SSH server | Wrong SSH host or port, or a firewall between you |
| The SSH server refused the login | Wrong SSH user, password or key, or a key that needs its passphrase |
| The SSH server would not reach the database | The bastion cannot reach the database's host and port: check them as the bastion sees them |

## HTTP proxies

If your network reaches the internet through a proxy, Kemable uses the one these environment variables name, as command-line tools do:

| Variable | Use |
|---|---|
| `ALL_PROXY` or `HTTPS_PROXY` | The proxy: `http://proxy.example.com:8080`, or `http://user:password@proxy.example.com:8080` |
| `NO_PROXY` | Hosts reached directly, separated by commas: `localhost,.internal.example.com` |

- Every engine goes through it: PostgreSQL, SQL Server, Redis, RabbitMQ, Supabase Realtime, D1, Firebase, and SSH tunnels to the bastion.
- The proxy only passes bytes along (`CONNECT`), so TLS is still checked by Kemable, end to end, as on a direct link.
- This computer (`localhost`, `127.0.0.1`) is always reached directly.
- A `socks5://` proxy is not supported: Kemable says so rather than connect directly behind your back.
- The proxy's password is never shown or written anywhere.

Set the variables in **Windows Settings › System › About › Advanced system settings › Environment Variables**, then close Kemable completely and open it again: a program reads its environment when it starts.

If the proxy refuses or is down, Kemable says "Could not connect" or "The connection was lost", and the details name the proxy.
