# PHIẾU TRAO ĐỔI LIÊN DỰ ÁN - Logo/favicon/icon hiện trọn vẹn, sắc nét trên mọi hệ điều hành và thiết bị (con của HD-0137)

- **Mã phiếu**: HD-0162
- **Từ**: `tsumind-org/tsumind-standards` (phiên điều phối, 10/12/2026) - **Đến**: repo sản phẩm này
- **Thời điểm**: 21:30 10/12/2026
- **Trạng thái**: ĐANG XỬ LÝ (14/12/2026 - Phase PB: PB1-PB5 xong; PB6 job `nang-latest` ⇒ P7; PB7 còn ảnh Windows)
- **Ưu tiên / hạn**: cao - chủ dự án yêu cầu trực tiếp; làm ở lần phát hành kế hoặc trước khi đổi logo/website/icon
- **AKB**: không

## 1. Bối cảnh

Website `tramon.tsumind.com` hiện logo đầu trang bị cắt mất tai cú (dấu hiệu thu gọn cắt phóng vào mặt cú + CSS `border-radius: 22%`).
Chủ dự án yêu cầu 10/12/2026: mọi lập trình viên/agent phải chú ý bộ biểu tượng/logo/favicon để hình ảnh dự án hiện **hoàn chỉnh, sắc
nét trên mọi hệ điều hành và thiết bị**. Bộ quy ước `13.78.0` (phiếu gốc HD-0137): `BRAND_ASSETS.md` v4.10.0 **mục 15.2**,
`AGENT_PROTOCOL.md` mục 4.2 điểm 2a, cổng `.standards/scripts/check-logo-nen.py` mở rộng.

## 2. Việc cụ thể

- [ ] Đồng bộ bộ quy ước lên `13.78.0` (`./scripts/sync-standards.sh`).
- [ ] Rà dây chuyền sinh logo/icon: KHÔNG cắt vào hình ở bất kỳ cỡ nào (ô cắt `mark_box`/toạ độ vùng dấu hiệu phải chứa trọn đường
      bao + lề trong suốt); cỡ nhỏ dùng nguyên hình (mục 15.2 điểm 1).
- [ ] CSS/giao diện: bỏ `border-radius`, `clip-path`, `mask`, `object-fit: cover`, khung tròn, `rounded-*` trên logo nền trong suốt
      (mục 15.2 điểm 2).
- [ ] Icon có mặt nạ (PWA maskable, Android adaptive foreground/monochrome): đo hộp bao nội dung bằng máy, thu vừa vùng an toàn -
      maskable bán kính 40%, Android 66dp/108dp (mục 15.2 điểm 3).
- [ ] Đủ lớp mật độ điểm ảnh: `.ico` 16-256, favicon 16/32/96, apple-touch 180, PWA 192/512 + maskable, khay Windows 16-64, asset
      1x/2x/3x; thu nhỏ từ nguồn >= 512 px, nhân alpha trước khi thu (mục 15.2 điểm 4).
- [ ] CI: `python3 -I .standards/scripts/check-logo-nen.py <thư mục logo + icon maskable/adaptive> --css <thư mục giao diện>`
      (WebP/AVIF cần Pillow ghim bản). Ngoại lệ ⇒ `--bo-qua <glob>` kèm lý do trong tài liệu brand của repo.
- [ ] Nghiệm thu bằng **ảnh chụp thật**: đầu trang website 390 và 1280 px, Sáng/Tối; favicon trên tab; icon ứng dụng + khay trên hệ
      điều hành đang hỗ trợ (Windows, Android); ghi vào tiêu chí xong của Phase (mục 15.2 điểm 5).
- [ ] Logo/icon đổi ⇒ phiếu `WEB` cho repo website chính `tsumind-org/tsumind` để thẻ app ở `tsumind.com` lấy bản mới.

## 3. Bằng chứng

- Chạy thử cổng mới 10/12/2026: `tsutramon/assets/brand/mark-tsutramon.png` báo "chạm mép" (lề 2 px trên 512 - đúng tệp mất tai cú).
- `dist/` bộ TsuMIND ở repo bộ quy ước đạt; tệp gốc nguyên trạng/ô squircle bị báo (không phải logo giao diện - không quét).

## 4. Bài học rút ra

- "Dấu hiệu thu gọn" cắt từ logo trông ổn ở bản xem thử cỡ lớn nhưng mất đường bao đặc trưng; cổng so tệp sinh với nguồn không bắt
  được - cần quy tắc trọn hình + cổng chạm mép + ảnh chụp thật.
- Cổng không phân biệt "cắt sát" với "cắt vào hình rồi thêm lề" ⇒ ảnh chụp thật vẫn bắt buộc.

## 6. Tiêu chí xong

- `check-logo-nen.py` (kèm `--css`) đạt trong CI; ảnh chụp thật cho thấy logo/favicon/icon trọn vẹn, sắc nét; phiếu `WEB` đã gửi nếu
  logo đổi.

## 7. Kết quả (phiên nhận điền)

- **Đã làm**:
- **Ngày**:
- **Ghi chú cho phiên gửi**:
- 14/12/2026 - tsuguard (rà phiếu cũ): Phase PB trong `docs/PLAN.md`: PB1-PB5 xong (PR #55, #57, #60, #61), PB7 mục Website xong (PR #69). Còn ảnh Windows PB7 (👤 màn hình, đổi DPI cần đăng xuất) ⇒ đóng cùng lúc khi PB7 xong.
