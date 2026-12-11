---
description: "What to know about each engine Kemable opens, from where to find its address to what its console accepts."
---

Every engine is built into Kemable: there is nothing to download or turn on. Each is reached the way its own tools reach it, so its limits behave as you expect.

## PostgreSQL

- Every database the login may see shows in the tree; the toolbar's picker switches between them, each with its own session.
- **Stop** sends a real cancel request to the server.
- `LISTEN` in a [Live tab](/docs/en/live).
- **Encryption**: **Verify full** checks the certificate against Windows' trusted roots, or against a CA file given as `sslrootcert` in a pasted URL.

## SQL Server

- Sign in with a **SQL Server login** or your **Windows account**.
- `host\INSTANCE` reaches a named instance through SQL Server Browser. Through an SSH tunnel, give the port instead.
- `GO` on its own line ends a batch; a batch is sent whole, as SQL Server's own tools send it.
- T-SQL edits use `[brackets]` and `N'…'` text.

## Neon

Pick **PostgreSQL** and paste the connection string from Neon's console. Neon requires TLS; its endpoint travels in the server name, which Kemable sends. A suspended compute wakes in a few seconds, so the first connection may take a moment.

## Supabase

Pick **PostgreSQL** and paste the connection string from **Project Settings › Database**:

- **Direct** (`db.<ref>.supabase.co:5432`) and the **session pooler** work as plain PostgreSQL, `LISTEN` included.
- The **transaction pooler** (port 6543) works for queries, but cannot keep `LISTEN`.
- In a Live tab, **Realtime** hears table changes and broadcast channels ([Live tabs](/docs/en/live#supabase-realtime)).

## Cloudflare D1

D1 is reached through Cloudflare's HTTP API, so no port is open to it.

1. In Cloudflare's dashboard, copy the **Account ID** (on the account's overview, or in the dashboard's URL).
2. Make an **API token**: My Profile › API Tokens › Create Token › Custom token, with **Account · D1 · Edit**.
3. In Kemable, pick **Cloudflare D1** and fill in both. Leave **Database** empty to see every D1 database of the account.

Each statement's message says what D1 counted: "D1: 1,204 rows read, 0 written, 31 ms". Stop stops waiting at once; on Cloudflare's side a statement may still finish.

## Redis

- The **Keys** pane lists keys with `SCAN`: a word finds keys that contain it, `*` is a glob, and a type filter keeps one kind. Each key shows its type and its time to live.
- Click a key to read it: a string as one value, a hash as `field, value`, a list as `index, value`, a set as `member`, a sorted set as `member, score`, a stream as `id, fields`.
- The query tab is a console: one command per line, such as `HGETALL user:1`. `SELECT 1` switches the database. Commands that would take over the connection (`SUBSCRIBE`, `MONITOR`) are refused there: listening is a [Live tab](/docs/en/live#redis-pubsub)'s job.
- Upstash and other TLS servers: paste the `rediss://` URL.

## Firebase

Firebase is reached with a **service account key**: Firebase console › Project settings › **Service accounts** › **Generate new private key**. Pick **Firebase** and choose the `.json` file with **Browse…**. Kemable keeps the file's path, never its content.

- The tree shows **Firestore** › Collections and **Realtime Database** › Children. Double-click one to read it.
- Read Firestore with `get`:

```text
get orders
get orders/A1b2C3
get orders where total > 5 limit 10
get orders where status in '["new","paid"]'
```

- Read the Realtime Database with `rtdb /path limit 5`.
- If your Realtime Database is outside the US, fill in **Realtime Database URL**. **Firestore emulator** (`localhost:8080`) reads from the Emulator Suite.

Writes are not supported from the console yet.

## RabbitMQ

Paste an `amqp://` or `amqps://` URL; the **Virtual host** box shows the vhost (`%2F` is `/`). The console publishes: `publish amq.topic orders.new {"id":1}`. Reading is a [Live tab](/docs/en/live#rabbitmq)'s job, from exchanges or queues.

## SQLite

Open a file with **Ctrl+O**, or an empty database in memory from **Ctrl+K**. A blank line ends a statement, as on PostgreSQL. Edits use `"double quotes"`.

## Coming next

**PGlite**, PostgreSQL in a file, through a small server beside the app. Missing your database? [Ask for it on GitHub](https://github.com/SoleBuilt/Kemable/issues/new).
