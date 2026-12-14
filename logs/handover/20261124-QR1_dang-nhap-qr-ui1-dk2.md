# PHIẾU YÊU CẦU QR1 + UI1 + DK2 - tsuguard

- **Mã phiếu**: 20261124-QR1 (bản sao cho repo) - **Từ**: điều phối `projects-71`, 24/11/2026 - **Trạng thái**: HOÀN THÀNH (14/12/2026)
- **Phiếu gốc** (đọc phần liên quan): `~/projects/logs/handover/20261124-QR1_dang-nhap-qr-giao-dien-thong-nhat-toan-he.md`,
  `20261124-UI1_bieu-tuong-kho-thay-toan-he.md`, `20261124-DK2_dang-ky-bct-tin-nhiem-mang-chong-lua-dao.md`.
- **Chuẩn**: tsudev-standards **v5.1.0** - `CROSS_DEVICE_LOGIN.md`, `AUTH_AND_ACCOUNT.md` 3.0/13.2/13.4,
  `DESIGN_SYSTEM.md` 1 (biểu tượng trên viên chỉ báo), `LANGUAGE_SELECTION.md` 5.1, `PROJECT_STRUCTURE.md` 3.1,
  `BRAND_ASSETS.md` 12.3.
- **Hạng / loại**: Chưa có mã

## Việc của repo này

1. Áp `AUTH_AND_ACCOUNT` 13.2/13.4, `CROSS_DEVICE_LOGIN`, `LANGUAGE_SELECTION` 5.1 (Rust trước) ngay khi dựng
2. **STD-SYNC** trong PR kế tiếp (không PR riêng): sync v5.1.0, bật cổng Clean Codebase (mã chết/phụ thuộc thừa) và
   ngân sách tốc độ; liên kết về tsudev.com kèm dấu hiệu TsuDEV + favicon đủ bộ.
3. Rà **UI1** cả Sáng/Tối: biểu tượng trên nền thật ở mọi trạng thái ≥ 3:1, thêm test chặn tái phát (nếu có giao diện).

Repo có phiên riêng ⇒ phiên đó làm; ghi kết quả một dòng dưới đây + dòng tương ứng ở phiếu gốc; `akb` theo chuẩn.

## Kết quả xử lý

- 24/11/2026 - projects-71: mở phiếu.
- 26/11/2026 - tsuguard-a6: Tsu Guard là **Hạng C - Ngoại tuyến** (không tài khoản, ARCHITECTURE mục 1) ⇒ QR login /
  AUTH 13.2/13.4 KHÔNG áp dụng (ghi lại nếu sau này thêm tài khoản). `LANGUAGE_SELECTION` 5.1: đã chọn Rust trước
  (ARCHITECTURE mục 2). STD-SYNC: đã sync v8.3.0 (mới hơn v5.1.0); cổng Clean Codebase Rust (`clippy -D warnings` +
  `cargo machete`) ghi vào ARCHITECTURE mục 4. UI1: chưa có giao diện ⇒ áp ở P4 (ứng dụng khay). Giữ MỞ đến P4.
- 14/12/2026 - tsuguard (rà phiếu cũ): QR/AUTH không áp dụng (Hạng C ngoại tuyến). UI1 đã có test chặn tái phát `apps/tray/e2e/tuong-phan-dieu-huong.spec.ts` (biểu tượng >= 3:1, chữ >= 4.5:1, Sáng + Tối). Bộ quy ước 13.92.0 (vượt v5.1.0). ĐÓNG.
