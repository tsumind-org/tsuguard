# ADR-0051: Website các sản phẩm được dùng chung một giao diện

- **Trạng thái**: Chấp nhận (24/12/2026)
- **Người quyết định**: chủ dự án (trả lời trực tiếp ở phiên điều phối 24/12/2026)
- **Thay**: [ADR-0033](0033-mau-duoc-trung-chuan-app-chung.md) mục 2 điểm 2 (cặp `layout` + `motif` không trùng, khác kiểu hero và khối tính năng)
- **Bổ sung**: `DESIGN_SYSTEM.md` v5.4.0 mục 1.2; `PRODUCT_POLICY.md` v8.1.0 mục 5.1; `tokens/web-default.json`; `scripts/check-products.mjs`

## 1. Bối cảnh

ADR-0033 đã cho trùng màu nhưng vẫn buộc mỗi website một bố cục. Luật này khiến mỗi sản phẩm mới phải thiết kế lại trang giới thiệu, trong khi
nội dung cần có của các trang gần như nhau. Chủ dự án muốn giao diện thống nhất, đồng bộ và làm nhanh hơn.

## 2. Quyết định

1. Bố cục, kiểu hero, khối tính năng, hoạ tiết, bo góc, phông của website **được trùng** giữa các sản phẩm.
2. Hệ có một **giao diện website chung** ở `tokens/web-default.json`. Sản phẩm không khai thì dùng nó; muốn khác thì khai riêng từng trường trong
   `tokens/products/<id>.json`.
3. **Giữ nguyên** các kiểm tra: tương phản WCAG, màu chính cách `danger`, `chroma` tối thiểu, bộ logo và tên sản phẩm. Logo và tên của chính sản phẩm
   `MUST` có ở thanh đầu, vì người dùng không còn phân biệt được bằng bố cục.
4. Website đang chạy **không phải làm lại**.

## 3. Giá trị mặc định

`trinh-dien`, `mem`, `quang-sang`, Be Vietnam Pro, JetBrains Mono (agent chọn): bố cục hai cột cho xem ảnh sản phẩm ngay màn đầu, hợp đa số app; phông
thiết kế cho tiếng Việt và trùng phông thân bài nên không phải tải thêm. Đổi mặc định = sửa một tệp, website không khai riêng nhận ở lần đồng bộ kế.

## 4. Hệ quả

- Sao chép mã giao diện giữa các website là hợp lệ; rủi ro mới là để sót tên, logo, liên kết hay siêu dữ liệu của sản phẩm kia
  (`PRODUCT_POLICY.md` mục 5.1 điểm 3).
- Các tệp `tokens/products/*.json` hiện có giữ nguyên giá trị, `tokens/products.css` không đổi, nên không website nào đổi giao diện khi đồng bộ.
- Repo con đọc thẳng `tokens/products/<id>.json` `MUST` chịu được việc thiếu năm trường tuỳ chọn: gộp với `tokens/web-default.json`, hoặc dùng
  `tokens/products.css` đã gộp sẵn.
