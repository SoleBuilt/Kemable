---
description: "Chạy một câu hoặc cả script, dừng nó, giới hạn số dòng, và tìm lại trong History, Queries và file .sql."
---

## Chạy

| Phím | Chạy |
|---|---|
| **Ctrl+Enter** | Câu ở vị trí con trỏ, hoặc phần đang bôi chọn |
| **Ctrl+Shift+Enter** hoặc **F5** | Cả script, lần lượt từng câu |
| **Ctrl+Alt+Enter** | Câu đó, không giới hạn số dòng |

Mỗi câu trả về dòng có tab kết quả riêng (Result 1, Result 2, …); status bar ghi đã chạy bao nhiêu câu ("Ran 1 of 2 statements") và mất bao lâu. **Messages** liệt kê từng câu đã làm gì, và lỗi của server kèm vị trí trong editor.

### Script được tách thế nào

- Theo dấu `;`, đúng như engine đọc: dấu `;` trong chuỗi, trong comment, trong thân dollar-quote hay trong khối `BEGIN … END` không kết thúc câu.
- Với PostgreSQL và SQLite, **một dòng trống** cũng kết thúc câu, nên script viết không có `;` vẫn chạy từng câu một. Dòng trống bên trong một câu (giữa `WITH` và `SELECT`, hay trước `SET` của `UPDATE`) không cắt câu đó.
- Với SQL Server, `GO` đứng một mình trên một dòng kết thúc một batch, và cả batch được gửi nguyên, như công cụ của SQL Server.

## Dừng

**Stop** (hoặc **Shift+F5** ở tab Live) huỷ câu lệnh trên server, không chỉ trên cửa sổ: PostgreSQL và SQL Server nhận một lệnh huỷ thật. Các dòng đã đọc vẫn còn trên màn hình.

## Giới hạn dòng

Ô **Limit** trên toolbar (mặc định 1.000, hoặc **No limit**) quyết định kết quả giữ bao nhiêu dòng. Nó không bao giờ quyết định câu lệnh chạy tới đâu:

- Câu chỉ đọc (`SELECT`, `VALUES`, `TABLE`, `WITH … SELECT`) dừng ngay sau dòng cuối được giữ. Status bar ghi "Stopped at 1,000 rows", và **Fetch all** đọc phần còn lại.
- Mọi câu khác (`INSERT … RETURNING`, một hàm có ghi) chạy tới cuối; chỉ các dòng thừa là không được giữ. Giới hạn dòng không bao giờ huỷ một câu ghi giữa chừng.
- Transaction đang mở vẫn mở: Kemable không bao giờ tự commit hay rollback thay bạn.

## CREATE DATABASE

Sau `CREATE DATABASE`, phần còn lại của script chạy trong database mới, nên script tạo database rồi tạo bảng làm đúng như nó viết. Tắt ở **Settings › Running**.

## History

Pane **History** ở sidebar giữ mọi câu bạn chạy từ editor: giờ chạy, thời gian, số dòng, database, và kết quả thành công (✓), lỗi (✕) hay bị dừng (■). Các câu Kemable tự viết (mở bảng, sort, phân trang) không được giữ.

- **Search history** tìm câu theo bất kỳ chữ nào trong đó. Bỏ tick **This connection** để thấy câu của mọi kết nối.
- **Insert** (hoặc double-click) đưa câu vào editor trên một dòng riêng. **Run** chạy nó, khi nó đã chạy trong đúng database bạn đang ở.
- Câu có mật khẩu (`ALTER USER … PASSWORD`, `AUTH` hay `CONFIG SET requirepass` của Redis) được ghi là `-- not kept: this statement holds a password`.
- History giữ 20.000 câu gần nhất.

## Truy vấn đã lưu

**Ctrl+Shift+D** (hoặc **Save query** trên toolbar) lưu nội dung editor, hoặc chỉ phần đang chọn, dưới một cái tên. Pane **Queries** liệt kê chúng: **Insert**, **Run**, **Edit** và **Delete**. Một truy vấn thuộc về kết nối hiện tại, trừ khi bạn tick **Show it for every connection**.

## File .sql

- **Ctrl+O** mở file `.sql` trong một tab truy vấn; **Ctrl+S** lưu, **Ctrl+Shift+S** lưu với tên khác. Khi file bị sửa ngoài Kemable, tab chưa có gì chưa lưu sẽ lấy nội dung mới ("Reloaded"); tab có nội dung chưa lưu thì hỏi **Reload from disk** hay **Keep my changes**.
- **Ctrl+K › Link a folder of .sql files…** đưa một thư mục vào pane **SQL files**, kèm **Find a file** trong cả thư mục.
- File gần đây nằm trong Ctrl+K và ở màn hình Welcome.

Các tab truy vấn trở lại khi bạn mở lại kết nối, giữ nguyên nội dung: **Ctrl+T** mở tab, **Ctrl+W** đóng, **Ctrl+Tab** sang tab kế.

## Gợi ý khi gõ

Editor gợi ý bảng, view, cột và từ khoá khi bạn gõ, hoặc khi nhấn **Ctrl+Space**: bảng sau `FROM` và `JOIN`, cột của một bảng sau alias và dấu chấm, cột của mọi bảng trong câu. Tên cần quote được chèn sẵn quote (`"Order Events"`, `[Order Events]`). Bảng vừa tạo được gợi ý ngay.
