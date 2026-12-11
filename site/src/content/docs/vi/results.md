---
description: "Chọn và chép từ lưới, phân trang một bảng, sắp xếp và lọc trên server hoặc trong Kemable."
---

## Lưới

Lưới chỉ vẽ các dòng đang hiện, nên kết quả hàng triệu dòng vẫn cuộn không khựng.

- Bấm một ô, **Shift**+bấm để chọn một vùng, **Ctrl**+bấm để thêm ô, **Ctrl+A** để chọn hết.
- **Ctrl+C** chép phần đã chọn thành chữ cách nhau bằng tab, dán thẳng vào bảng tính; **Ctrl+Shift+C** chép kèm tên cột.
- **Ctrl+Alt+I** mở chi tiết của dòng bên cạnh lưới: mọi trường của dòng, JSON được thụt lề.
- `NULL` hiện màu xám, nên không bao giờ trông giống chữ "NULL".

## Tab bảng

Double-click một bảng hay view trong cây để mở nó trong tab bảng. Tab đọc từng trang một, theo thứ tự khoá của bảng, và đếm số dòng trên server.

| Phím | Làm gì |
|---|---|
| **Ctrl+]** / **Ctrl+[** | Trang sau / trang trước |
| **Ctrl+Alt+↓** / **Ctrl+Alt+↑** | Trang cuối / trang đầu |
| **Ctrl+F** | Mở bộ lọc |

Chọn số dòng mỗi trang ở **/ page**; Kemable nhớ lựa chọn này. **Copy SQL** chép câu `SELECT` ra đúng trang đang xem, kèm bộ lọc, thứ tự và phân trang, chạy được ngay trong tab truy vấn.

## Sắp xếp

Bấm tiêu đề cột để sắp tăng dần, bấm lần nữa giảm dần, lần thứ ba bỏ sắp xếp. Giữ **Shift** để thêm cột thứ hai.

- **Trong tab bảng**, server sắp xếp cả bảng, và bạn quay về trang 1: dòng đầu là giá trị nhỏ nhất của cả bảng, không chỉ của trang đang xem.
- **Trong kết quả truy vấn**, Kemable chạy lại câu với `ORDER BY` khi có thể, để server sắp xếp. Status bar ghi "sorted by the server".
- Khi không được (kết quả đã giữ trọn, kết quả đang lọc, Redis, tab Live), Kemable tự sắp các dòng nó đang giữ, ngoài cửa sổ: hai triệu dòng trong chưa tới một giây. Status bar ghi "sorted in Kemable". Số nằm trong chữ được so theo giá trị, nên `item 2` đứng trước `item 10`.

## Lọc

**Ctrl+F** (khi lưới hoặc sidebar đang được chọn; trong editor, Ctrl+F là tìm chữ) mở hàng lọc. Chọn cột, điều kiện và giá trị, rồi **Enter** hoặc **Apply**.

- Điều kiện: is, is not, is greater than, is at least, is less than, is at most, is between, is one of (`1, 2, 3`), contains, does not contain, starts with, ends with, is NULL, is not NULL.
- **+ Add filter** thêm một điều kiện; **Match all** giữ dòng thoả mọi điều kiện, **Match any** giữ dòng thoả một điều kiện.
- Điều kiện chữ không phân biệt hoa thường. `%`, `_` và `'` được tìm đúng như chữ, không bao giờ thành ký tự đại diện.
- **SQL condition…** nhận một điều kiện của riêng bạn, ví dụ `quantity > 5 and price < 100`. Chỉ một điều kiện, không có `;`.
- **Clear** bỏ mọi bộ lọc.

Trong tab bảng, server lọc cả bảng và đếm lại. Trong kết quả truy vấn, Kemable lọc các dòng nó đang giữ ("120 of 1,000 rows held"), và **Copy WHERE** chép bộ lọc thành mệnh đề `WHERE`.

## Export từ kết quả

Công cụ của tab bảng export các dòng mà bộ lọc giữ, hoặc cả bảng, ra CSV, JSON hoặc câu `INSERT` ([Cây đối tượng](/docs/vi/objects#export)).
