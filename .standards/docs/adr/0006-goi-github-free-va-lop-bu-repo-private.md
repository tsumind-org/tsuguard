# ADR-0006: Org `tsumind-org` giữ gói GitHub Free; repo Private dùng lớp bù thay ruleset / secret scanning / CodeQL của GitHub

- **Trạng thái**: ĐÃ CHẤP NHẬN - 02/12/2026, phiên điều phối chọn theo ủy quyền của chủ dự án ("agent tự chọn phương án tối ưu cho
  các việc còn chờ quyết"); phiên tsuguard đề xuất cùng phương án độc lập (phiếu GI1 mục 2.4, tsuguard ADR-0010 mục 3.1-3.2). Bộ quy ước `v11.4.0`
- **Ngày**: 02/12/2026
- **Sửa bởi** [ADR-0046](0046-han-che-tiep-can-ma-nguon-va-giay-phep-agpl.md) mục 2.4 (23/12/2026): giấy phép CodeQL không cho dùng với repo Private
- **Liên quan**: `SECURITY_BASELINE.md` 12.1-12.4, `GIT_WORKFLOW.md`, ADR-0003, phiếu `20261202-GI1`

## 1. Bối cảnh

Org `tsumind-org` ở gói Free. Với repo **Private**: API ruleset/branch protection trả 403, secret scanning + push protection trả 422,
CodeQL default setup không bật được. Các phiếu/ADR trước viết "bật ruleset + secret scanning" ngầm hiểu repo Public.

## 2. Phương án đã xét

| Phương án | Chi phí | Bù được gì | Kết luận |
| --- | --- | --- | --- |
| A. Lên GitHub Team | 4 USD/người/tháng | ruleset + branch protection cho Private | KHÔNG đủ: secret scanning/push protection/CodeQL cho Private vẫn là add-on trả phí riêng (Secret Protection, Code Security) |
| B. Team + Secret Protection + Code Security | cao, tính theo người commit | đủ mọi lớp | quá tay với quy mô một chủ dự án + agent |
| C. **Giữ Free + lớp bù trong repo, Public khi sẵn sàng** | 0 | xem mục 3 | **CHỌN** |

## 3. Quyết định

1. Giữ Free. Repo mặc định **Public** khi không có lý do giữ kín (Public có ruleset, secret scanning, push protection, CodeQL miễn phí).
2. Repo Private (đang hoàn thiện, có dữ liệu nhạy cảm, hoặc theo ADR riêng như tsuguard ADR-0010) `MUST` có lớp bù:
   - CI: `gitleaks` (binary ghim sha256, không dùng `gitleaks-action` đòi license) trên mọi PR + push `main`; Semgrep CE và
     công cụ của ngôn ngữ (clippy, `cargo audit`, `npm audit`...). `MUST NOT` chạy CodeQL: giấy phép chỉ cho mã OSI trên GitHub.com (ADR-0046 mục 2.4).
   - Máy: hook pre-commit gitleaks + hook Zero Secret Exposure (đã có toàn máy).
   - Thay ruleset: `main` chỉ đổi qua PR do agent tạo (ADR-0002), cổng `check-standards.sh` + CI phải xanh trước khi gộp; chủ dự án
     duyệt tệp nhạy cảm (ADR-0005). Thiếu cưỡng chế phía server ⇒ ghi rủi ro "force-push/push thẳng main không bị chặn" vào ADR của repo.
3. Chuyển Public: theo ADR của repo (vd. tsuguard sau XK3 + P-1b). Khi Public, bật ngay ruleset + secret scanning + push protection +
   CodeQL default setup (lưu ý: repo đã có workflow CodeQL thì KHÔNG bật default setup).
4. Xem lại quyết định khi: có cộng tác viên ngoài, có dữ liệu người dùng production trong repo Private, hoặc GitHub đổi hạn mức gói Free.

## 4. Hệ quả

- Không tốn chi phí; các lớp bù đã có sẵn ở hầu hết repo (gitleaks CI, cổng kiểm).
- Rủi ro còn lại: push thẳng/force-push lên `main` của repo Private không bị server chặn - bù bằng quy trình + giám sát lịch sử.
