---
description: "Các thông báo của Kemable nghĩa là gì và nên làm gì."
---

Thông báo của Kemable nói chuyện gì đã xảy ra trong vài chữ; phần chi tiết bên dưới là lời của chính server. Khi nhờ hỗ trợ, hãy chép cả hai.

## Kết nối

| Thông báo | Thử |
|---|---|
| **Could not connect** | Kiểm tra host và port, server có đang chạy và máy này có tới được không: VPN, tường lửa hay proxy có thể đang chặn ([SSH tunnel và proxy](/docs/vi/network)). |
| **The server took too long** | Server không trả lời kịp. Compute của Neon đang ngủ có thể cần thử lại lần nữa. |
| **Access denied** | Sai user, mật khẩu, token hoặc key. Với D1, kiểm tra token có quyền **Account · D1 · Edit**. |
| **The connection settings are not valid** | Thiếu hoặc sai một ô engine cần; phần chi tiết nêu rõ (file key không đọc được, proxy `socks5://`). |
| **The secure connection failed** | TLS không thành. Với **Verify full**, chứng thư của server không được Windows tin hoặc không khớp host. Ghi file CA ở `sslrootcert` trong URL, hoặc dùng **Require**, mã hoá mà không kiểm. |
| **This SSH server's key has changed** | Xem [Tin key của server](/docs/vi/network#tin-key-của-server). |

## Chạy truy vấn

| Bạn thấy | Nghĩa là |
|---|---|
| **Stopped at 1,000 rows** | Kết quả giữ chừng ấy dòng. **Fetch all** đọc phần còn lại; **Ctrl+Alt+Enter** chạy không giới hạn. |
| **Not supported by this database** | Console của engine này không nhận câu đó; phần chi tiết ghi nó nhận gì. |
| **The connection was lost** | Server hoặc mạng làm rớt kết nối. Chạy lại: Kemable sẽ kết nối lại. |
| Câu chạy ở database không mong đợi | Mỗi tab chạy trong database mà toolbar hiện cho nó. Sau `CREATE DATABASE`, phần còn lại của script chạy trong database mới ([Cài đặt](/docs/vi/settings#chạy-running)). |
| `NOTIFY` gửi đi mà tab Live không nghe thấy | Transaction đang mở giữ tin lại tới khi `COMMIT`; tab Live có thể đang nghe ở database khác ([Tab Live](/docs/vi/live)). |

## Lưu thay đổi

| Bạn thấy | Nghĩa là |
|---|---|
| **Read-only: no primary key** | Kemable cần khoá để chỉ ra dòng nó sửa. Thêm khoá chính, hoặc sửa bằng SQL. |
| **A row being saved is no longer there; nothing was saved** | Có người vừa xoá hay đổi dòng đó. Thay đổi của bạn vẫn còn trên lưới: đọc lại bảng, hoặc bỏ thay đổi. |
| **Save or discard the table's edits first (Ctrl+S)** | Sort, chuyển trang và ngắt kết nối phải đợi khi tab còn thay đổi chưa lưu. |

## Bản thân Kemable

| Bạn thấy | Thử |
|---|---|
| Windows SmartScreen cảnh báo trình cài đặt | Trình cài đặt trên GitHub chưa được ký. Hãy cài từ Microsoft Store, hoặc xem [Cài đặt](/docs/vi/install#hoặc-cài-từ-github). |
| Kemable không mở, báo về WebView2 | Cài [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) của Microsoft. |
| Không mở được cửa sổ Kemable thứ hai | Kemable chạy một bản cho mỗi người dùng Windows; mở lần nữa sẽ đưa cửa sổ đang mở lên trước. |
| **The update is not signed by Kemable** | File tải về không khớp chữ ký của Kemable, nên không có gì được cài. Thử lại sau, hoặc cài từ Microsoft Store. |

## Vẫn chưa được

[Mở issue trên GitHub](https://github.com/SoleBuilt/Kemable/issues/new) kèm thông báo, phần chi tiết và phiên bản của engine, hoặc viết cho [solebuilt.sb@gmail.com](mailto:solebuilt.sb@gmail.com). Lỗi bảo mật xin gửi riêng: xem [Security](/security).
