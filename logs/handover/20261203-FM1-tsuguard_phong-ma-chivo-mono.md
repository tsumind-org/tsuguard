# PHIẾU TRAO ĐỔI LIÊN DỰ ÁN - FM1: phông mã `fontMono` = Chivo Mono cho `tsumind-org/tsuguard`

- **Mã phiếu**: 20261203-FM1-tsuguard (`HD` - đổi hợp đồng dùng chung: trường `fontMono` mới trong lớp bản sắc)
- **Từ**: `tsumind-org/tsumind-standards` (phiên `tsudev-standards`) - **Đến**: `tsumind-org/tsuguard` (`~/projects/tsuguard`)
- **Thời điểm**: 03/12/2026
- **Trạng thái**: HOÀN THÀNH (03/12/2026)
- **Ưu tiên / hạn**: thấp - làm cùng lần sync bộ quy ước `13.6.0` (sau khi chủ dự án duyệt PR phát hành)
- **Chuẩn**: bộ quy ước `13.6.0` - `docs/DESIGN_SYSTEM.md` v4.4.0 mục 4.1, `tokens/products/guard.json` (`"fontMono": "Chivo Mono"`)

## 1. Bối cảnh

Chủ dự án (03/12/2026): áp phông Chivo Mono (số 0 trơn) cho `tsumind.com` và website có phần mềm/tool/app phù hợp; mục tiêu vẫn là mỗi
website/dự án có nét riêng. Bộ quy ước thêm trường `fontMono` bắt buộc; `tokens/products.css` ghi đè `--font-mono` theo sản phẩm. Lớp
`guard` được chọn Chivo Mono (font tiêu đề hình học/grotesque hoặc màn đầu là lệnh/terminal). Bản sắc riêng vẫn do màu, bố cục, bo góc,
hoạ tiết, font tiêu đề quyết - không đổi.

## 2. Việc cần làm (chỉ repo này)

- [x] 1. Sync bộ quy ước `13.6.0` (`tokens/products.css` mới có `--font-mono` cho `guard`).
- [x] 2. đã tự host Chivo Mono - sau sync: `import products.css`, `data-product="guard"`, bỏ lệch `AGENTS.md` B.4, CSS riêng đổi tên phông thành `var(--font-mono)` (kết quả phiếu KN8).
- [x] 3. Tự host `chivo-mono-400-700-{latin,latin-ext,vietnamese}.woff2` + `OFL-ChivoMono.txt` (chép từ `~/projects/tsuguard/website/public/fonts/`);
      subset `vietnamese` `MUST` có (thiếu ⇒ vỡ dấu). Preload chỉ khi phông mã ở màn đầu. Không gọi Google Fonts lúc chạy.
- [x] 4. Kiểm: trang có lệnh cài hiển thị số 0 trơn, chữ có dấu trong khối mã đúng ("xử lý"); cổng axe/check-dist của repo xanh.
- [ ] 5. App desktop có vùng mã/terminal: theo cùng giá trị (`DESIGN_SYSTEM.md` mục 4.1 điểm cuối) - không bắt buộc nếu chỉ hiện phiên bản.

## 4. Bài học rút ra

- Phông mono của hero/terminal phải có subset vietnamese; phông hệ thống dự phòng vỡ dấu (KN8 Tsu Guard).
- Khai phông qua token (`var(--font-mono)`) để lần đổi sau chỉ sửa một tệp JSON ở bộ quy ước.

## 6. Tiêu chí xong

- Website dùng `var(--font-mono)` = Chivo Mono có subset vietnamese; repo đã sync `13.6.0`.

## 7. Kết quả (phiên nhận điền)

- **Đã làm**:
  - Mục 3: đã tự host từ khi dựng website (PR #18): `website/public/fonts/chivo-mono-400-700-{latin,latin-ext,vietnamese}.woff2` +
    `OFL-ChivoMono.txt`, `@font-face` ở `website/src/styles/fonts-mono.css` (chép nguyên từ website chính, đủ subset vietnamese). Không
    preload (terminal ở màn đầu nhưng phông thân chữ đã preload; giữ ngân sách). Không gọi Google Fonts.
  - Mục 4: chụp Playwright sáng/tối/360 px - chữ có dấu trong terminal đúng ("xử lý", "khoá"), check-dist 0, axe 6 trang × 2 chế độ 0,
    check-theme 0, CI job `website` xanh.
  - Mục 5: khay hiện chỉ có bảng cảnh báo, không vùng mã/terminal ⇒ không áp dụng lúc này.
  - Mục 1-2 (03/12/2026, nhánh `chore/sync-v13.8.0`): sync thẳng `13.8.0`; `Trang.astro` import `products.css` + `data-product="guard"`
    trên `<html>`; bỏ `--font-mono` tự khai ở `site.css` (lấy từ lớp `guard`); bỏ lệch `AGENTS.md` B.4. `check-dist` thêm: mọi trang có
    `data-product="guard"`, CSS dựng ra có khối `[data-product=guard]`, CSS riêng không tự khai `--font-mono` (thử âm: bỏ thuộc tính ở
    `404.html` ⇒ bắt lỗi). check-dist 0, axe 6 trang × 2 chế độ 0 (màu chính lớp `guard` đạt tương phản), check-theme 0.
- **Ngày**: 03/12/2026
