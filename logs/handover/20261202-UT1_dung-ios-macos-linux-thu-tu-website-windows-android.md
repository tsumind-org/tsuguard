# PHIẾU - UT1: thứ tự nền tảng TUYỆT ĐỐI Website → Windows → Android; DỪNG ngay iOS/macOS/Linux

- **Mã phiếu**: 20261202-UT1 - **Từ**: phiên điều phối `tsudev-standards` - **Đến**: phiên của repo `tsuguard`
- **Trạng thái**: HOÀN THÀNH (03/12/2026) - **Mức**: CAO (chủ dự án yêu cầu trực tiếp 02/12/2026, áp NGAY) - **Chuẩn**: bộ quy ước `v12.0.0`,
  `docs/adr/0009-thu-tu-nen-tang-website-windows-android.md`, `LANGUAGE_SELECTION.md` v4.0.0 mục 5.3, `PRODUCT_POLICY.md` v5.0.0 mục 2

## 1. Yêu cầu chủ dự án (nguyên ý)

Mọi dự án `MUST` có website giới thiệu riêng (chuyên nghiệp, hiện đại, gọn gàng/tối giản, không trùng giao diện/tính năng với dự án khác).
Chỉ Windows ⇒ website + phần mềm Windows hoàn thiện (tệp cài `.exe` + lệnh cài qua terminal). Windows + Android ⇒ website + Windows TRƯỚC,
rồi Android. Có cả iOS/macOS/Linux ⇒ website + Windows → Android; **iOS/macOS/Linux tạm dừng, hỏi chủ dự án để ấn định thời gian**, rồi
ghi vào kế hoạch để nhắc. **Mọi dự án đang có định hướng/kế hoạch macOS/iOS phải dừng NGAY** (tiết kiệm thời gian, tốc độ build).
Riêng **Lotus Share** làm song song Linux.

## 2. Đo trên máy (02/12/2026, chỉ đọc)

| Mục | Kết quả |
| --- | --- |
| Workflow dựng macOS/iOS | không thấy |
| Workflow đóng gói Linux | không thấy |
| Workflow phát hành | không thấy |
| Thư mục nền tảng | không thấy |

## 3. Việc phải làm

- [ ] **NGAY**: gỡ hoặc tắt mọi job macOS/iOS (`runs-on: macos-*`, `xcodebuild`, `flutter build ios|ipa|macos`, notarize).
  Workflow là tệp nhạy cảm ⇒ PR riêng, chủ dự án duyệt. KHÔNG xoá Release/gói đã phát hành.
- [ ] Linux: tắt job đóng gói (`.deb`/`.rpm`/AppImage/Flatpak) (đo: không thấy); job test/lint chạy trên runner Linux mặc định GIỮ (không phải nền tảng).
- [ ] Bản kê phiên bản (nếu sản phẩm đã có bản ở nền tảng dừng): đặt `paused: true` cho nền tảng đó (`APP_INTEGRITY.md` 2.1.1) để người
  dùng hiện có không bị khoá. Lỗi bảo mật mức cao ở bản đã phát hành ⇒ báo chủ dự án, không tự dựng lại pipeline.
- [ ] Website: khối nền tảng ghi đúng "Có trên Windows" / "Android: sắp có" / "Linux, macOS, iOS: tạm dừng phát triển";
  tệp `.exe` + lệnh `winget install --id <id> -e` / `scoop install tsumind/<app>` có nút sao chép; bố cục tối giản, không trùng sản phẩm khác.
- [ ] `docs/ARCHITECTURE.md` mục "Nền tảng": Website → Windows → Android + ngày đạt cổng Windows (ADR-0009 2.3); nền tảng dừng ghi
  "chờ chủ dự án ấn định". `docs/PLAN.md`: Phase Windows trước Android; bỏ/hoãn Phase iOS/macOS/Linux.
- [ ] KHÔNG tự chọn ngày cho iOS/macOS/Linux. Khi Windows + Android đạt cổng (hoặc có lý do người dùng thật) ⇒ hỏi chủ dự án
  (`AskUserQuestion`), có ngày ⇒ thêm Phase `⏰ <ngày>` vào PLAN + dòng `Lịch nền tảng (ADR-0009): <nền tảng> từ DD/MM/YYYY` vào
  ARCHITECTURE + nhắn phiên điều phối để ghi ADR-0009 mục 4.
- [ ] Đồng bộ bộ quy ước `v12.0.0` (`./scripts/sync-standards.sh --ref v12.0.0`); cổng `check-standards.sh` 5g đạt.
- [ ] Điền mục Kết quả, nhắn phiên điều phối (`ListAgents` → `SendMessage`).

## Kết quả (phiên repo điền)

- 02/12/2026: không có job macOS/iOS, đóng gói Linux, workflow phát hành, bản kê phiên bản ⇒ không gì phải tắt/`paused`.
- `docs/ARCHITECTURE.md` mục 6 viết lại: Website → Windows (`.exe` + winget/Scoop); Linux, macOS "tạm dừng - chờ chủ dự án ấn
  định"; Android không áp dụng (sản phẩm máy tính). Mục 7 (website): khối nền tảng theo đúng câu chữ phiếu. `AGENTS.md` B.1, `docs/PLAN.md` P7
  (macOS/APT/RPM/Homebrew `[⏸]`).
- Điểm cần phiên điều phối xác nhận: CLI/daemon/hook chạy TRONG WSL được coi là một phần bản Windows (dự án người dùng Windows
  nằm trong WSL - đúng máy này), không phải "nền tảng Linux" ⇒ vẫn làm tiếp. Khay Linux (P4a) giữ mã, không phát hành.
- Kênh phân phối bản WSL: ADR-0011 (thành mẫu chung ADR-0009 mục 2.4.1).
- 03/12/2026: sync thẳng `v12.1.0`; `check-standards.sh` đạt (5g đạt, 5 lưu ý cũ).
