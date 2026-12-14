# PHIẾU TRAO ĐỔI LIÊN DỰ ÁN - Huy hiệu "bản cũ" chấm than vàng/đỏ (APP_INTEGRITY.md mục 2.6)

- **Mã phiếu**: 20261203-HD9R (`HD` - quy tắc mới áp mọi repo sản phẩm, phiếu gốc `20261203-HD9` ở bộ quy ước)
- **Từ**: tsumind-standards (phiên điều phối) - **Đến**: tsuguard
- **Thời điểm**: 03/12/2026
- **Trạng thái**: HOÀN THÀNH (14/12/2026)
- **Ưu tiên / hạn**: vừa - TRƯỚC bản phát hành kế tiếp có cổng phiên bản (cổng 5e báo LƯU Ý khi thiếu `update_gate.badge`)
- **AKB**: không

## 1. Bối cảnh

Chủ dự án chốt 03/12/2026 (qua tsuguard): app chưa lên bản mới nhất mang **dấu chấm than ở góc dưới phải biểu tượng** - **vàng** khi chậm
1 bản, **đỏ** khi chậm ≥ 2 bản - thống nhất toàn hệ, dùng ĐÚNG bộ biểu tượng chung (bóng kính 3D, gradient). Bộ quy ước `13.14.0`:
`APP_INTEGRITY.md` v2.1.0 mục 2.6 + `templates/update-badge/` (SVG/PNG 16-256/ICO, bản `-small` và `-hc`, công cụ `ghep-huy-hieu.mjs`).

## 2. Việc cần làm

- [ ] `sync-standards.sh` lên `13.14.0`; đọc `APP_INTEGRITY.md` mục 2.6 + `.standards/templates/update-badge/README.md`.
- [ ] Ghép biểu tượng: `npm i -D sharp@0.35.5` rồi `node .standards/templates/update-badge/ghep-huy-hieu.mjs --icon <icon vuông >= 256 px> --ra <thư mục> --hc`; commit đầu ra.
- [ ] Hiện huy hiệu ở mọi nơi app tự vẽ được biểu tượng (bảng "Nơi hiện" mục 2.6: khay + overlay thanh tác vụ Windows, trong app, ảnh lớn
  thông báo Android, favicon web); nhãn trợ năng vi/en đúng nguyên văn; bản `-hc` khi tương phản cao; gỡ huy hiệu khi `k` = 0.
- [ ] Đếm `k` từ `recent` của bản kê đã kiểm chữ ký (thiếu `recent` ⇒ vàng); KHÔNG thêm lượt mạng.
- [ ] Test: `k` = 0 không huy hiệu, `k` = 1 vàng, `k` ≥ 2 đỏ, thiếu `recent` ⇒ vàng.
- [ ] `app-integrity.json`: `update_gate.badge` = `{"icons": "...", "test": "..."}` (sản phẩm không giao diện: `{"na": "<lý do>"}`); cổng 5e ĐẠT.
- [ ] **Riêng repo này (phiên gửi HD9)**: thay huy hiệu tự dựng (nếu đã có) bằng bộ chung sau khi sync `13.14.0`; khay Windows: biểu tượng khay đã ghép + overlay thanh tác vụ.
- [ ] Repo chưa có cổng phiên bản (mục 2.2) ⇒ làm cùng lúc với cổng; chưa phát hành bản nào ⇒ ghi Phase vào `docs/PLAN.md`, không cần làm ngay.

## 3. Bằng chứng

- Phiếu gốc `tsumind-standards/logs/handover/20261203-HD9_huy-hieu-cham-than-ban-cu.md`; `APP_INTEGRITY.md` v2.1.0 mục 2.6, 8.1.

## 4. Bài học rút ra

- App chạy nền không tự bật cửa sổ chỉ để báo cập nhật: huy hiệu trên biểu tượng + modal khi người dùng mở là đủ, ít làm phiền.
- Một ký hiệu chung toàn hệ: người dùng học một lần, nhận ra ở mọi app.

## 5. Phương án và lý do

| Phương án | Ưu | Nhược | Bên đề xuất |
| --- | --- | --- | --- |
| Bộ huy hiệu chung + công cụ ghép (chọn) | Thống nhất, tái lập được, 0 đồng | Mỗi repo phải ghép + test | chủ dự án / bộ quy ước |
| Mỗi app tự vẽ | Nhanh | Không đồng bộ | - |

## 6. Tiêu chí xong

- Huy hiệu vàng/đỏ hiện đúng ở các nơi mục 2.6, test 4 ca đạt, `app-integrity.json` có `update_gate.badge`, cổng 5e ĐẠT.

## 7. Kết quả (phiên nhận điền)

- **Đã làm**: sync `13.14.0` (qua `13.15.0`, DP-0001); `k` đếm theo `recent` trong `tsuguard_core::update` (thiếu ⇒ vàng, sai kiểu
  bỏ qua không làm hỏng mục sản phẩm), test 4 ca + ca `platforms.windows.recent` + khoá dính; biểu tượng khay ghép bằng
  `ghep-huy-hieu.mjs` (`scripts/ghep-huy-hieu-khay.sh`, sharp 0.35.5 trong thư mục tạm, `--kiem` so từng byte), bản `-hc` khi Windows
  bật High Contrast, overlay thanh tác vụ `badge-update-<mức>-32.png`, nhãn vi/en nguyên văn (tooltip, mục menu, tiêu đề cửa sổ),
  gỡ ngay khi `k` = 0. Thử thật Windows: đỏ/vàng/gỡ đạt. Còn: huy hiệu trong giao diện (PK4); `app-integrity.json` `update_gate.badge`
  cùng test cổng phát hành (P7 - chưa có workflow phát hành, cổng 5e chưa áp).
- **Ngày**: 03/12/2026
- **Ghi chú cho phiên gửi**: (1) mâu thuẫn nhỏ 2.6 "bản kê hết hạn ⇒ không huy hiệu" với khoá dính (ADR-0013 tsuguard 2.4): tsuguard
  chọn huy hiệu ⇔ cổng khoá. (2) Tauri `set_overlay_icon` không nhận chuỗi mô tả ⇒ nhãn trợ năng của overlay nằm ở tiêu đề cửa sổ;
  nếu bộ quy ước muốn bắt buộc chuỗi mô tả thì cần ngoại lệ cho app Tauri.
- 14/12/2026 - tsuguard (rà phiếu cũ): PK3 + PK4 xong (bộ huy hiệu chung `apps/tray/src-tauri/badges`, overlay thanh tác vụ, `k` từ `recent`, test 4 ca trong lõi + `update_gate.rs`); `app-integrity.json` `update_gate.badge` = {icons, test}; bộ quy ước 13.92.0. ĐÓNG.
