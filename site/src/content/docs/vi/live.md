---
description: "Nghe channel, thay đổi của bảng và queue trong tab Live, mỗi sự kiện một dòng, trong lúc bạn vẫn làm việc."
---

Tab Live nghe trên một kết nối riêng và thêm một dòng vào lưới cho mỗi sự kiện tới. Nó vẫn nghe trong lúc bạn làm việc ở tab khác; nhãn của tab đếm số sự kiện.

Nhấn **Ctrl+Alt+L** (hoặc **Ctrl+K › New Live tab**). Lệnh này có với các engine có sự kiện trực tiếp: PostgreSQL, Neon, Supabase, Redis, RabbitMQ và Firebase.

## Nghe và dừng

1. Gõ thứ cần nghe: channel, pattern, bảng, exchange hay path, tuỳ engine, cách nhau bằng dấu phẩy.
2. Nhấn **Enter**, **F5** hoặc **Listen**. Status bar ghi **Listening**, số sự kiện, và database đang nghe.
3. **Shift+F5** hoặc **Stop** để dừng. Các sự kiện vẫn còn để đọc, lọc, sắp xếp và chép; **Clear** xoá danh sách.

## Đọc sự kiện

- **Follow** (bật sẵn) giữ dòng mới nhất trong tầm nhìn. Tắt nó để đứng yên chỗ đang xem trong khi số sự kiện vẫn tăng.
- **Ctrl+F** lọc sự kiện; sự kiện tới sau cũng được lọc ("96 of 5,004 events").
- Bấm tiêu đề cột để sắp xếp. Sắp `received` giảm dần để thấy sự kiện mới nhất ở trên cùng.
- **Ctrl+Alt+I** hiện chi tiết của dòng, JSON được thụt lề. **Ctrl+C** chép ô.
- Một tab giữ 100.000 sự kiện, rồi dừng và báo: "Stopped at 100,000 events".

Nếu mất kết nối, tab dừng với "The connection was lost" và giữ những gì đã nghe; **Listen** để nghe lại. Tab Live không được mở lại khi Kemable khởi động lại.

## PostgreSQL, Neon, Supabase: LISTEN

Gõ channel vào **Channels**, rồi gửi tới đó bằng `NOTIFY` hoặc `pg_notify` từ một tab truy vấn:

```sql
NOTIFY orders, 'xin chào';
SELECT pg_notify('orders', '{"id": 7}');
```

Lưới có các cột `received`, `channel`, `payload` và `pid`.

- PostgreSQL đổi tên không có nháy kép về chữ thường, nên `Orders` và `orders` là một channel. Gõ `"Order Events"`, có nháy kép, để nghe tên có chữ hoa hay dấu cách.
- `NOTIFY` chỉ tới người nghe trong cùng database.
- Tin được gửi lúc `COMMIT`: trong một transaction đang mở, chưa có gì tới cho tới khi bạn commit.
- Pooler cổng 6543 của Supabase (chế độ transaction) không giữ được `LISTEN`; Kemable báo điều đó. Hãy kết nối cổng 5432.

## Supabase: Realtime

Với kết nối Supabase, nút chuyển của tab có **LISTEN | Realtime**. Realtime nhận:

- **Tables**: `public.orders`, hoặc `public.*` cho cả schema. Bảng phải nằm trong publication `supabase_realtime` (`alter publication supabase_realtime add table public.orders;`).
- **Broadcast**: các channel để nghe tin broadcast.
- **API key**: anon key của project (hoặc service_role key nếu row-level security ẩn các dòng). Kemable cất key vào Credential Manager và xoá trắng ô.

Mỗi thay đổi là một dòng với `channel`, `event` (`INSERT`, `UPDATE`, `DELETE` hoặc event của broadcast), `committed`, `record` và `old_record`.

## Redis: pub/sub

**Channels** nhận tên chính xác, **Patterns** nhận glob như `user:*`. Gửi bằng `PUBLISH news hello` từ một tab truy vấn. Lưới có các cột `received`, `channel`, `pattern` và `message`.

Để nghe thay đổi của key, gõ `__keyspace@0__:*` vào Patterns. Redis chỉ gửi các sự kiện này khi `notify-keyspace-events` được đặt; Kemable báo khi nó đang trống và đưa sẵn lệnh (`CONFIG SET notify-keyspace-events KEA`).

## RabbitMQ

- **Exchanges**: `exchange:routing key`, ví dụ `amq.topic:orders.#`. Kemable gắn một queue riêng mà broker xoá khi bạn dừng, nên bạn xem bản sao của message mà không lấy mất của ai.
- **Take from queues**: đọc từ queue bạn chỉ định và acknowledge từng message, nên queue không còn giữ chúng nữa. Kemable báo điều này trước khi bắt đầu.

Lưới có các cột `exchange`, `routing_key`, `body`, `properties` và `redelivered`.

## Firebase Realtime Database

Gõ **Paths** (`/chats, /presence`). Mỗi thay đổi bên dưới là một dòng với `path`, `event` (`put` hoặc `patch`) và `data`; xoá thì `data` là NULL. Giá trị lúc bắt đầu nghe không thành dòng: chỉ những gì thay đổi sau đó.
