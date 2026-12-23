# ADR-0045: Đường dẫn URL tiếng Anh thuật ngữ ngành, một bảng thuật ngữ giao diện

- **Trạng thái**: ĐÃ CHẤP NHẬN - chủ dự án chọn phương án A ngày 04/12/2026 (phiếu `HD-0019`); thực hiện 23/12/2026
- **Ngày**: 23/12/2026
- **Bổ sung**: `NAMING_CONVENTION.md` mục 20 (định danh kỹ thuật hiển thị ra ngoài). Không đổi ADR-0021: nội dung và nhãn vẫn chỉ tiếng Việt.

## 1. Bối cảnh

Đo `origin/HEAD` 23/12/2026: bảy website sản phẩm đặt tên trang mỗi nơi một kiểu. Quyền riêng tư là `/quyen-rieng-tu` hoặc `/privacy`; bảo mật là `/an-toan`, `/bao-mat`,
`/security`, có site mang cả ba. Nhãn nút cũng lẫn: 52 chuỗi "Huỷ" và 29 chuỗi "Hủy", 132 "Xoá" và 168 "Xóa".

## 2. Quyết định

1. Đường dẫn website sản phẩm dùng tiếng Anh theo bảng ở [`URL_AND_UI_TERMS.md`](../URL_AND_UI_TERMS.md) mục 2.
2. Đường dẫn cũ chuyển 301 vĩnh viễn, có test. Không tái dùng đường dẫn cũ cho nội dung khác.
3. Nhãn giao diện theo `templates/ui-terms.vi.json`. Chọn "Huỷ", "Xoá" vì `DESIGN_SYSTEM.md` và bộ quy ước đang dùng.
4. `https://tsumind.com/ung-ho` **giữ nguyên** (ADR-0038): bản app đã cài đang mở địa chỉ này. Website chính không thuộc đợt đổi này.
5. Mỗi repo đổi trong một PR riêng theo phiếu con rồi mới bật cổng `check-url-terms.py`. Cổng không chạy trong `check-standards.sh`, để repo chưa đổi không đỏ.

## 3. Hệ quả

- (+) Một khái niệm một địa chỉ trên mọi website; khớp tên trường của winget, cửa hàng và RFC 9116.
- (-) Mỗi website đổi gần hết trang và giữ 301 lâu dài. Thứ hạng tìm kiếm có thể dao động trong vài tuần đầu.

## 4. Phương án đã loại

- **B. Tiếng Việt bỏ dấu**: ít phải đổi hơn, nhưng trái `NAMING_CONVENTION.md` mục 20 và vẫn phải gỡ `/privacy`, `/terms`, `/security`.
- **C. Giữ nguyên, cấm thêm biến thể**: không đạt yêu cầu thống nhất.
