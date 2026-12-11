---
description: "Mở file SQLite, kết nối tới server bằng form hoặc dán URL, lưu kết nối, và dùng chung một tài khoản cho nhiều kết nối."
---

## SQLite: file hoặc bộ nhớ

- **Ctrl+O** (**Open file…**) mở file `.db`, `.sqlite` hoặc `.sqlite3`. Cùng hộp thoại này mở cả script `.sql`.
- **Ctrl+K › Open an in-memory database** mở một database SQLite trống, sống tới khi bạn đóng nó. Đây là cách nhanh nhất để thử Kemable.

## Server: New connection

Nhấn **Ctrl+N** (hoặc **Ctrl+K › New connection…**). Chọn **Engine**: PostgreSQL, SQL Server, Redis, RabbitMQ, Cloudflare D1 hoặc Firebase. Neon và Supabase là PostgreSQL: chọn PostgreSQL rồi dán địa chỉ của chúng.

### Dán URL

Ô **Connection URL** điền form từ một địa chỉ, nên bạn dán thẳng địa chỉ nhà cung cấp đưa:

| Engine | URL |
|---|---|
| PostgreSQL, Neon, Supabase | `postgres://user:password@host:5432/database` |
| SQL Server | `sqlserver://user:password@host:1433/database` |
| Redis | `redis://:password@host:6379/0`, hoặc `rediss://` cho TLS |
| RabbitMQ | `amqp://user:password@host:5672/vhost`, hoặc `amqps://` cho TLS |

Cloudflare D1 và Firebase không có URL: D1 cần **Account ID** và **API token**, Firebase cần **Service account key file** ([Ghi chú theo engine](/docs/vi/engines)).

### Hoặc điền form

- **Host** và **Port**. Với SQL Server, `host\INSTANCE` tới một named instance qua SQL Server Browser, không cần port.
- **User** và **Password**. SQL Server còn đăng nhập được bằng **Windows account**, không cần mật khẩu.
- **Database**: không bắt buộc. Để trống thì mọi database mà tài khoản được thấy đều hiện trong cây, và ô chọn database trên toolbar chuyển qua lại giữa chúng.
- **Encryption** (PostgreSQL và SQL Server): **Disable**, **Prefer** (mã hoá, không kiểm chứng thư), **Require** (mã hoá, không kiểm chứng thư) hoặc **Verify full** (kiểm chứng thư và host). Server trên cloud cần ít nhất Require.
- **Colour**: một chấm màu cạnh tên kết nối trong Ctrl+K và danh sách đã lưu, để nhìn là biết đâu là production.

### Test, rồi Connect

**Test** mở kết nối rồi đóng lại, và cho biết đã tới đâu ("Connected", kèm phiên bản server) hoặc vì sao không tới được. **Connect** mở kết nối. Có tick **Save this connection** thì Kemable lưu lại cho lần sau; có tick **Keep the password** thì mật khẩu được cất vào Windows Credential Manager.

## Kết nối đã lưu

Kết nối đã lưu nằm trong **Ctrl+K**, nhóm **Saved connections**: gõ vài chữ của tên rồi nhấn Enter. Menu kết nối trên thanh tiêu đề có **Edit this connection…**, **Duplicate**, **Disconnect** và **Delete…**.

Mật khẩu đã lưu gắn với host, port và user lúc lưu. Đổi bất kỳ cái nào, Kemable hỏi lại mật khẩu thay vì gửi nó tới chỗ mới.

## Credential profile

Credential profile là một user và mật khẩu dùng chung cho nhiều kết nối: đổi mật khẩu một lần, mọi kết nối dùng profile đó đều theo. Mở **Ctrl+K › Credential profiles…**, hoặc chọn **Profile** ở mục **Credentials** trong form kết nối. **Save these as a profile…** biến user và mật khẩu vừa gõ thành một profile. Profile dùng cho PostgreSQL và SQL Server.

## Qua tunnel hoặc proxy

Tick **Connect through an SSH tunnel** để tới server chỉ bastion thấy được. Kemable cũng đi qua HTTP proxy mà `ALL_PROXY` hoặc `HTTPS_PROXY` chỉ ra. Cả hai ở trang [SSH tunnel và proxy](/docs/vi/network).
