---
description: "Cây ở sidebar và menu của nó: cấu trúc, DDL, đổi tên, bảo trì, drop, export, import và sinh dữ liệu."
---

## Cây

Pane **Objects** hiện các database của server, schema của chúng, và bảng, view, hàm cùng các đối tượng khác bên trong, được đọc khi bạn mở một nhánh. Gõ vào ô lọc để tìm theo tên. **Ctrl+R** đọc lại cây; câu `CREATE` hay `DROP` bạn chạy sẽ tự cập nhật cây.

Ô chọn database trên toolbar đổi database mà tab truy vấn chạy trong đó; mỗi tab giữ database riêng.

Redis có pane **Keys** thay cho cây, còn Firebase hiện collection của Firestore và các con của Realtime Database ([Ghi chú theo engine](/docs/vi/engines)).

## Menu

Bấm chuột phải vào một đối tượng để thấy các việc hợp với nó:

| Mục | Làm gì |
|---|---|
| **Show Structure** | Cột, kiểu, khoá và index |
| **Show DDL** / **Copy DDL** | Câu lệnh tạo ra đối tượng |
| **Edit View Definition** | Một tab truy vấn với `CREATE OR REPLACE` của view (hoặc dạng của engine) |
| **Rename** (**F2**) | Đổi tên |
| **Edit Comment** | Comment của đối tượng (PostgreSQL, SQL Server) |
| **Maintenance** | Việc bảo trì của từng engine: VACUUM, ANALYZE, REINDEX với PostgreSQL và SQLite; UPDATE STATISTICS, REORGANIZE, REBUILD, DBCC CHECKTABLE với SQL Server |
| **Truncate** (**Alt+Delete**) | Làm rỗng bảng |
| **Drop** (**Delete**) | Xoá đối tượng; PostgreSQL có thêm CASCADE |
| **Copy Qualified Name** | `"schema"."table"`, quote theo kiểu của engine |
| **Export**, **Import**, **Generate Rows** | Xem bên dưới |

Mục nào thay đổi database đều mở một hộp thoại hiện đúng các câu lệnh trước, và chỉ chạy khi bạn bảo. Drop và Truncate hỏi bằng nút màu đỏ.

## Export

**Export** ghi mọi dòng của bảng, hoặc các dòng mà bộ lọc của tab giữ, ra **CSV**, **JSON** hoặc câu `INSERT` **SQL**. Các dòng chảy thẳng vào file, nên bảng lớn cỡ nào cũng tốn chừng ấy bộ nhớ. File được ghi dưới một tên tạm và đổi tên khi xong: dừng giữa chừng không để lại file dở dang.

## Import

**Import** đọc một file CSV (UTF-8 hoặc UTF-16; Kemable tự tìm dấu phân cách) vào bảng, khớp trường với cột theo tên, hoặc vào một bảng mới mà Kemable đề xuất kiểu cột từ dữ liệu (mã có số 0 đứng đầu vẫn là chữ) và bạn sửa được. Cả lần import là một transaction: dừng giữa chừng, hoặc một dòng lỗi, thì không có gì được giữ.

## Generate Rows

**Generate Rows** đổ vào bảng các dòng hợp với kiểu của từng cột và với điều mà tên cột cho biết: email, số điện thoại, tên, thành phố, mã. Nó bỏ qua các cột server tự điền, và đếm khoá số nguyên đơn tăng dần từ giá trị lớn nhất. Một seed giúp sinh ra đúng các dòng ấy mỗi lần. Email dùng domain ví dụ; dữ liệu trông thật nhưng không có gì là thật.

Import và Generate Rows chạy trên session của editor: nếu bạn đang mở transaction ở đó, chúng chạy dưới một savepoint bên trong nó.
