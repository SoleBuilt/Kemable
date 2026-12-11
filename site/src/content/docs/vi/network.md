---
description: "Tới database chỉ bastion thấy được qua SSH tunnel, và đi qua HTTP proxy của công ty."
---

## SSH tunnel

SSH tunnel tới database thông qua một SSH server (bastion), giống `ssh -L`, mà không phải chạy gì bằng tay. Nó dùng được với PostgreSQL, SQL Server, Redis và RabbitMQ, và mọi thứ đều đi qua nó: truy vấn, Stop, session của từng database và tab Live.

### Thiết lập

1. Trong form kết nối (**Ctrl+N**), điền **Host** và **Port** của database **theo cách SSH server nhìn thấy**: thường là `localhost`, hoặc một tên nội bộ như `db.internal`.
2. Tick **Connect through an SSH tunnel**.
3. Điền **SSH host**, **SSH port** (22) và **SSH user**.
4. Chọn cách đăng nhập ở **SSH sign-in**:
   - **Password**: mật khẩu SSH.
   - **Private key**: **Browse…** tới file key (không phải file `.pub`), và **Key passphrase** nếu key có passphrase.
5. **Test**.

Với SQL Server qua tunnel, hãy ghi port (1433); `host\INSTANCE` không đi qua tunnel được.

### Tin key của server

Lần đầu, Kemable dừng trước khi đăng nhập và hiện key của server: "bastion.example.com is not a known SSH server", kèm fingerprint (`ED25519 SHA256:…`). So nó với fingerprint quản trị viên đưa, hoặc với `ssh-keygen -lf` trên server, rồi chọn **Trust this key**. Kemable lưu key vào `known_hosts` trong [thư mục dữ liệu](/docs/vi/install#kemable-giữ-dữ-liệu-ở-đâu) và không hỏi lại.

Nếu sau này key đổi, Kemable từ chối kết nối: "This SSH server's key has changed", không có nút để tin. Kẻ tấn công đứng giữa trông đúng như vậy. Khi bạn biết chắc key đổi là bình thường (server được dựng lại), xoá dòng của nó trong `known_hosts` của Kemable, và Kemable sẽ hỏi lại như lần đầu.

Mật khẩu SSH và passphrase của key được cất trong Windows Credential Manager, gắn với SSH server lúc lưu.

### Khi không được

| Thông báo | Nghĩa là |
|---|---|
| Could not reach the SSH server | SSH host hoặc port sai, hoặc có tường lửa chặn giữa đường |
| The SSH server refused the login | SSH user, mật khẩu hoặc key sai, hoặc key cần passphrase |
| The SSH server would not reach the database | Bastion không tới được host và port của database: kiểm tra lại chúng theo cách bastion nhìn thấy |

## HTTP proxy

Nếu mạng của bạn ra internet qua một proxy, Kemable dùng proxy mà các biến môi trường này chỉ ra, như các công cụ dòng lệnh:

| Biến | Dùng để |
|---|---|
| `ALL_PROXY` hoặc `HTTPS_PROXY` | Proxy: `http://proxy.example.com:8080`, hoặc `http://user:password@proxy.example.com:8080` |
| `NO_PROXY` | Các host đi thẳng, cách nhau bằng dấu phẩy: `localhost,.internal.example.com` |

- Mọi engine đều đi qua nó: PostgreSQL, SQL Server, Redis, RabbitMQ, Supabase Realtime, D1, Firebase, và SSH tunnel tới bastion.
- Proxy chỉ chuyển tiếp byte (`CONNECT`), nên TLS vẫn do Kemable kiểm, từ đầu tới cuối, như khi nối thẳng.
- Chính máy này (`localhost`, `127.0.0.1`) luôn được nối thẳng.
- Proxy `socks5://` không được hỗ trợ: Kemable báo rõ thay vì lặng lẽ nối thẳng.
- Mật khẩu của proxy không bao giờ hiện ra hay bị ghi ở đâu.

Đặt biến ở **Windows Settings › System › About › Advanced system settings › Environment Variables**, rồi đóng hẳn Kemable và mở lại: một chương trình đọc biến môi trường lúc nó khởi động.

Nếu proxy từ chối hoặc không chạy, Kemable báo "Could not connect" hoặc "The connection was lost", và phần chi tiết nêu tên proxy.
