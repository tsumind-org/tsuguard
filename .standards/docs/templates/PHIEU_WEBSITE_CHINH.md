# PHIẾU WEBSITE CHÍNH - <Tên sản phẩm>: <dựng mới | ra mắt | cập nhật | ngừng>

<!-- Mẫu theo AGENT_PROTOCOL.md mục 7.2, mã WEB. Phiên SẢN PHẨM tạo tệp này ở logs/handover/ của repo website chính
     tsumind-org/tsumind (thư mục máy ~/projects/tsudev, đổi thành ~/projects/tsumind), tên
     YYYYMMDD_WEB-<NNNN>_<ten-san-pham>.md (mã cấp bằng `tsu-phieu moi WEB <ten-san-pham>`, ADR-0017), KHÔNG commit, KHÔNG sửa tệp nào khác của repo đó, rồi nhắn phiên website chính.
     Mọi số liệu phải khớp website sản phẩm và bản phát hành thật. Tiếng Việt có dấu (mục 6.4). Không bí mật/dữ liệu cá nhân. -->

- **Mã phiếu**: WEB-NNNN
- **Từ**: <repo sản phẩm> (phiên `<tên phiên>`) - **Đến**: `tsumind-org/tsumind`
- **Thời điểm**: HH:mm DD/MM/YYYY
- **Trạng thái**: MỞ | ĐANG XỬ LÝ | HOÀN THÀNH | KHÔNG LÀM
- **Sự kiện**: dựng mới | ra mắt | đổi thông tin | phát hành phiên bản | đổi trạng thái nền tảng | ngừng sản phẩm

## 1. Thông tin sản phẩm (nguồn: `NAMING_CONVENTION.md`, `PRODUCT_POLICY.md` mục 5.1)

| Trường | Giá trị |
| --- | --- |
| Tên hiển thị | |
| Tên đầy đủ tiếng Việt | |
| Câu mô tả ngắn (vi / en) | |
| Repo | `tsumind-org/<repo>` |
| Website sản phẩm | `https://<ten>.tsumind.com` - trạng thái: đang dựng / đã lên |
| Ảnh đại diện | `https://<ten>.tsumind.com/og-image.png` (1200×630) - đã có? |
| Biểu tượng + màu bản sắc | `tokens/products/<ten>` |
| Nhóm danh mục trên `/apps` | công cụ hệ thống / tệp / bảo mật / mạng / trò chơi / ... |

## 2. Nền tảng và tải về (ADR-0009)

| Nền tảng | Trạng thái hiển thị | Phiên bản + ngày | Kênh tải |
| --- | --- | --- | --- |
| Windows | Có trên Windows / sắp có | | `.exe` (link Release), `winget install <id>`, `scoop install <tên>` |
| Android | Sắp có / có | | Google Play / tệp ký |

Chỉ ghi nền tảng đang phát triển; KHÔNG thêm dòng Linux/macOS/iOS đã dừng (`PRODUCT_POLICY.md` 5.1 điểm 4a).

## 3. Việc cần làm trên `tsumind.com`

- [ ] <thêm thẻ sản phẩm vào `/apps` | đổi trạng thái | cập nhật phiên bản trong nhật ký | ...>

## 4. Ghi chú phát hành ngắn (nếu có phát hành)

<!-- 1-3 dòng người dùng hiểu được, khớp ghi chú phát hành của sản phẩm. -->

## 5. Bài học rút ra khi làm website sản phẩm

<!-- Mẹo/bẫy (CSP, ảnh, tốc độ, bố cục, SEO...) website chính hoặc sản phẩm khác nên biết. Không có thì ghi "không". -->

-

## 6. Kết quả (phiên website chính điền)

- **Đã đối chiếu với website sản phẩm**: có / lệch ở <...> (lệch ⇒ phiếu `XD` gửi lại phiên sản phẩm)
- **Đã cập nhật**: <URL trên tsumind.com> - commit/PR <...>
- **Ngày**:
