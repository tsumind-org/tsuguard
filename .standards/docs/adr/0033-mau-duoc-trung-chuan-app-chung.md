# ADR-0033: Màu được trùng giữa các sản phẩm, một chuẩn giao diện cho mọi app

- **Trạng thái**: Chấp nhận (10/12/2026); mục 2 điểm 2 **bị thay** bởi [ADR-0051](0051-giao-dien-website-dung-chung.md) (24/12/2026)
- **Người quyết định**: chủ dự án (trả lời trực tiếp 10/12/2026, chọn qua hai tệp mẫu)
- **Thay**: luật cách màu giữa hai sản phẩm của [ADR-0016](0016-vong-tram-cho-lop-ban-sac.md) (mục 2 điểm 1-3, mục 5 phần hết chỗ). Giữ
  sàn độ bão hoà 0.04 và khoảng cách với `danger`.
- **Bổ sung**: `DESIGN_SYSTEM.md` v5.1.0 mục 1.2, 5.1; `PRODUCT_POLICY.md` mục 5.1; `scripts/check-products.mjs`, `check-contrast.mjs`
- **Nguồn**: phiếu HD-0136 (tsutmylink)

## 1. Bối cảnh

Từ bộ quy ước v5.0.0, màu chính của hai sản phẩm phải cách nhau ít nhất 20° sắc độ. Sau 15 sản phẩm vòng màu đã kín: khi chủ dự án muốn Tsu
Tmy LINK dùng xanh dương + vàng, quét H 0-359, C 0.04-0.26 không còn sắc xanh dương nào đạt. Sản phẩm mới chỉ còn hồng trầm hoặc đồng thau,
tức là luật đang chọn màu thay chủ dự án. Trong khi đó giao diện app của mỗi sản phẩm lại khác nhau về bo góc, phông tiêu đề và kiểu nút.

## 2. Quyết định

1. **Màu được trùng.** Sản phẩm được chọn bất kỳ màu nào, kể cả trùng hẳn sản phẩm khác. Bo góc, phông và hoạ tiết riêng lẻ cũng được trùng.
   Vẫn bắt buộc: đạt WCAG, cách `danger` ≥ 15° (nút chính không được giống nút Xoá), `chroma` ≥ 0.04, màu khai trong `tokens/products/`.
2. **Chỉ bố cục website phải khác.** Cặp `layout` + `motif` không trùng sản phẩm khác (cổng kiểm), cùng luật khác kiểu hero và khối tính năng
   ở `PRODUCT_POLICY.md` mục 5.1 (người đối chiếu).
3. **Mọi app máy tính, di động, tool dùng một chuẩn**: gọn, nhẹ, sạch, hiện đại, tối giản; cùng bo góc, phông, bóng, nút. Giữa hai app chỉ
   khác màu chính, logo và nội dung. Kiểu chủ dự án chọn là "Kính nhẹ, nút gradient dịu":
   - nút chính gradient cùng tông, viền sáng trong 1px, bóng mềm;
   - kính mờ chỉ ở thanh đầu, menu thả, hộp thoại; thẻ và bảng nền đặc với bóng mảnh.
4. **Tsu Tmy LINK**: "Xanh coban + vàng nắng" - nút Sáng `#0148CB`, Tối `#4785FF`; vàng `#F2B000` / `#FFD84D` chỉ để trang trí.

## 3. Phương án đã cân nhắc

| Phương án | Kết luận |
| --- | --- |
| Thêm vòng màu thứ ba theo độ sáng | Loại: chỉ lùi thời điểm hết chỗ, luật phức tạp thêm |
| Kính đậm, nút gradient hai màu | Loại: nhiều lớp mờ nặng trên máy yếu, dễ rối ở màn nhiều dữ liệu |
| Kính ở thanh đầu, nút phẳng | Loại: không có nút gradient chủ dự án yêu cầu |

## 4. Hệ quả

- Người dùng không còn nhận ra sản phẩm chỉ bằng màu: logo và tên sản phẩm `MUST` có ở thanh đầu app và website.
- Token thêm bốn vai trò (`primary-from`, `primary-to`, `primary-shadow`, `highlight`) và khối `app`; không đổi giá trị cũ của sản phẩm nào
  ngoài `tmylink`. Repo có bộ sinh token kiểm danh sách vai trò cố định phải nhận thêm bốn vai trò này khi đồng bộ.
- Cổng đo chữ trên 21 điểm của gradient và chữ trên kính với nền sau trắng tinh/đen tuyền, nên hiệu ứng không làm giảm khả năng đọc.
- App đã phát hành chuyển sang chuẩn mới ở lần phát hành kế có sửa giao diện; không phát hành riêng chỉ để đổi kiểu. Repo fork chỉ áp cho màn
  hình của mình. Widget Flutter dùng chung làm ở gói `tsumind_ui`.
- Website đang chạy không phải đổi màu hay bố cục.

## 5. Bổ sung 13/12/2026 (chủ dự án, phiếu XD-0061, bộ quy ước v13.90.0)

- Nói rõ: mọi lập trình viên/agent **được dùng bất kỳ màu chủ đạo nào** cho phần mềm, tool, app, website và **không cần chọn màu tránh
  trùng**; một màu (vd. xanh dương tươi trẻ trung, năng động, hiện đại, có gradient bóng kính) dùng cho nhiều sản phẩm cùng lúc là đúng.
- Thêm **bảng màu dùng chung** `tokens/color-presets.json` (`DESIGN_SYSTEM.md` mục 1.2.0): màu đã kiểm sẵn WCAG + gradient + cách
  `danger`; sản phẩm khai `seed.preset`, cổng `check-products.mjs` đo cả bảng và bắt `hue`/`chroma` lệch bảng.
- TsuScan bỏ xanh thép C 0.04 (chọn 08/12/2026 khi còn luật cách sắc độ) sang `xanh-tuoi` (hue 256,5, C 0,19, gieo từ logo `#2F8BFF`).
