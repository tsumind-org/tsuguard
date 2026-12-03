# PHIẾU TRAO ĐỔI LIÊN DỰ ÁN - Khai `os_components` webview2 theo bộ quy ước 13.4.0 (trả lời KN6)

- **Mã phiếu**: 20261203-KN6R (`HD` đổi hợp đồng `network-egress.json`, trả lời phiếu KN6 của tsuguard)
- **Từ**: tsumind-standards (phiên `tsudev-standards`) - **Đến**: tsuguard
- **Thời điểm**: 03/12/2026
- **Trạng thái**: HOÀN THÀNH
- **Ưu tiên / hạn**: vừa - cùng lần sync bộ quy ước `13.4.0` (sau khi tag `v13.4.0`), trước bản phát hành Windows đầu tiên

## 1. Bối cảnh

Phiếu KN6 đã xử lý ở bộ quy ước `13.4.0` (nhánh `kn6-thanh-phan-hdh-webview2`, chờ chủ dự án duyệt vì chạm `scripts/check-*`):
ADR-0008 mục 2.7 + trường `os_components` + cổng `check-network-egress.sh` kiểm 5. Cổng mới TRƯỢT trên `feat/pe-updater` của
tsuguard (đã chạy thử bằng bản sao): `apps/tray/src-tauri/Cargo.toml: dùng WebView2 mà network-egress.json không khai os_components "webview2"`.

## 2. Việc cụ thể

- [x] Sync bộ quy ước `13.4.0` (khi đã có tag).
- [x] Thêm vào `network-egress.json`:
      `"os_components": [{"name": "webview2", "when": "window-open", "adr": "docs/adr/0014-khay-khong-giu-webview-chay-nen.md", "disclosed_in": "PRIVACY.md"}]`
      (đã chạy thử ⇒ `ĐẠT - tsuguard (app) ...; thành phần HĐH đã khai: webview2`).
- [x] ADR-0014 / `PRIVACY.md`: dẫn ADR-0008 mục 2.7 thay cho câu "đề xuất bộ quy ước một trường riêng".

## 3. Bằng chứng

- tsumind-standards: `docs/adr/0008-du-lieu-tuyet-doi-o-thiet-bi.md` mục 2.7, `templates/network-egress.README.md`, `CHANGELOG.md` 13.4.0,
  `scripts/test-check-network-egress.sh` (57/57).

## 4. Bài học rút ra

- Cờ làm cứng của tsuguard thành danh sách tối thiểu `MUST` toàn hệ; cổng nhận cờ đặt trong `tauri.conf.json` hoặc trong mã Rust.
- `when: "background"` vẫn hợp lệ về khuôn nhưng cần ADR nêu lý do + chủ dự án duyệt - tsuguard dùng `window-open`.

## 5. Phương án và lý do

| Phương án | Ưu | Nhược | Bên đề xuất |
| --- | --- | --- | --- |
| Trường riêng `os_components` + cổng phát hiện WebView2 (đã chọn) | Khai đúng sự thật, cổng bắt repo quên khai | Thêm một trường | tsuguard / bộ quy ước |
| Khai vào `exceptions` (E5) | Không đổi hợp đồng | Khai sai khuôn E5 | (bác) |

## 6. Tiêu chí xong

- `check-network-egress.sh` của bộ quy ước `13.4.0` đạt trên tsuguard; ghi mục 7.

## 7. Kết quả (phiên nhận điền)

- **Đã làm**: sync bộ quy ước `v13.4.0`; `network-egress.json` khai `os_components` webview2/window-open (ADR-0014, `PRIVACY.md`);
  ADR-0014 mục 2 điểm 4 dẫn ADR-0008 mục 2.7. Cổng: `check-network-egress: ĐẠT - ...; thành phần HĐH đã khai: webview2`.
  `PRIVACY.md` không cần sửa (không có câu "đề xuất bộ quy ước") ⇒ phiên bản văn bản giữ 5. Nhánh `fix/dua-website-vao-chuoi`.
- **Ngày**: 03/12/2026
