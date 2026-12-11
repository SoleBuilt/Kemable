---
description: "Select and copy from the grid, page through a table, and sort and filter on the server or in Kemable."
---

## The grid

The grid draws only the rows on screen, so a result of millions of rows scrolls without a pause.

- Click a cell, **Shift**+click to select a range, **Ctrl**+click to add cells, **Ctrl+A** for everything.
- **Ctrl+C** copies the selection as tab-separated text, ready for a spreadsheet; **Ctrl+Shift+C** copies it with the column names.
- **Ctrl+Alt+I** opens the row's detail beside the grid: every field of the row, with JSON laid out.
- `NULL` shows in grey, so it never looks like the text "NULL".

## Table tabs

Double-click a table or a view in the tree to open it in a table tab. The tab reads one page at a time, in the order of the table's key, and counts the rows on the server.

| Key | Does |
|---|---|
| **Ctrl+]** / **Ctrl+[** | Next page / previous page |
| **Ctrl+Alt+↓** / **Ctrl+Alt+↑** | Last page / first page |
| **Ctrl+F** | Open the filter |

Pick the page size in **/ page**; Kemable remembers it. **Copy SQL** copies the `SELECT` that shows the current page, with its filter, order and paging, ready to run in a query tab.

## Sort

Click a column's header to sort ascending, again for descending, a third time to go back. Hold **Shift** to add a second column.

- **In a table tab**, the server sorts the whole table, and you go back to page 1: the first row is the smallest of the table, not just of the page.
- **In a query result**, Kemable runs the statement again with `ORDER BY` when it can, so the server sorts. The status bar says "sorted by the server".
- When that is not possible (a result held whole, a filtered result, Redis, a Live tab), Kemable sorts the rows it holds, off the window: two million rows in well under a second. The status bar says "sorted in Kemable". Numbers inside text sort by their value, so `item 2` comes before `item 10`.

## Filter

**Ctrl+F** (when the grid or the sidebar has focus; in the editor, Ctrl+F searches the text) opens the filter row. Pick a column, a condition and a value, then **Enter** or **Apply**.

- Conditions: is, is not, is greater than, is at least, is less than, is at most, is between, is one of (`1, 2, 3`), contains, does not contain, starts with, ends with, is NULL, is not NULL.
- **+ Add filter** adds another; **Match all** keeps rows that meet every condition, **Match any** rows that meet one.
- Text conditions ignore case. `%`, `_` and `'` are searched as they are, never as wildcards.
- **SQL condition…** takes a condition of your own, such as `quantity > 5 and price < 100`. It must be one condition, with no `;`.
- **Clear** removes every filter.

In a table tab the server filters the whole table and counts again. In a query result Kemable filters the rows it holds ("120 of 1,000 rows held"), and **Copy WHERE** copies the filter as a `WHERE` clause.

## Export from a result

A table tab's tools export the rows its filter keeps, or the whole table, to CSV, JSON or `INSERT` statements ([The object tree](/docs/en/objects#export)).
