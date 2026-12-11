---
description: "What Kemable is, what it opens, and where to start."
---

Kemable is a fast, light database client for Windows. One window opens PostgreSQL, SQL Server, SQLite, Redis, Cloudflare D1, Firebase, RabbitMQ, Neon and Supabase. It is free and open source.

Heavy work runs in Kemable's Rust core, off the window: reading rows, sorting them, filtering them. The window only paints what is on screen, so a result of two million rows scrolls as smoothly as one of ten.

## What you can do

- **Run SQL** and see each statement's result in its own tab, with its time and row count ([Run queries](/docs/en/queries)).
- **Browse a table** page by page, sort and filter it on the server, and copy the SELECT that shows the page ([Results, sort and filter](/docs/en/results)).
- **Edit rows** in the grid, read the exact statements before they run, and save them in one transaction ([Edit rows](/docs/en/editing)).
- **Work with objects** from the tree: structure, DDL, rename, export, import and generated test rows ([The object tree](/docs/en/objects)).
- **Watch changes arrive** in a Live tab: PostgreSQL `LISTEN`, Redis pub/sub, Supabase Realtime, RabbitMQ and Firebase ([Live tabs](/docs/en/live)).
- **Reach private servers** through an SSH tunnel or an HTTP proxy ([SSH tunnels and proxies](/docs/en/network)).

## Where to start

1. [Install Kemable](/docs/en/install).
2. [Connect to a database](/docs/en/connect), or press **Ctrl+K** and pick **Open an in-memory database** to try it with nothing to set up.
3. Type a query and press **Ctrl+Enter**.

Everything in the window has a key. Press **Ctrl+K** at any time to find a command, a saved connection or a recent file; [Keyboard shortcuts](/docs/en/shortcuts) lists the rest.

## Your data stays yours

Kemable has no server of its own and no account. Queries and rows go between your computer and your databases only. Passwords stay in Windows Credential Manager. The only request Kemable makes by itself, when installed from GitHub, is a check for a new version, which you can turn off ([Settings and data](/docs/en/settings)). The [Security](/security) page has the details.

> Kemable runs on Windows 10 and 11 today. macOS and Linux will follow, with their own windows over the same core.
