# ADR-0014: Khay không giữ WebView chạy nền; kết nối của WebView2 khi người dùng mở cửa sổ

- **Trạng thái**: ĐÃ CHẤP NHẬN
- **Ngày**: 03/12/2026
- **Người quyết định**: phiên `tsuguard` theo ủy quyền của chủ dự án (chốt hướng (d), commit 3a0b754), bám ADR-0008 bộ
  quy ước (dữ liệu tuyệt đối ở thiết bị, E1-E5) và `PRODUCT_POLICY.md` mục 7
- **Liên quan**: Phase PE (`docs/PLAN.md`), ADR-0013 (đường mạng duy nhất là `tsuguard update`), `network-egress.json`,
  `scripts/do-mang.sh khay`, THREAT_MODEL T-W1 + T-N1, `PRIVACY.md` v5

## 1. Bối cảnh

Đo mạng Phase PE (03/12/2026, `scripts/do-mang.sh khay`, proxy CHẶN cho cả Rust lẫn WebView2 qua `--proxy-server`):

- Mã Tsu Guard (Rust của khay + trang React) **0 yêu cầu** - CSP `connect-src` chỉ IPC Tauri, ACL không có http.
- Sau khi thêm cờ làm cứng WebView2 (`additionalBrowserArgs` trong `tauri.conf.json`: tắt mạng nền, cập nhật thành phần,
  SmartScreen, chẩn đoán Edge, dịch, gợi ý tối ưu...), **0 yêu cầu qua ngăn mạng Chromium**.
- Còn đúng **một kết nối TCP thẳng** do tiến trình CHÍNH `msedgewebview2.exe` (Evergreen WebView2 Runtime của Windows)
  mở tới địa chỉ Microsoft (`2603:1046:c01:…:443`), bỏ qua `--proxy-server` ⇒ nằm ngoài ngăn mạng Chromium, không cờ dòng
  lệnh nào tắt được, chưa xác định dịch vụ. Kết nối có mặt suốt thời gian WebView2 sống.

Khay cũ tạo cửa sổ (và WebView2) ngay khi khởi động rồi chỉ ẩn khi đóng ⇒ kết nối này tồn tại 24/7 trên mọi máy cài khay.
Đó là đường mạng nền không thuộc E1-E5.

## 2. Quyết định - hướng (d)

1. **Khay khởi động không có WebView.** `tauri.conf.json` giữ cấu hình cửa sổ `main` (CSP, cờ làm cứng) nhưng
   `"create": false`; `show_main` tạo `WebviewWindow` từ đúng cấu hình đó **chỉ khi người dùng bấm "Mở Tsu Guard"** (menu
   khay hoặc nhấp trái biểu tượng), hoặc khi khởi chạy với `--open` (lối tắt người dùng tự đặt, đo mạng pha mở).
2. **Đóng cửa sổ = huỷ cửa sổ** (không ẩn): WebView2 thoát hết tiến trình. `RunEvent::ExitRequested` không mã thoát bị chặn
   khi có biểu tượng khay ⇒ khay vẫn chạy; thoát thật chỉ qua "Thoát khay". Không có khay hệ thống (vd. WSLg) ⇒ mở cửa sổ
   ngay, đóng cửa sổ = thoát.
3. Thông báo vẫn do daemon phát (toast/notify, ADR-0003) - không cần WebView. Trang React chỉ chạy khi cửa sổ mở (bộ đếm làm
   mới dừng theo).
4. **Kết nối của WebView2 khi cửa sổ đang mở được công bố, không khai là E5**: đây không phải đường mạng của Tsu Guard (mã
   sản phẩm không khởi tạo, không chọn đích, không truyền dữ liệu nào), mà là hành vi của thành phần hệ điều hành chỉ tồn tại
   trong lúc người dùng tự mở cửa sổ. Khuôn E5 (ADR-0008 bộ quy ước mục 2.3: đích do người dùng nhập, chỉ HEAD/GET, tắt mặc
   định...) không mô tả được nó - khai vào `exceptions` sẽ là khai sai. Công bố ở `PRIVACY.md` mục 4 (v5),
   `docs/ARCHITECTURE.md`, THREAT_MODEL T-N1, và khai trong `network-egress.json` mục `os_components`
   (`webview2`, `window-open`) theo ADR-0008 bộ quy ước mục 2.7 (có từ v13.4.0 nhờ phiếu `20261203-KN6`; cổng egress kiểm).
5. **Cổng đo** `scripts/do-mang.sh khay` đo 2 pha mới, mỗi pha một lần chạy:
   - **nền** (khởi động thường): BẮT BUỘC 0 yêu cầu qua proxy, 0 kết nối TCP, 0 tiến trình WebView2;
   - **mở** (`--open`) rồi đóng bằng WM_CLOSE: 0 yêu cầu qua proxy; kết nối TCP thẳng của `msedgewebview2` chỉ ghi nhận
     (ngoại lệ này); kết nối của tiến trình khác ⇒ vi phạm; sau khi đóng WebView2 phải thoát (≤ 15 s), khay còn chạy, 10 s
     sau đó 0 kết nối.

Kết quả 03/12/2026 (bản dev Windows, mỗi pha 60 s): nền 0/0/0; mở: 6 tiến trình WebView2, 0 yêu cầu qua proxy, 1 kết nối
thẳng `2603:1046:c01:8d0::2:443`; đóng ⇒ WebView2 thoát trong < 1 s, khay còn chạy, 0 kết nối ⇒ **ĐẠT**.

## 3. Phương án bị bác

| Phương án | Vì sao bác |
| --- | --- |
| (a) Đặt chính sách WebView2/Edge của Windows (registry `HKLM/HKCU\Software\Policies\Microsoft\Edge\WebView2`...) để tắt chẩn đoán | Sửa chính sách TOÀN MÁY, ảnh hưởng mọi app khác dùng WebView2/Edge - vượt phạm vi một công cụ bảo mật cá nhân; chưa chắc tắt được (dịch vụ chưa xác định); cần quyền admin với HKLM |
| (b) Chỉ khai báo, giữ WebView chạy nền | Kết nối tồn tại 24/7 trên mọi máy - trái tinh thần "dữ liệu tuyệt đối ở thiết bị", người dùng không chọn |
| (c) Viết lại giao diện bằng widget gốc (không WebView) | Tốn công lớn (bảng cảnh báo, hộp thoại đồng ý, kiểm WCAG đã có với React), lợi ích thêm so với (d) chỉ ở lúc cửa sổ mở; để ngỏ nếu bộ quy ước sau này cấm hẳn WebView2 |

## 4. Hệ quả

- Khay chạy nền nhẹ hơn (không 6 tiến trình WebView2 thường trực, không giữ RAM của trang).
- Mở cửa sổ chậm hơn một chút (tạo WebView2 mới, ~1 s); trạng thái giao diện (bộ lọc, cuộn) không giữ qua lần đóng/mở.
- Người cần 0 kết nối tuyệt đối: dùng CLI `tsuguard` (không WebView) hoặc chỉ dùng thông báo + menu khay.
- Trước phát hành (P7): đo lại `do-mang.sh khay` trên máy sạch + chế độ máy bay thật; WebView2 Runtime đổi hành vi ⇒ cập
  nhật mục 2.

## 5. Kiểm chứng

- `scripts/tray-windows-dev.sh install && scripts/do-mang.sh khay 60` ⇒ `**ĐẠT**`, báo cáo `bao-cao.md` trong thư mục đo.
- `cd apps/tray/src-tauri && cargo clippy --all-targets -- -D warnings`.
