---
description: "Sửa ô, thêm và xoá dòng, đọc các câu lệnh trước khi chạy, và lưu tất cả trong một transaction."
---

Dữ liệu được sửa trong tab bảng, trên bảng có khoá chính. View, hoặc bảng không có khoá, mở ở chế độ chỉ đọc, và tab ghi rõ lý do. Trong kết quả truy vấn, **Open \<table\> to edit** mở bảng mà kết quả lấy từ đó.

## Sửa, thêm, xoá

| Việc | Cách |
|---|---|
| Sửa một ô | Double-click, nhấn **F2**, hoặc gõ luôn (gõ thì thay cả giá trị) |
| Giữ ô và di chuyển | **Enter** (xuống), **Tab** (sang phải), **Shift+Tab** (sang trái) |
| Xuống dòng trong ô | **Shift+Enter** |
| Bỏ sửa ô | **Esc** |
| Đặt NULL | **Ctrl+Shift+N**, hoặc **NULL** trong ô sửa |
| Thêm dòng | **Alt+Insert**, hoặc **+ Row** |
| Đánh dấu xoá dòng | **Delete**; nhấn lần nữa để bỏ đánh dấu |

Ô đã sửa có nền vàng; dòng đánh dấu xoá bị gạch ngang, nền đỏ; dòng mới có dấu `+`, và các ô bạn để trống ghi `DEFAULT`. Sửa một ô về lại giá trị cũ thì nó không còn tính là thay đổi. Tab đếm số thay đổi ("3 changed").

## Xem trước và lưu

Nhấn **Ctrl+S** (hoặc **Preview & save**). Kemable hiện đúng các câu lệnh sẽ chạy, theo đúng thứ tự: `DELETE`, rồi `UPDATE`, rồi `INSERT`. Mỗi câu chỉ ra dòng bằng khoá của nó, giá trị được quote theo kiểu của engine:

```sql
UPDATE "public"."orders" SET "status" = 'paid' WHERE "id" = 1042;
```

**Copy SQL** chép chúng. **Save** (hoặc **Ctrl+Enter**) chạy chúng trong một transaction; **Esc** đóng hộp thoại và không chạy gì.

## Một transaction, không lưu nửa vời

- Mọi câu của một lần lưu chạy trong một transaction. Một câu lỗi thì không câu nào được giữ, và thay đổi của bạn vẫn còn trên lưới để sửa hoặc bỏ.
- Nếu một dòng bạn sửa vừa bị người khác xoá hay đổi, lần lưu dừng lại: "A row being saved is no longer there; nothing was saved".
- Nếu bạn đang mở một transaction trong editor, lần lưu chạy dưới một savepoint bên trong nó, và transaction vẫn là của bạn để commit hay rollback.

**Discard** bỏ mọi thay đổi chưa lưu. Khi tab còn thay đổi chưa lưu, sort, chuyển trang và ngắt kết nối phải đợi: "Save or discard the table's edits first (Ctrl+S)".
