---
description: "Change cells, add and delete rows, read the statements before they run, and save them in one transaction."
---

Rows are edited in a table tab, on a table with a primary key. A view, or a table without a key, opens read-only, and the tab says why. In a query result, **Open \<table\> to edit** opens the table it came from.

## Change, add, delete

| Do | How |
|---|---|
| Edit a cell | Double-click it, press **F2**, or start typing (typing replaces the value) |
| Save the cell and move | **Enter** (down), **Tab** (right), **Shift+Tab** (left) |
| A new line inside the cell | **Shift+Enter** |
| Leave the cell as it was | **Esc** |
| Set NULL | **Ctrl+Shift+N**, or **NULL** in the cell editor |
| Add a row | **Alt+Insert**, or **+ Row** |
| Mark a row to delete | **Delete**; press it again to unmark |

A changed cell turns yellow; a row marked for deletion is struck through in red; a new row is marked `+`, and the cells you leave empty show `DEFAULT`. Change a cell back to its old value and it stops counting as a change. The tab counts the changes ("3 changed").

## Preview and save

Press **Ctrl+S** (or **Preview & save**). Kemable shows the exact statements it will run, in the order it runs them: `DELETE`, then `UPDATE`, then `INSERT`. Each one names the row by its key, with values quoted the engine's way:

```sql
UPDATE "public"."orders" SET "status" = 'paid' WHERE "id" = 1042;
```

**Copy SQL** copies them. **Save** (or **Ctrl+Enter**) runs them in one transaction; **Esc** closes the preview and runs nothing.

## One transaction, nothing half saved

- Every statement of a save runs in one transaction. If one fails, none is kept, and your changes stay in the grid to fix or discard.
- If a row you changed was deleted or changed by someone else meanwhile, the save stops: "A row being saved is no longer there; nothing was saved".
- If you left a transaction open in the editor, the save runs under a savepoint inside it, and your transaction stays yours to commit or roll back.

**Discard** drops every unsaved change. While a tab has unsaved changes, sorting, paging and disconnecting wait: "Save or discard the table's edits first (Ctrl+S)".
