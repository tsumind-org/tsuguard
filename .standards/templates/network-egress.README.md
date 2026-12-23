# `network-egress.json` - khai đường mạng của sản phẩm (ADR-0008)

Chép `network-egress.json` vào gốc repo sản phẩm, sửa theo sản phẩm, chạy `./.standards/scripts/check-network-egress.sh`.

| Trường | Ý nghĩa |
| --- | --- |
| `v` | Luôn `1` |
| `product` | Mã sản phẩm (trùng `app-integrity.json`) |
| `kind` | Tuỳ chọn: `app` (mặc định) hoặc `library` - thư viện/crate/gói dùng chung không có updater: `update_hosts` được để `[]` (khai đúng sự thật, không thêm `github.com` cho qua cổng) |
| `update_hosts` | E1 + E2: máy chủ bản kê phiên bản + nơi tải gói đã ký. Tên miền khớp cả miền con. `kind: app` bắt buộc khác rỗng |
| `store` | E3: `play`, `msstore` (ghi chú, cổng không dùng) |
| `local_network` | E4: `true` nếu có đồng bộ nội bộ `LOCAL_SYNC.md` (cho phép IP riêng, `.local`, quyền Wi-Fi Android) |
| `allow_open_in_browser` | Trang tĩnh người dùng tự bấm mở trong trình duyệt (website, chính sách, trang cửa hàng). Không kèm dữ liệu người dùng |
| `exceptions` | E5: `{ "adr": "docs/adr/<tệp>.md", "methods": ["HEAD"], "hosts": "user-provided" }` - ADR phải tồn tại và được chủ dự án duyệt |
| `signed_feed` | Chỉ sản phẩm có tên ở mục 4 ADR-0037 (chủ dự án duyệt): `{ "adr": "docs/adr/<tệp>.md", "hosts": ["<máy chủ phát>"], "purpose": "..." }` - app `GET` dữ liệu dùng chung có chữ ký. Máy chủ quản trị không khai ở đâu, chỉ được nhắc trong `admin/`. Tuỳ chọn `admin_egress`: đích máy chủ quản trị gọi ra (khoá Access...), chỉ áp cho mã trong `admin/` |
| `org_workspace` | Chỉ sản phẩm có tên ở mục 4 ADR-0044 (chủ dự án duyệt): `{ "adr": "docs/adr/<tệp>.md", "hosts": ["<máy chủ API>"], "purpose": "..." }` - app của tổ chức, tài khoản do tổ chức cấp. Tuỳ chọn `push_wake`: `{ "provider": "fcm", "purpose": "..." }`, chỉ mở `firebase_core`, `firebase_messaging` và máy chủ gửi FCM trong `server/`. Máy chủ API không khai ở danh sách khác |
| `os_components` | Thành phần HĐH tự mở kết nối mà mã sản phẩm không khởi tạo (ADR-0008 mục 2.7) - KHÔNG phải E1-E5, không khai vào `exceptions`. Mỗi mục: `{ "name": "webview2", "when": "window-open", "adr": "docs/adr/<tệp>.md", "disclosed_in": "PRIVACY.md" }`; `name` ∈ `webview2`/`android-webview`/`wkwebview`/`webkitgtk`, `when` ∈ `window-open` (WebView chỉ sống khi người dùng mở cửa sổ - nên dùng) / `background` (cần ADR nêu lý do + chủ dự án duyệt); `adr` + `disclosed_in` phải là tệp có thật. Cổng TRƯỢT nếu repo dùng WebView2 (Tauri, `wry`, `Microsoft.Web.WebView2`, `webview_windows`) mà không khai `webview2`, hoặc Tauri thiếu cờ `--disable-background-networking` |
| `update_clients` | Tuỳ chọn, chỉ để khai (cổng chưa kiểm - phiếu KN-0003): thành phần nào gọi E1/E2 và bằng đường nào - hữu ích khi app có khay/giao diện + CLI riêng. Mỗi mục: `{ "component": "tray", "how": "subprocess"/"direct", "source": "<tệp gọi>", "adr": "docs/adr/<tệp>.md", "measured_by": "<lệnh đo>" }`. Đo khi có tiến trình con: hai proxy (proxy môi trường `HTTPS_PROXY` cho app + con, proxy riêng cho WebView2) và đòi **≥ 1** CONNECT tới `update_hosts` (ngưỡng dưới, để CLI vắng mặt không "đạt" nhờ 0 yêu cầu) |
| `scan_exclude` | Mẫu glob đường dẫn bỏ qua thêm (ghi lý do trong PR) |

Cổng không bắt được URL ghép chuỗi/mã nhị phân - giữ test chế độ máy bay và đo proxy trước phát hành. Windows: proxy KHÔNG đủ - lấy
mẫu kết nối TCP theo tiến trình, kể cả tiến trình con WebView2 (ADR-0008 2.7 điểm 4, mẫu `scripts/do-mang.sh khay` repo tsuguard).
