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
| `scan_exclude` | Mẫu glob đường dẫn bỏ qua thêm (ghi lý do trong PR) |

Cổng không bắt được URL ghép chuỗi/mã nhị phân - giữ test chế độ máy bay và đo proxy trước phát hành.
