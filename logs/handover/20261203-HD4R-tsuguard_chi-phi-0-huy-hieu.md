# PHIẾU TRAO ĐỔI LIÊN DỰ ÁN - HD4R: Kế hoạch huy hiệu theo nguyên tắc chi phí 0 (C4, C9, C10, C11) cho `tsumind-org/tsuguard`

- **Mã phiếu**: 20261203-HD4R-tsuguard (`HD` - phiếu con của `20261203-HD4`, chủ dự án 03/12/2026)
- **Từ**: `tsumind-org/tsumind-standards` (phiên `tsudev-standards`) - **Đến**: `tsumind-org/tsuguard` (`~/projects/tsuguard`)
- **Thời điểm**: 03/12/2026
- **Trạng thái**: ĐANG XỬ LÝ (chỉ còn mục 5 - chờ 13.5.0 phát hành)
- **Ưu tiên / hạn**: vừa - gộp vào cùng đợt với phiếu `HH1-tsuguard` (hạn 10/12/2026)
- **Chuẩn**: bộ quy ước `13.5.0` - `docs/CERTIFICATION.md` v1.1.0, ADR-0012 mục 2.8 (trước khi phát hành đọc trên nhánh `hd4-xd4-chi-phi-0-nhan-dien`)

## 1. Bối cảnh

Chủ dự án (03/12/2026): "Mục tiêu của mọi dự án là xây dựng và phát triển với chi phí 0 đồng." C4 Microsoft Store chỉ khi không tốn phí;
C9 xác minh tên miền `tsumind.com` cho cả hệ, ưu tiên sản phẩm hiện ra khi người dùng tìm kiếm; C10 nhãn hiệu, C11 quyền tác giả không cần.

## 2. Việc cần làm (chỉ repo này)

- [x] 1. Mục `## Kế hoạch huy hiệu` trong `docs/PLAN.md` (lập theo phiếu HH1): dòng **C10, C11** ghi
      `không áp dụng: có phí (nguyên tắc chi phí 0)`; chương trình có phí khác cũng vậy - KHÔNG hỏi lại chủ dự án (`CERTIFICATION.md` mục 1 điểm 5).
      Cổng `check-standards.sh` 5i (từ `13.5.0`) nhắc khi C10/C11 khác `không áp dụng`.
- [x] 2. App Windows: **C4** trạng thái `chưa (chỉ đường miễn phí)` - một tài khoản Partner Center chung cả hệ (👤), hồ sơ
      `docs/certification/microsoft-store.md`; **C6** chỉ SignPath Foundation (`CERTIFICATION.md` mục 2.1). Không phải app Windows ⇒ bỏ qua.
- [x] 3. Có website sản phẩm: đạt `CERTIFICATION.md` mục 2.2 điểm 2 - `sitemap.xml`, `robots.txt` có `Sitemap:` URL tuyệt đối, `<title>`/
      `meta description`/`og:*` đúng tên sản phẩm, `canonical`, JSON-LD `SoftwareApplication` (`offers` giá `0`). KHÔNG tự thêm bản ghi DNS hay
      thẻ xác minh Search Console (phiên điều phối xác minh Domain `tsumind.com` một lần). Website ra mắt/đổi URL ⇒ phiếu `WEB` như thường lệ.
- [ ] 5. Sync bộ quy ước `13.5.0` khi đã phát hành.

## 4. Bài học rút ra

- Lọc danh mục huy hiệu theo nguyên tắc nền (chi phí 0, thứ tự nền tảng) ngay trong bộ quy ước để agent không hỏi lại cùng một câu ở từng repo.
- Xác minh công cụ tìm kiếm ở mức tên miền gốc rẻ hơn từng tên miền con và tránh mỗi repo tự thêm DNS.

## 6. Tiêu chí xong

Kế hoạch huy hiệu khớp mục 2; website (nếu có) đạt mục 2.2 điểm 2; mục 7 điền; nhắn phiên `tsudev-standards`.

## 7. Kết quả (phiên nhận điền)

- **Đã làm** (nhánh `feat/pw-website`, PR #18):
  1. `docs/PLAN.md` "Kế hoạch huy hiệu": C10, C11 = `không áp dụng: có phí (nguyên tắc chi phí 0)`.
  2. App Windows: C4 = `chưa (chỉ đường miễn phí)`, tài khoản Partner Center chung cả hệ (👤), hồ sơ `docs/certification/microsoft-store.md`
     sau P7; C6 chỉ SignPath Foundation (chặn bởi XK3 + repo phải Public).
  3. Website `website/` (chưa deploy): `sitemap.xml`, `robots.txt` có `Sitemap: https://guard.tsumind.com/sitemap.xml`, title/description/
     `og:*` đúng "Tsu Guard", `canonical`, JSON-LD `SoftwareApplication` có `offers` giá `"0"` - `check-dist` nay chặn nếu thiếu.
     Không thêm DNS/thẻ xác minh Search Console. Phiếu `WEB` gửi khi website ra mắt (deploy chờ XK3).
  5. CHƯA: bộ quy ước mới nhất là `v13.3.0` (đã sync ở PR #17); sync `13.5.0` khi phát hành.
- **Ngày**: 03/12/2026
