# Kiểm thử thủ công: gói Microsoft Store (MSIX)

Kemable lên Microsoft Store dưới dạng gói MSIX (`docs/decisions/0036-microsoft-store.md`). Cùng một file exe với bản cài từ GitHub, nhưng khi chạy từ gói của Store thì app giữ dữ liệu trong `%USERPROFILE%\.kemable` và không tự cập nhật: Store cập nhật nó.

**Cách ghi kết quả:** đánh dấu `[x]` khi đúng. Khi sai, ghi ngay dưới dòng đó: đã làm gì, thấy gì, mong đợi gì.

## 0. Chuẩn bị

- Cần Windows SDK (có `makeappx.exe`): `winget install Microsoft.WindowsSDK.10.0.26100` nếu chưa có.
- Tạo gói: trong `ui/windows` chạy `pnpm msix`. Gói nằm ở `target/msix/Kemable_<version>.0_x64.msix`, thư mục đã xếp sẵn ở `target/msix/stage`.
- Gói chưa ký (Store sẽ ký khi duyệt), nên không cài bằng double-click được. Để thử trên máy:
  1. Bật **Settings › System › For developers › Developer Mode**.
  2. Mở PowerShell trong thư mục gốc của repo, chạy `Add-AppxPackage -Register target\msix\stage\AppxManifest.xml`.
  3. Gỡ sau khi thử: `Get-AppxPackage SoleBuilt.KemableSoleBuilt | Remove-AppxPackage`.

## 1. Cài và mở

- [ ] Mở Start menu, tìm **Kemable**, mở.
  **Đúng:** Start menu ghi tên **Kemable** (không có "(SoleBuilt)"); app mở như bản cài thường; không có cảnh báo SmartScreen; icon trong Start menu và taskbar là icon của Kemable.
- [ ] Mở thêm lần nữa từ Start menu.
  **Đúng:** cửa sổ đang mở được đưa lên, không mở cửa sổ thứ hai.

## 2. Thư mục dữ liệu

- [ ] Mở **Settings › Data**.
  **Đúng:** ghi "In your Windows profile" và đường dẫn `C:\Users\<tên>\.kemable`.
- [ ] Lưu một kết nối (Ctrl+N, Save this connection), chạy vài câu, rồi bấm **Open** ở Settings › Data.
  **Đúng:** Explorer mở đúng thư mục `.kemable`, thấy `connections.json`, `history.db`, `ui.json`. `connections.json` không có mật khẩu.
- [ ] Đóng app, mở lại.
  **Đúng:** kết nối đã lưu, lịch sử và các tab vẫn còn; mật khẩu không bị hỏi lại.
- [ ] Kết nối qua SSH tunnel, bấm **Trust this key**.
  **Đúng:** file `known_hosts` nằm trong `.kemable`.

## 3. Cập nhật

- [ ] Mở **Settings › Updates**.
  **Đúng:** chỉ có dòng **New versions** ghi "You have Kemable <version>. The Microsoft Store installs new versions, as it does for its other apps." với nút **What's new**; không có nút **Check now**, không có ô tick kiểm tra lúc mở.
- [ ] Bấm **What's new**.
  **Đúng:** trình duyệt mở `https://kemable.ducht.info.vn/changelog`, thấy ghi chú của phiên bản đang dùng (khi trang web đã deploy).
- [ ] Mở app vài lần, kể cả khi trên GitHub đã có bản mới hơn.
  **Đúng:** không bao giờ hiện hộp thoại "Kemable … is available".
- [ ] Thử cập nhật khi app đang mở (Windows 11 24H2 trở lên): tăng `version` trong `ui/windows/src-tauri/tauri.conf.json` (ví dụ 0.1.0 → 0.1.1, **không commit**), chạy `pnpm msix`, mở app, đang chạy một câu lệnh dài thì chạy `Add-AppxPackage target\msix\Kemable_0.1.1.0_x64.msix -ForceApplicationShutdown` (gói chưa ký nên lệnh này cần gói đã ký; nếu báo lỗi chữ ký thì bỏ qua bước này, chờ thử với bản Store thật).
  **Đúng:** app không bị đóng; câu lệnh chạy xong bình thường. Đóng app rồi mở lại: Settings › About ghi phiên bản mới; kết nối, lịch sử và các tab vẫn còn.
- [ ] Với bản thật trên Store: khi Store có bản mới, để app mở và bấm **Update** trong Microsoft Store › Library.
  **Đúng (Windows 11 24H2 trở lên):** app không bị đóng; bản mới có hiệu lực lần mở sau. **Đúng (Windows cũ hơn):** app có thể bị đóng; mở lại thì các tab query vẫn còn đủ chữ đã gõ, dữ liệu trong `.kemable` vẫn còn.

## 4. About

- [ ] Ở **Settings › About**, bấm **License**, rồi mở các ghi chú bên thứ ba.
  **Đúng:** Notepad mở `LICENSE.txt` và `THIRD-PARTY-NOTICES.md` trong thư mục của gói. Dòng bản quyền ghi "Copyright (C) 2026 SoleBuilt."

## 5. Gỡ cài đặt

- [ ] Gỡ ở **Windows Settings › Apps › Installed apps** (hoặc lệnh `Remove-AppxPackage` ở trên).
  **Đúng:** thư mục `%LOCALAPPDATA%\Packages\SoleBuilt.KemableSoleBuilt_vv226n5pnhj8m` biến mất; thư mục `%USERPROFILE%\.kemable` **vẫn còn** (xoá tay nếu muốn). Mật khẩu vẫn còn trong Credential Manager (tên kết thúc bằng `.Kemable`).
- [ ] Cài lại gói, mở app.
  **Đúng:** kết nối, lịch sử và các tab cũ hiện lại (đọc từ `.kemable`).

## 6. Gửi lên Store

1. Partner Center › Kemable (SoleBuilt) › tạo submission mới.
2. **Packages**: kéo file `.msix` vào. Store đọc identity, phiên bản và kiến trúc từ gói; nếu báo sai tên hoặc publisher thì `ui/windows/msix/AppxManifest.xml` chưa khớp **Product identity**. Nếu Store báo tên "Kemable" chưa được giữ chỗ (tên hiện trên Start menu), đổi `DisplayName` của `uap:VisualElements` về `Kemable (SoleBuilt)` rồi đóng gói lại.
   Mỗi lần gửi bản mới, `version` trong `tauri.conf.json` phải cao hơn lần trước; số thứ tư của gói luôn là `0`.
3. **Restricted capabilities**: Store hỏi lý do dùng `runFullTrust`. Ghi: "Kemable is a desktop database client (Win32, built with Tauri). It runs as the user to connect to the databases and SSH servers the user enters, and to keep passwords in Windows Credential Manager."
4. Điền phần Store listing (mô tả, ảnh chụp màn hình), Pricing (Free), Age ratings. Ô **What's new in this version**: dán nội dung file `target/msix/whats-new-<version>.txt` mà `pnpm msix` vừa ghi (lấy từ `docs/releases/<version>.md`; bỏ dòng nói về cập nhật qua GitHub nếu có, vì bản Store do Store cập nhật). Ô **Search terms** (tối đa 7): `database client`, `SQL client`, `SQL editor`, `PostgreSQL`, `SQL Server`, `Redis GUI`, `SQLite`. Rồi gửi.
5. Sau khi được duyệt và lên Store, website mới nên deploy với `STORE_ID` đã đặt trong `site/src/links.ts`.
