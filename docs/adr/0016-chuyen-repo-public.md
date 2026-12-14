# ADR-0016: Chuyển repo `tsumind-org/tsuguard` sang Public trước khi XK3 đóng

- **Trạng thái**: ĐÃ CHẤP NHẬN
- **Ngày**: 14/12/2026
- **Người quyết định**: chủ dự án (tự chạy lệnh đổi visibility 14/12/2026)
- **Thay**: mục "MUST NOT chuyển Public tới khi XK3 đóng" của ADR-0010 / `AGENTS.md` B.0. Các cấm khác của ADR-0010 (khoá ký, build phát hành trên máy) GIỮ.

## 1. Bối cảnh

Repo Private gói Free: GitHub Actions bị chặn do thanh toán/hạn mức, không có secret scanning, CodeQL, ruleset. Repo Public dùng miễn phí cả các tính năng này (mục tiêu 0 đồng).

## 2. Quyết định

Chuyển Public. Kiểm trước: `gitleaks git` toàn lịch sử (118 commit) 0 phát hiện; không email/đường dẫn người dùng thật (chỉ `C:\Users\a\...` giả trong test).

## 3. Đã bật sau khi chuyển (14/12/2026)

- Secret scanning + push protection: bật. (Mẫu không theo nhà cung cấp + kiểm hiệu lực cần gói trả phí ⇒ không bật.)
- CodeQL default setup (bộ `extended`): bật. Báo lỗ hổng riêng (private vulnerability reporting): bật.
- Ruleset `main-protection` (chặn xoá/force-push, PR 1 duyệt, 7 check bắt buộc, không bypass): chủ dự án tạo 14/12/2026 (id 29462651) - hook chặn agent ghi ruleset (ADR-0014 bộ quy ước 2.3).

## 4. Hệ quả

- Tích cực: CI miễn phí, lớp quét của GitHub, mở đường OpenSSF Scorecard/Best Practices (C1, C2), SignPath (C6).
- Tiêu cực: `docs/INCIDENT-RUNBOOK.md` và ghi chép sự cố công khai (không chứa bí mật). XK3 chưa đóng ⇒ token máy cũ có quyền ghi vẫn là rủi ro; giảm nhẹ bằng ruleset + xoay token XK3.
