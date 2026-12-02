# PHIẾU - NB1R: dữ liệu tuyệt đối ở thiết bị - kiểm kê đường mạng, gỡ tài khoản/báo lỗi mạng, khai `network-egress.json`

- **Mã phiếu**: 20261202-NB1R - **Từ**: phiên điều phối `tsudev-standards` - **Đến**: phiên của repo `tsuguard`
- **Trạng thái**: HOÀN THÀNH phần kiểm kê + khai báo (03/12/2026); việc trước phát hành theo dõi ở Phase PE trong PLAN - **Mức**: CAO - **Chuẩn**: bộ quy ước `v12.0.0`, `docs/adr/0008-du-lieu-tuyet-doi-o-thiet-bi.md`,
  `PRODUCT_POLICY.md` v5.0.0 mục 7, `APP_INTEGRITY.md` v2.0.0, `SECURITY_BASELINE.md` 12.8
- **Hạn**: trước bản phát hành kế tiếp của repo (cổng `check-standards.sh` 5f đang LƯU Ý, sẽ TRƯỢT khi có `network-egress.json`)

## 1. Quyết định chủ dự án (02/12/2026, D-NB1)

"Tuyệt đối - chỉ kiểm phiên bản": KHÔNG có đường đưa dữ liệu/tài nguyên người dùng lên internet. Mạng chỉ dùng: E1 GET bản kê phiên bản
có chữ ký, E2 tải gói đã ký, E3 cơ chế cửa hàng, E4 mạng nội bộ (`LOCAL_SYNC.md`), E5 ngoại lệ chức năng chính có ADR repo + chủ dự án
duyệt. Bỏ tài khoản/đăng nhập, telemetry, báo lỗi qua mạng (thay bằng "Xuất báo lỗi ra tệp"), chứng thực gửi máy chủ, SDK bên thứ ba có
mạng, phông/CDN tải lúc chạy, cấu hình từ xa. Pro: cửa hàng hoặc mã kích hoạt ngoại tuyến `.tsulic`.

## 2. Đo trên máy (02/12/2026, cổng egress với tệp khai tạm chỉ có `tsumind.com`/`github.com`)

24 vị trí - `console.aws.amazon.com` ×2, `gitlab.com` ×1, `console.cloud.google.com` ×1, `portal.azure.com` ×1, `platform.openai.com` ×1, `console.anthropic.com` ×1, `dashboard.stripe.com` ×1, `api.slack.com` ×1

Số đo là điểm khởi đầu: có thể gồm liên kết tài liệu, không gian tên định dạng tệp (khai `neutral_hosts`), công cụ dựng (khai
`scan_exclude` + lý do). Mỗi vị trí còn lại là một đường mạng phải gỡ hoặc khai đúng E1-E5.

## 3. Việc phải làm

- [ ] Kiểm kê (ghi bảng vào mục Kết quả): mọi đường mạng (URL, client HTTP/WebSocket, SDK), tài khoản/đăng nhập, báo lỗi/telemetry,
  chứng thực app, phông/CDN, vị trí dữ liệu, `allowBackup`, quyền mạng Android.
- [ ] Lập Phase gỡ trong `docs/PLAN.md` (bản phát hành kế tiếp); sản phẩm đã có tài khoản trên máy chủ ⇒ thông báo trước + cho xuất + xoá
  theo Luật 91/2025/QH15, ghi nhật ký xoá (ADR-0008 mục 3); người đã mua Pro theo tài khoản ⇒ báo chủ dự án cấp `.tsulic`.
- [ ] Chép `.standards/templates/network-egress.json` ra gốc repo, khai đúng; `.standards/scripts/check-network-egress.sh` đạt.
- [ ] Test chế độ máy bay (đủ tính năng trừ kiểm cập nhật) + đo proxy trước phát hành: 0 yêu cầu ngoài E1-E5.
- [ ] Cần internet cho chức năng chính ⇒ ADR repo theo khuôn E5 (ADR-0008 mục 2.3) + chủ dự án duyệt, khai `exceptions`.
- [ ] `/privacy`: "không thu thập, không gửi dữ liệu người dùng; mạng chỉ để kiểm phiên bản/tải cập nhật".
- [ ] Điền mục Kết quả, nhắn phiên điều phối.

## Kết quả (phiên repo điền)

Kiểm kê 02/12/2026:

| Mục | Kết quả |
| --- | --- |
| Client HTTP/WebSocket, SDK mạng (Cargo, npm) | KHÔNG có (không `reqwest`/`ureq`/`hyper`/`axios`/plugin http/updater) |
| Tài khoản/đăng nhập, telemetry, báo lỗi qua mạng, chứng thực app | KHÔNG có |
| Phông/CDN lúc chạy, cấu hình từ xa | KHÔNG; CSP khay `connect-src ipc: http://ipc.localhost` |
| Mở trình duyệt | khay → `tauri-plugin-opener` tới trang thu hồi khoá trong `revoke.rs` (20 máy chủ cố định, chỉ https, chọn theo id) ⇒ `allow_open_in_browser` |
| Vị trí dữ liệu | chỉ trên máy (`~/.local/share/tsuguard`, `%LOCALAPPDATA%`), chỉ bản che + vân tay |
| Android (`allowBackup`, quyền mạng) | không áp dụng |
| Updater | chưa có; P7 chỉ E1/E2 (`update_hosts`: tsumind.com, github.com, objects.githubusercontent.com) |

24 vị trí đo được = URL trang thu hồi khoá (`revoke.rs`) + URL test; `scan_exclude`: `scripts/*` (công cụ dev: sync quy ước, dựng Git
test), `rules/*` (liên kết nguồn quy tắc gitleaks), `spikes/*`, `fuzz/*`, cấu hình Playwright.

- `network-egress.json` đã thêm. Cổng (bản v12 trên nhánh `nb1-ut1-v12`): còn 3 **dương tính giả** ở `crates/tsuguard-core/src/policy.rs:741,756`
  - URL test có userinfo `https://user:tok@GitHub.com/...`, `https://u:secret@host/...`: cổng lấy phần trước `:` làm tên máy chủ
  (`user`, `u`, `host`). Đề nghị cổng bỏ `userinfo@` trước khi lấy host. Không lách bằng `neutral_hosts`.
- 03/12/2026 sau sync `v12.1.0`: `check-network-egress.sh` ĐẠT (3 dương tính giả đã hết nhờ bản sửa 71d129b), cổng 5f đạt.
- Phase PE trong `docs/PLAN.md`: test máy bay + đo proxy trên Windows, `/privacy` (PW), updater chỉ E1/E2 (P7).
