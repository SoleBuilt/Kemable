---
description: "Những điều cần biết về từng engine Kemable mở được, từ chỗ lấy địa chỉ tới những gì console của nó nhận."
---

Mọi engine đều có sẵn trong Kemable: không phải tải hay bật thêm gì. Mỗi engine được kết nối đúng như công cụ của chính nó, nên các giới hạn của nó cũng đúng như bạn quen.

## PostgreSQL

- Mọi database mà tài khoản được thấy đều hiện trong cây; ô chọn trên toolbar chuyển qua lại giữa chúng, mỗi database một session.
- **Stop** gửi lệnh huỷ thật tới server.
- `LISTEN` trong [tab Live](/docs/vi/live).
- **Encryption**: **Verify full** kiểm chứng thư theo các root mà Windows tin, hoặc theo file CA ghi ở `sslrootcert` trong URL dán vào.

## SQL Server

- Đăng nhập bằng **SQL Server login** hoặc **Windows account**.
- `host\INSTANCE` tới một named instance qua SQL Server Browser. Khi đi qua SSH tunnel, hãy ghi port thay vào.
- `GO` đứng một mình trên một dòng kết thúc một batch; batch được gửi nguyên, như công cụ của SQL Server.
- Câu sửa dữ liệu T-SQL dùng `[ngoặc vuông]` và chữ `N'…'`.

## Neon

Chọn **PostgreSQL** và dán connection string từ console của Neon. Neon bắt buộc TLS; endpoint của nó nằm trong tên server, và Kemable gửi đúng tên đó. Compute đang ngủ cần vài giây để thức, nên lần kết nối đầu có thể hơi lâu.

## Supabase

Chọn **PostgreSQL** và dán connection string từ **Project Settings › Database**:

- **Direct** (`db.<ref>.supabase.co:5432`) và **session pooler** chạy như PostgreSQL thường, kể cả `LISTEN`.
- **Transaction pooler** (cổng 6543) chạy được truy vấn, nhưng không giữ được `LISTEN`.
- Trong tab Live, **Realtime** nghe thay đổi của bảng và các channel broadcast ([Tab Live](/docs/vi/live#supabase-realtime)).

## Cloudflare D1

D1 được kết nối qua HTTP API của Cloudflare, nên không cần mở port nào.

1. Trong dashboard Cloudflare, chép **Account ID** (ở trang tổng quan của tài khoản, hoặc trong URL của dashboard).
2. Tạo **API token**: My Profile › API Tokens › Create Token › Custom token, với quyền **Account · D1 · Edit**.
3. Trong Kemable, chọn **Cloudflare D1** và điền cả hai. Để trống **Database** để thấy mọi database D1 của tài khoản.

Message của mỗi câu ghi những gì D1 đếm: "D1: 1,204 rows read, 0 written, 31 ms". Stop dừng chờ ngay lập tức; phía Cloudflare câu lệnh có thể vẫn chạy xong.

## Redis

- Pane **Keys** liệt kê key bằng `SCAN`: một chữ tìm key có chứa chữ đó, `*` là glob, và bộ lọc kiểu chỉ giữ một loại. Mỗi key hiện kiểu và thời gian sống còn lại.
- Bấm một key để đọc: string là một giá trị, hash là `field, value`, list là `index, value`, set là `member`, sorted set là `member, score`, stream là `id, fields`.
- Tab truy vấn là console: mỗi dòng một lệnh, ví dụ `HGETALL user:1`. `SELECT 1` đổi database. Lệnh chiếm cả kết nối (`SUBSCRIBE`, `MONITOR`) bị từ chối ở đây: nghe là việc của [tab Live](/docs/vi/live#redis-pubsub).
- Upstash và các server TLS khác: dán URL `rediss://`.

## Firebase

Firebase được kết nối bằng **service account key**: Firebase console › Project settings › **Service accounts** › **Generate new private key**. Chọn **Firebase** rồi chọn file `.json` bằng **Browse…**. Kemable chỉ giữ đường dẫn tới file, không bao giờ giữ nội dung.

- Cây hiện **Firestore** › Collections và **Realtime Database** › Children. Double-click để đọc.
- Đọc Firestore bằng `get`:

```text
get orders
get orders/A1b2C3
get orders where total > 5 limit 10
get orders where status in '["new","paid"]'
```

- Đọc Realtime Database bằng `rtdb /path limit 5`.
- Nếu Realtime Database không ở Mỹ, điền **Realtime Database URL**. **Firestore emulator** (`localhost:8080`) đọc từ Emulator Suite.

Ghi dữ liệu từ console chưa được hỗ trợ.

## RabbitMQ

Dán URL `amqp://` hoặc `amqps://`; ô **Virtual host** hiện vhost (`%2F` là `/`). Console dùng để publish: `publish amq.topic orders.new {"id":1}`. Đọc là việc của [tab Live](/docs/vi/live#rabbitmq), từ exchange hoặc queue.

## SQLite

Mở file bằng **Ctrl+O**, hoặc một database trống trong bộ nhớ từ **Ctrl+K**. Dòng trống kết thúc một câu, như với PostgreSQL. Câu sửa dữ liệu dùng `"nháy kép"`.

## Sắp có

**PGlite**, PostgreSQL trong một file, qua một server nhỏ chạy cạnh app. Thiếu database bạn cần? [Đề nghị trên GitHub](https://github.com/SoleBuilt/Kemable/issues/new).
