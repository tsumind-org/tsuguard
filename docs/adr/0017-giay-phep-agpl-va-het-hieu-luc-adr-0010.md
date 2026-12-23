# ADR-0017: Giấy phép AGPL-3.0-only, gỡ GitHub khỏi bề mặt người dùng, ADR-0010 hết điều kiện chặn

- **Trạng thái**: ĐÃ CHẤP NHẬN - áp ADR-0046 và ADR-0047 của bộ quy ước (chủ dự án yêu cầu 23/12/2026, phiếu HD-0248, HD-0251)
- **Ngày**: 23/12/2026
- **Liên quan**: ADR-0010, ADR-0013, ADR-0015, ADR-0016

## 1. Giấy phép

Mã Tsu Guard chuyển từ MIT (khai trong `Cargo.toml`, chưa từng có tệp `LICENSE`) sang `AGPL-3.0-only`. Chưa có bản phát hành nào theo MIT.
Mã nguồn đã công khai trước ngày này vẫn dùng được theo MIT (`NOTICE`).

Đã kiểm trước khi đổi:

- **Tác giả**: lịch sử git chỉ có các tài khoản của chủ dự án và Dependabot, không có mã của người ngoài.
- **Phụ thuộc Rust**: `cargo deny` ở cả hai workspace chỉ nhận MIT, Apache-2.0, Unicode-3.0, Unlicense, Zlib, CC0-1.0, ISC, BSD-3-Clause; riêng khay có
  thêm 5 crate MPL-2.0 (`cssparser`, `cssparser-macros`, `dtoa-short`, `option-ext`, `selectors`), không crate nào ghi "Incompatible With
  Secondary Licenses". Tất cả tương thích AGPL-3.0. `tsubak` (Apache-2.0) cùng chủ sở hữu.
- **Bộ luật gitleaks** (MIT), phông chữ và mẫu thử `tsubak` giữ giấy phép riêng, ghi trong `NOTICE`.

## 2. Bề mặt người dùng

- Trang tải thủ công là `https://guard.tsumind.com/` (`DOWNLOAD_PAGE`). `url` GitHub trong bản kê bị bỏ qua, kể cả khi bản kê có chữ ký đúng.
- `github.com/tsumind-org/` ra khỏi danh sách trắng mở ngoài app. Trang thu hồi khoá của nhà cung cấp (có `github.com/settings/tokens`) giữ
  nguyên vì đó là chức năng của sản phẩm.
- Updater vẫn tải gói từ GitHub Releases (`DOWNLOAD_BASE`): đây là lớp máy, kiểm bằng khoá ghim (ADR-0013).
- Bỏ nút và modal ủng hộ. Khay chỉ còn tiếng Việt (ADR-0021 bộ quy ước), kiểu `Lang` bị gỡ.

## 3. ADR-0010

Phiếu XK3 đóng ngày 17/12/2026, đúng điều kiện hết cấm mà ADR-0010 mục 2 đã ghi. Từ nay được: deploy website và dựng bản phát hành **qua CI**
với secret Environment. ADR-0002 mục 3 đòi xong hai Phase P-1r và P-1b: phần xoay bí mật của P-1r đã nằm trong XK3. Trong P-1b,
việc tạo repo đã xong (ADR-0010, ADR-0016) nhưng việc đọc lại mã viết trên máy cũ CHƯA làm: vẫn nợ và phải xong trước bản phát hành đầu
(P7). Vẫn giữ: không dựng bản phát hành trên máy; khoá ký phát hành do chủ dự án tạo và nạp, agent không tạo và không xoay.
