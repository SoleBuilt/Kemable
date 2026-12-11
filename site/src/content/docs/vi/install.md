---
description: "Yêu cầu, cài từ Microsoft Store hoặc GitHub, nơi Kemable giữ dữ liệu, cập nhật và gỡ cài đặt."
---

## Yêu cầu

| | |
|---|---|
| Windows | Windows 10 (bản 1809 trở lên) hoặc Windows 11, 64-bit |
| WebView2 | WebView2 Runtime, có sẵn trong Windows 11 và hầu hết máy Windows 10 |
| Quyền | Không cần quyền quản trị |

## Cài từ Microsoft Store

1. Mở [Kemable trên Microsoft Store](https://apps.microsoft.com/detail/9P243QCM9PZC?mode=direct) và chọn **Get** hoặc **Install**.
2. Mở **Kemable** từ Start menu.

Store cài Kemable cho tài khoản Windows của bạn và tự cập nhật nó. Đây là cách nên dùng.

## Hoặc cài từ GitHub

Mỗi bản phát hành trên GitHub cũng có trình cài đặt, cho máy không có Microsoft Store:

1. Tải nó từ [bản phát hành mới nhất](https://github.com/SoleBuilt/Kemable/releases/latest).
2. Chạy nó. Trình cài đặt hỏi cài **chỉ cho bạn** hay **cho mọi người dùng máy này** (lựa chọn này cài vào Program Files và cần quyền quản trị), rồi hỏi cài vào đâu. Nếu thiếu WebView2 Runtime, nó tự tải về.
3. Ở trang cuối, chọn mở Kemable và tạo shortcut ngoài desktop.

> Trình cài đặt trên GitHub chưa được ký bằng chứng thư code-signing, nên Windows SmartScreen có thể báo "Windows protected your PC". Nếu bạn tải nó từ trang phát hành của Kemable trên GitHub, chọn **More info**, rồi **Run anyway**. Bản trên Microsoft Store không có cảnh báo này.

## Kemable giữ dữ liệu ở đâu

Mọi thứ Kemable nhớ nằm trong một thư mục:

| File | Chứa gì |
|---|---|
| `connections.json` | Các kết nối đã lưu: engine, host, port, user, database, màu. Không bao giờ có mật khẩu. |
| `profiles.json` | Credential profile: tên và user, không có mật khẩu |
| `queries.json` | Các truy vấn đã lưu |
| `history.db` | Lịch sử truy vấn: 20.000 câu gần nhất |
| `ui.json`, `pages/` | Cài đặt, file gần đây, và các tab truy vấn của từng kết nối |
| `known_hosts` | Các SSH server bạn đã tin |

Thư mục nằm ở đâu tuỳ cách bạn cài:

- **Từ Microsoft Store**: thư mục tên `.kemable` trong profile Windows của bạn, `%USERPROFILE%\.kemable`.
- **Từ GitHub**: thư mục tên `data` cạnh `Kemable.exe`. Chép thư mục cài sang chỗ khác là mang theo mọi thứ. Nếu Kemable không ghi được vào đó (ví dụ một bản cài cũ trong Program Files), nó dùng `%APPDATA%\kemable.app`.

**Settings › Data** hiện thư mục này và mở nó. Mật khẩu, API token và passphrase của SSH không nằm trong đó: chúng ở trong Windows Credential Manager, gắn với tài khoản Windows của bạn.

Khi cài từ GitHub cho mọi người dùng, các người dùng trên máy dùng chung kết nối đã lưu và các tab, nhưng mật khẩu và SSH server đã tin vẫn là của riêng từng người.

## Cập nhật

**Từ Microsoft Store**, Store cài các bản mới, như với các app khác của nó. Kemable không tự hỏi gì. Trên Windows 11 24H2 trở lên, Store chờ bạn đóng Kemable rồi mới cập nhật, nên không bao giờ làm dừng một câu lệnh đang chạy; bản mới chạy từ lần mở sau.

**Từ GitHub**, mỗi lần mở Kemable hỏi GitHub một lần xem có bản mới hơn không. Yêu cầu này đọc một file và không gửi gì về bạn hay database của bạn. Khi có bản mới, một thông báo hiện ghi chú của bản đó, với ba lựa chọn:

- **Update** tải bản mới, kiểm tra chữ ký, đóng Kemable và cài đè tại chỗ. Kemable tự mở lại, với kết nối, tab và cài đặt như cũ. Nếu có file `.sql` chưa lưu hoặc tab Live đang nghe, Kemable liệt kê chúng trước và cho bạn **Back**.
- **Later** hỏi lại sau vài ngày.
- **Skip this version** không hỏi lại về bản này nữa.

Bản cập nhật không có chữ ký của Kemable bị từ chối và không có gì được cài. Tắt việc kiểm tra ở **Settings › Updates › Check for a new version when Kemable opens**; **Check now** hỏi bất cứ lúc nào.

## Gỡ cài đặt

Gỡ ở **Windows Settings › Apps › Installed apps › Kemable**.

- Bản cài từ Store giữ lại `%USERPROFILE%\.kemable`, nên cài lại là có lại mọi thứ. Muốn xoá hẳn thì tự xoá thư mục này.
- Bản cài từ GitHub giữ lại thư mục `data`, trừ khi bạn tick **Delete the application data**.

Dù cài cách nào, mật khẩu vẫn còn trong Credential Manager; bạn có thể tự xoá ở đó (tên của chúng kết thúc bằng `.Kemable`).
