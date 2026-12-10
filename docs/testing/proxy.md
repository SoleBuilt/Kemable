# Kiểm thử thủ công: kết nối qua HTTP proxy

Kemable đi qua proxy mà biến môi trường `ALL_PROXY` hoặc `HTTPS_PROXY` chỉ ra, trừ những host có trong `NO_PROXY` và chính máy này (`docs/decisions/0035-proxies.md`). Proxy chỉ chuyển tiếp byte (`CONNECT`), nên TLS vẫn do Kemable kiểm như khi nối thẳng.

**Cách ghi kết quả:** đánh dấu `[x]` khi đúng. Khi sai, ghi ngay dưới dòng đó: đã làm gì, thấy gì, mong đợi gì.

## 0. Chuẩn bị

Cần một HTTP proxy kiểu `CONNECT` và cách cho nó "mất mạng" (từ chối kết nối mới, cắt kết nối đang mở) rồi "có mạng lại".

- **Qua Vitro (bản có proxy cho mỗi phiên):** mở Kemable bằng Vitro. Vitro tự đặt `HTTPS_PROXY`, `HTTP_PROXY`, `ALL_PROXY` (dạng `http://vitro:<token>@127.0.0.1:<port>`) và `NO_PROXY=localhost,127.0.0.1,::1` cho app, và bật, tắt hay làm chậm mạng của riêng phiên đó.
- **Tự chạy một proxy:** chạy bất kỳ HTTP proxy nào hỗ trợ `CONNECT` trên máy, rồi đặt biến và mở Kemable từ cùng một terminal (biến chỉ có tác dụng với tiến trình mở từ đây):
  ```
  set HTTPS_PROXY=http://127.0.0.1:<cổng>
  set NO_PROXY=localhost,127.0.0.1
  "D:\Apps\kemable\kemable-windows.exe"
  ```
  (PowerShell: `$env:HTTPS_PROXY = "http://127.0.0.1:<cổng>"`.) Kemable đã mở sẵn thì đóng hẳn trước, vì lần mở thứ hai chỉ đưa cửa sổ cũ lên.

Nhật ký của proxy (nếu có) cho biết mỗi `CONNECT` tới đâu và proxy trả lời gì; dùng nó để xem kết nối nào đi qua proxy.

## 1. Kết nối qua proxy

- [ ] Mở kết nối Supabase (pooler `aws-0-...pooler.supabase.com`, cổng 5432) với Encryption **Prefer**, chạy `select 1;`.
  **Đúng:** chạy được; proxy ghi `CONNECT aws-0-...pooler.supabase.com:5432` (một lần thử khi mở, rồi một lần cho mỗi kết nối).
- [ ] Sửa kết nối sang **Require**, rồi **Verify full** (Verify full cần file CA của Supabase: dán URL có `?sslmode=verify-full&sslrootcert=<đường dẫn file CA>`). Kết nối lại.
  **Đúng:** cả hai chạy được như khi không có proxy. Verify full không có file CA thì báo lỗi chứng chỉ, như khi không có proxy.
- [ ] Mở tab Live (Ctrl+Alt+L), LISTEN `orders`; ở tab query chạy `NOTIFY orders, 'qua proxy';`.
  **Đúng:** tab Live nhận được.
- [ ] Chọn **Realtime**, nghe một bảng có trong publication `supabase_realtime`, đổi một dòng.
  **Đúng:** nhận được sự kiện; proxy ghi `CONNECT <ref>.supabase.co:443`.
- [ ] Chạy `select pg_sleep(30);` rồi bấm **Stop**.
  **Đúng:** dừng ngay (lệnh huỷ cũng đi qua proxy).
- [ ] Redis (Upstash, TLS), RabbitMQ (CloudAMQP, `amqps`), SQL Server qua mạng (nếu có): mở và chạy một lệnh.
  **Đúng:** chạy được qua proxy. RabbitMQ `amqps` giờ đi được qua proxy và qua SSH tunnel.
- [ ] D1 và Firebase: mở và chạy một câu.
  **Đúng:** chạy được; hai engine này đi qua proxy bằng thư viện HTTP của chúng.
- [ ] Kết nối có SSH tunnel (nếu có bastion): mở.
  **Đúng:** proxy ghi `CONNECT <bastion>:22`; database đi qua tunnel như trước.

## 2. Proxy từ chối hoặc mất

- [ ] Cho proxy "mất mạng". Trong Kemable chạy `select 1;`.
  **Đúng:** báo mất kết nối ("The connection was lost") hoặc không kết nối được ("Could not connect"), như khi rớt mạng thật; không có thông báo nào nói về proxy ngoài phần chi tiết.
- [ ] Cho proxy "có mạng lại", chạy lại `select 1;`.
  **Đúng:** chạy được, không phải mở lại kết nối.
- [ ] Đang nghe Realtime hoặc LISTEN thì cho proxy "mất mạng".
  **Đúng:** tab Live dừng với lỗi mất kết nối; các dòng đã nhận vẫn còn. Có mạng lại rồi Listen lại thì nghe được.
- [ ] Đặt `HTTPS_PROXY` tới một cổng không có gì (`http://127.0.0.1:1`), mở lại Kemable, mở kết nối Supabase.
  **Đúng:** "Could not connect", chi tiết nêu `the proxy 127.0.0.1:1`.
- [ ] Với một proxy đòi đăng nhập: đặt `HTTPS_PROXY` không kèm login, mở kết nối.
  **Đúng:** không kết nối được, chi tiết nói proxy cần đăng nhập. Đặt `HTTPS_PROXY=http://<user>:<mật khẩu>@127.0.0.1:<cổng>` thì kết nối được; mật khẩu của proxy không hiện ở đâu.

## 3. Những gì không đi qua proxy

- [ ] Với `NO_PROXY=localhost,127.0.0.1`, mở `Local PG` (localhost).
  **Đúng:** kết nối được; proxy không ghi gì cho kết nối này. Bỏ `NO_PROXY` đi, localhost vẫn không qua proxy.
- [ ] `NO_PROXY=.supabase.com` rồi mở Supabase pooler.
  **Đúng:** nối thẳng, proxy không ghi gì.
- [ ] Đặt `ALL_PROXY=socks5://127.0.0.1:1080`, mở kết nối Supabase.
  **Đúng:** báo cấu hình không hợp lệ, nói proxy socks5 không được hỗ trợ; không lặng lẽ nối thẳng.
- [ ] Không đặt biến proxy nào, mở Kemable.
  **Đúng:** mọi thứ chạy như trước.
