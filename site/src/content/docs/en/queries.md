---
description: "Run a statement or a whole script, stop it, keep its row limit, and find it again in History, Queries and .sql files."
---

## Run

| Key | Runs |
|---|---|
| **Ctrl+Enter** | The statement under the cursor, or the selected text |
| **Ctrl+Shift+Enter** or **F5** | The whole script, statement by statement |
| **Ctrl+Alt+Enter** | The statement with no row limit |

Each statement that returns rows gets its own result tab (Result 1, Result 2, …); the status bar says how many ran ("Ran 1 of 2 statements") and how long they took. **Messages** lists what each statement did, and the server's errors with the place in the editor they point to.

### How a script is split

- On `;`, the way the engine reads it: a `;` inside a string, a comment, a dollar-quoted body or a `BEGIN … END` block does not end a statement.
- On PostgreSQL and SQLite, a **blank line** also ends a statement, so a script written without `;` still runs one statement at a time. A blank line inside a statement (between `WITH` and its `SELECT`, or before `SET` in an `UPDATE`) does not cut it.
- On SQL Server, `GO` on its own line ends a batch, and the whole batch is sent as one, as SQL Server's own tools do.

## Stop

**Stop** (or **Shift+F5** on a Live tab) cancels the statement on the server, not only in the window: PostgreSQL and SQL Server receive a real cancel request. Rows already read stay on screen.

## The row limit

The **Limit** box on the toolbar (1,000 by default, or **No limit**) says how many rows a result keeps. It never decides how far a statement runs:

- A read (`SELECT`, `VALUES`, `TABLE`, `WITH … SELECT`) stops right after the last row kept. The status bar says "Stopped at 1,000 rows", and **Fetch all** reads the rest.
- Every other statement (an `INSERT … RETURNING`, a function that writes) runs to its end; only the extra rows are not kept. A write is never cancelled half way by the limit.
- An open transaction stays open: Kemable never commits or rolls back for you.

## CREATE DATABASE

After `CREATE DATABASE`, the rest of the script runs in the new database, so a script that creates a database and then its tables does what it says. Turn this off in **Settings › Running**.

## History

The **History** pane in the sidebar keeps every statement you ran from the editor: its time, how long it took, its row count, its database, and whether it succeeded (✓), failed (✕) or was stopped (■). Statements Kemable writes itself (opening a table, sorting, paging) are not kept.

- **Search history** finds a statement by any word in it. Untick **This connection** to see every connection's.
- **Insert** (or a double-click) puts the statement in the editor on a line of its own. **Run** runs it, when it ran in the database you are in.
- A statement that holds a password (`ALTER USER … PASSWORD`, Redis `AUTH` or `CONFIG SET requirepass`) is kept as `-- not kept: this statement holds a password`.
- History keeps the 20,000 latest statements.

## Saved queries

**Ctrl+Shift+D** (or **Save query** on the toolbar) saves the editor's text, or just the selection, under a name. The **Queries** pane lists them: **Insert**, **Run**, **Edit** and **Delete**. A query is this connection's, unless you tick **Show it for every connection**.

## .sql files

- **Ctrl+O** opens a `.sql` file in a query tab; **Ctrl+S** saves it, **Ctrl+Shift+S** saves it under another name. When the file changes outside Kemable, a tab with nothing unsaved takes the new text ("Reloaded"); one with unsaved text offers **Reload from disk** or **Keep my changes**.
- **Ctrl+K › Link a folder of .sql files…** puts a folder in the **SQL files** pane, with **Find a file** across it.
- Recent files are in Ctrl+K and on the Welcome screen.

Query tabs come back when you reopen a connection, with their text: **Ctrl+T** opens one, **Ctrl+W** closes it, **Ctrl+Tab** moves to the next.

## Completion

The editor suggests tables, views, columns and keywords as you type, or on **Ctrl+Space**: tables after `FROM` and `JOIN`, a table's columns after its alias and a dot, columns of every table in the statement. Names that need quoting are inserted quoted (`"Order Events"`, `[Order Events]`). A table you just created is suggested at once.
