# PHIẾU TRAO ĐỔI LIÊN DỰ ÁN - Cổng chặn phát hành: cài theo người dùng vào `TsuMIND` + cập nhật một chạm (bộ quy ước 13.70.0)

- **Mã phiếu**: HD-0072
- **Từ**: `tsumind-org/tsumind-standards` (phiên điều phối, KN-0049) - **Đến**: `tsumind-org/tsuguard`
- **Thời điểm**: 22:30 09/12/2026
- **Trạng thái**: ĐANG XỬ LÝ (14/12/2026 - Phase PB: PB1-PB5 xong; PB6 job `nang-latest` ⇒ P7; PB7 còn ảnh Windows)
- **Ưu tiên / hạn**: chặn phát hành - trước bản phát hành kế tiếp; `check-standards.sh` 5e TRƯỢT từ 23/12/2026
- **AKB**: LES-20261209-1912-9adf (lotus-share)

## 1. Bối cảnh

Chỉ đạo chủ dự án 09/12/2026: mọi phần mềm/app/công cụ của hệ TsuMIND có bản mới ⇒ bản đã cài hiện yêu cầu cập nhật, bấm là thiết bị tự tải
và tự cài đúng bản cho hệ điều hành/kiến trúc; cài/lưu/cập nhật ở chỗ thống nhất `TsuMIND`. Bộ quy ước `13.70.0` (KN-0049) đưa vào
`APP_INTEGRITY.md` v2.6.0 mục 0.1, 2.7, 8.1 và `INSTALL_LOCATIONS.md` v1.2.0 mục 1 luật 5, mục 3, mục 7; thêm cổng **chặn phát hành**
`.standards/scripts/check-install-update.sh`.

## 2. Việc / đề xuất cụ thể

- [ ] Đồng bộ bộ quy ước lên `13.70.0` (`./scripts/sync-standards.sh`).
- [ ] Sửa cho tới khi `.standards/scripts/check-install-update.sh` thoát 0. Kết quả quét bản sao trên máy 09/12/2026:
  - app-integrity.json: "silent_update": true mà thiếu "update_gate.silent_test" (test 6 ca, APP_INTEGRITY.md mục 2.7)
  - apps/tray/src-tauri/tauri.conf.json: bundle.targets có all (gồm msi) - gói MSI của Tauri cài theo máy; chỉ dùng "nsis" cho Windows
  - apps/tray/src-tauri/tauri.conf.json: bundle.windows.nsis.startMenuFolder = None - phải "TsuMIND" (lối tắt ...\Programs\TsuMIND\)
- [ ] Workflow phát hành chạy `.standards/scripts/check-install-update.sh` TRƯỚC bước tạo Release/đẩy cửa hàng (`APP_INTEGRITY.md` 8.1).
- [ ] `app-integrity.json` khai `update_gate.silent_test` trỏ test 6 ca cập nhật một chạm (`APP_INTEGRITY.md` 2.7), hoặc
      `silent_update: {"na": "<lý do>"}` khi mọi kênh chỉ cho mở cửa hàng/in lệnh.
- [ ] Rà phần cổng không đọc được (Velopack, MSIX, Flutter tự đóng gói, .NET): cài theo người dùng, dữ liệu `%APPDATA%\TsuMIND\<Sp>`,
      luồng cập nhật không mở trình duyệt/không trình cài có giao diện/chọn gói đúng kiến trúc; đổi chỗ đã phát hành ⇒ bước chép
      `INSTALL_LOCATIONS.md` mục 6 + test nâng cấp.

## 3. Bằng chứng

- Lệnh tái hiện: `~/projects/tsudev-standards/tsudev-standards/scripts/check-install-update.sh --root <repo>` (bản 13.70.0).
- Phiếu gốc: `tsumind-standards` `logs/handover/20261209_KN-0049_cap-nhat-mot-cham-va-thu-muc-tsumind-toan-he.md` (bảng toàn hệ mục 7).

## 4. Bài học rút ra

- Chuẩn `MUST` mà cổng chỉ "LƯU Ý" ⇒ repo trôi khỏi chuẩn nhiều tuần không ai biết; luật chạm mọi người dùng cần cổng ở workflow phát hành.
- Inno `{autopf}` chỉ là theo người dùng khi `PrivilegesRequired=lowest` VÀ không có `PrivilegesRequiredOverridesAllowed`; Tauri bỏ trống
  `bundle.targets` = `all` = có cả MSI cài theo máy.

## 6. Tiêu chí xong

- `check-install-update.sh` thoát 0 trên `main`; workflow phát hành gọi cổng; `check-standards.sh` 5e không còn LƯU Ý về cổng cài đặt.

## 7. Kết quả (phiên nhận điền)

- **Đã làm**:
- **Ngày**:
- **Ghi chú cho phiên gửi**:
- 14/12/2026 - tsuguard (rà phiếu cũ): Phase PB trong `docs/PLAN.md`: PB1-PB5 xong (PR #55, #57, #60, #61), PB7 mục Website xong (PR #69). Còn ảnh Windows PB7 (👤 màn hình, đổi DPI cần đăng xuất) ⇒ đóng cùng lúc khi PB7 xong.
