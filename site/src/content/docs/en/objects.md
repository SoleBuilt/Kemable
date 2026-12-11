---
description: "The sidebar's tree and its menu: structure, DDL, rename, maintenance, drop, export, import and generated rows."
---

## The tree

The **Objects** pane shows the server's databases, their schemas, and the tables, views, functions and other objects in them, read when you open a branch. Type in the filter box to find a name. **Ctrl+R** reads the tree again; a `CREATE` or `DROP` you run updates it by itself.

The toolbar's database picker switches the database your query tabs run in; each tab keeps its own.

Redis shows a **Keys** pane instead, and Firebase its Firestore collections and Realtime Database children ([Notes for each engine](/docs/en/engines)).

## The menu

Right-click an object for what fits it:

| Item | Does |
|---|---|
| **Show Structure** | Columns, types, keys and indexes |
| **Show DDL** / **Copy DDL** | The statement that creates the object |
| **Edit View Definition** | A query tab with the view's `CREATE OR REPLACE` (or the engine's form) |
| **Rename** (**F2**) | Renames it |
| **Edit Comment** | The object's comment (PostgreSQL, SQL Server) |
| **Maintenance** | The engine's own tasks: VACUUM, ANALYZE, REINDEX on PostgreSQL and SQLite; UPDATE STATISTICS, REORGANIZE, REBUILD, DBCC CHECKTABLE on SQL Server |
| **Truncate** (**Alt+Delete**) | Empties a table |
| **Drop** (**Delete**) | Drops it; PostgreSQL offers CASCADE |
| **Copy Qualified Name** | `"schema"."table"`, quoted the engine's way |
| **Export**, **Import**, **Generate Rows** | Below |

Every item that changes the database opens a dialog with the exact statements first, and runs them only when you ask. Drop and Truncate ask with a red button.

## Export

**Export** writes every row of a table, or the rows its tab's filter keeps, to **CSV**, **JSON** or **SQL** `INSERT` statements. Rows stream straight to the file, so a table of any size takes the same memory. The file is written under a temporary name and renamed when it is complete: stopping half way leaves no half file.

## Import

**Import** reads a CSV file (UTF-8 or UTF-16; Kemable finds the separator) into the table, matching fields to columns by name, or into a new table whose column types Kemable proposes from the values (a code with a leading zero stays text) and you can change. The whole import is one transaction: stop it, or let one row fail, and nothing is kept.

## Generate Rows

**Generate Rows** fills a table with rows that fit each column's type and what its name says it holds: emails, phone numbers, names, cities, codes. It leaves out the columns the server fills, and counts a single integer key up from the largest one. A seed makes the rows the same each time. Emails use example domains; the values look real, but none is.

Import and Generate Rows run in the editor's session: if you left a transaction open there, they run under a savepoint in it.
