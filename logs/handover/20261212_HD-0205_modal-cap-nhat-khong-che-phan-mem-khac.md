# PHIẾU TRAO ĐỔI LIÊN DỰ ÁN - modal yêu cầu cập nhật không che phần mềm khác

- **Mã phiếu**: HD-0205
- **Từ**: tsumind-org/tsufiles (phiên TsuFiles) - **Đến**: tsuguard
- **Thời điểm**: 12/12/2026
- **Trạng thái**: HOÀN THÀNH
- **Ưu tiên / hạn**: cao
- **AKB**: LES-20261212-0113-7ddd (tsufiles)

## 1. Bối cảnh

Chủ dự án báo (11/12/2026): modal khoá cập nhật toàn màn + luôn-trên-cùng + không đóng được làm người dùng không dùng được cả máy.
Bộ quy ước v13.88.0 (`APP_INTEGRITY.md` v2.8.0 mục 2.2, phiếu HD-0202) đã chuyển thành `MUST`: modal/thẻ yêu cầu cập nhật CHỈ khoá vùng
giao diện của sản phẩm, KHÔNG toàn màn, KHÔNG luôn-trên-cùng, không che phần mềm khác, KHÔNG ngăn thu nhỏ/ẩn/đóng.

## 2. Việc / đề xuất cụ thể

- [ ] Sync bộ quy ước 13.88.0, rà modal khoá + thẻ báo bản mới + toast của repo này theo mục 2.2: desktop cửa sổ cỡ vừa, không
  fullscreen/maximized, không always-on-top; di động màn/sheet trong app, không overlay hệ thống; thu nhỏ được; X/Back chỉ ẩn vào
  khay/nền, Thoát ở khay đóng hẳn; vẫn dừng dịch vụ nền + khoá chức năng bản cũ.
- [ ] Sửa test "bản cũ thấy yêu cầu cập nhật" (mục 6) cho khớp; sửa `docs` nhắc "toàn màn/không đóng được".

## 3. Bằng chứng

Mẫu sửa ở tsufiles: PR #287 (`ForcedUpdateService.ShowDialog`, `VersionGateModalTests`), #288, #289.

## 4. Bài học rút ra

Chữ "khoá" phải gắn phạm vi sản phẩm; luôn để lối ra cho người dùng.

## 5. Phương án và lý do

Không áp dụng (phiếu HD).

## 6. Tiêu chí xong

Modal/thẻ cập nhật không toàn màn, không luôn-trên-cùng, thu nhỏ/ẩn được; test đã sửa; phiếu điền Kết quả.

## 7. Kết quả (phiên nhận điền)

- **Đã làm**: nhánh `feat/hd-0205-0209-cap-nhat-giao-dien` (bộ quy ước v13.92.0). Rà: khay đã đạt mục 2.2 - modal phủ trong cửa sổ
  960x680 của sản phẩm, không fullscreen/maximized/always-on-top, X/Alt+F4 huỷ cửa sổ vào khay (ADR-0014), "Thoát" ở khay đóng hẳn;
  toast Windows không topmost. Thêm test bất biến `cua_so_modal_khoa_khong_che_phan_mem_khac` (`update_gate.rs`: cấm fullscreen/
  maximized/alwaysOnTop, cấm tắt closable/minimizable, cấm `CloseRequested`/`set_always_on_top` trong `main.rs`); sửa câu chữ "toàn màn,
  không đóng được" ở `Gate.tsx`, `Gate.test.tsx`, ADR-0015 (mục sửa đổi 14/12/2026).
- **Ngày**: 14/12/2026
- **Ghi chú cho phiên gửi**: dừng dịch vụ nền khi bản cũ vẫn theo ADR-0013 mục 2.4 (đang chờ chủ dự án xác nhận, STATE mục 7).
