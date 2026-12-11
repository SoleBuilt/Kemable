---
description: "Listen to channels, table changes and queues in a Live tab, one row per event, while you keep working."
---

A Live tab listens on a connection of its own and adds a row to its grid for each event that arrives. It keeps listening while you work in other tabs; the tab's label counts the events.

Press **Ctrl+Alt+L** (or **Ctrl+K › New Live tab**). The command is there for the engines that have live events: PostgreSQL, Neon, Supabase, Redis, RabbitMQ and Firebase.

## Listen and stop

1. Type what to listen to: channels, patterns, tables, exchanges or paths, depending on the engine, separated by commas.
2. Press **Enter**, **F5** or **Listen**. The status bar says **Listening**, the event count, and the database it listens in.
3. **Shift+F5** or **Stop** stops. The events stay, to read, filter, sort and copy; **Clear** empties the list.

## Read the events

- **Follow** (on by default) keeps the newest row in view. Turn it off to stay where you are while events keep counting.
- **Ctrl+F** filters the events; events that arrive later are filtered too ("96 of 5,004 events").
- Click a header to sort. Sort `received` descending to see the newest at the top.
- **Ctrl+Alt+I** shows the row's detail, with JSON laid out. **Ctrl+C** copies cells.
- A tab keeps 100,000 events, then stops and says so: "Stopped at 100,000 events".

If the connection drops, the tab stops with "The connection was lost" and keeps what it heard; **Listen** starts again. Live tabs are not reopened when Kemable starts again.

## PostgreSQL, Neon, Supabase: LISTEN

Type channels in **Channels**, and send to them with `NOTIFY` or `pg_notify` from a query tab:

```sql
NOTIFY orders, 'hello';
SELECT pg_notify('orders', '{"id": 7}');
```

The grid shows `received`, `channel`, `payload` and `pid`.

- PostgreSQL lowercases a name without double quotes, so `Orders` and `orders` are one channel. Type `"Order Events"`, with the quotes, to listen to a name with capitals or spaces.
- `NOTIFY` reaches listeners of the same database only.
- A notification is sent at `COMMIT`: in an open transaction, nothing arrives until you commit.
- Supabase's pooler on port 6543 (transaction mode) does not keep `LISTEN`; Kemable says so. Connect on port 5432.

## Supabase: Realtime

On a Supabase connection, the tab's switch offers **LISTEN | Realtime**. Realtime takes:

- **Tables**: `public.orders`, or `public.*` for a schema. A table must be in the `supabase_realtime` publication (`alter publication supabase_realtime add table public.orders;`).
- **Broadcast**: channels to hear broadcast messages on.
- **API key**: the project's anon key (or service_role key if row-level security hides the rows). Kemable keeps it in Credential Manager and clears the box.

Each change is a row with `channel`, `event` (`INSERT`, `UPDATE`, `DELETE` or a broadcast's event), `committed`, `record` and `old_record`.

## Redis: pub/sub

**Channels** takes exact names, **Patterns** globs such as `user:*`. Publish with `PUBLISH news hello` from a query tab. The grid shows `received`, `channel`, `pattern` and `message`.

To hear changes to keys, listen to `__keyspace@0__:*` in Patterns. Redis sends these only when `notify-keyspace-events` is set; Kemable says when it is empty and gives the command (`CONFIG SET notify-keyspace-events KEA`).

## RabbitMQ

- **Exchanges**: `exchange:routing key`, such as `amq.topic:orders.#`. Kemable binds a private queue that the broker deletes when you stop, so you see a copy of the messages and take nothing from anyone.
- **Take from queues**: reads from a queue you name and acknowledges each message, so the queue no longer holds it. Kemable says so before it starts.

The grid shows `exchange`, `routing_key`, `body`, `properties` and `redelivered`.

## Firebase Realtime Database

Type **Paths** (`/chats, /presence`). Each change under them is a row with `path`, `event` (`put` or `patch`) and `data`; a deletion has `data` NULL. The value at the start is not a row: only what changes after.
