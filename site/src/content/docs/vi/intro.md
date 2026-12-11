---
description: "Kemable là gì, mở được những gì, và bắt đầu từ đâu."
---

Kemable là một database client nhanh và nhẹ cho Windows. Một cửa sổ mở được PostgreSQL, SQL Server, SQLite, Redis, Cloudflare D1, Firebase, RabbitMQ, Neon và Supabase. Kemable miễn phí và mã nguồn mở.

Việc nặng chạy trong lõi Rust của Kemable, không chạy trên cửa sổ: đọc dòng, sắp xếp, lọc. Cửa sổ chỉ vẽ những gì đang hiện trên màn hình, nên kết quả hai triệu dòng cuộn mượt như kết quả mười dòng.

## Làm được gì

- **Chạy SQL** và xem kết quả của từng câu trong tab riêng, kèm thời gian và số dòng ([Chạy truy vấn](/docs/vi/queries)).
- **Duyệt bảng** từng trang, sắp xếp và lọc ngay trên server, chép câu SELECT ra đúng trang đang xem ([Kết quả, sắp xếp và lọc](/docs/vi/results)).
- **Sửa dữ liệu** ngay trên lưới, đọc đúng các câu lệnh trước khi chạy, lưu tất cả trong một transaction ([Sửa dữ liệu](/docs/vi/editing)).
- **Làm việc với đối tượng** từ cây: cấu trúc, DDL, đổi tên, export, import và sinh dữ liệu thử ([Cây đối tượng](/docs/vi/objects)).
- **Xem thay đổi đến từng lúc** trong tab Live: PostgreSQL `LISTEN`, Redis pub/sub, Supabase Realtime, RabbitMQ và Firebase ([Tab Live](/docs/vi/live)).
- **Tới server nội bộ** qua SSH tunnel hoặc HTTP proxy ([SSH tunnel và proxy](/docs/vi/network)).

## Bắt đầu từ đâu

1. [Cài Kemable](/docs/vi/install).
2. [Kết nối tới database](/docs/vi/connect), hoặc nhấn **Ctrl+K** rồi chọn **Open an in-memory database** để thử ngay mà không cần cài gì thêm.
3. Gõ một câu truy vấn và nhấn **Ctrl+Enter**.

Mọi thứ trong cửa sổ đều có phím tắt. Nhấn **Ctrl+K** bất cứ lúc nào để tìm lệnh, kết nối đã lưu hay file mở gần đây; [Phím tắt](/docs/vi/shortcuts) liệt kê phần còn lại.

## Dữ liệu vẫn là của bạn

Kemable không có server riêng và không cần tài khoản. Câu truy vấn và dữ liệu chỉ đi giữa máy bạn và database của bạn. Mật khẩu nằm trong Windows Credential Manager. Khi cài từ GitHub, yêu cầu duy nhất Kemable tự gửi là hỏi có bản mới không, và bạn có thể tắt nó ([Cài đặt và dữ liệu](/docs/vi/settings)). Trang [Security](/security) có chi tiết.

> Hiện Kemable chạy trên Windows 10 và 11. macOS và Linux sẽ có sau, mỗi hệ một giao diện riêng trên cùng một lõi.
