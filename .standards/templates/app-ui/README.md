# Chuẩn giao diện app TsuMIND - mẫu dùng ngay

Quy định: [`DESIGN_SYSTEM.md`](../../docs/DESIGN_SYSTEM.md) mục 5.1, [ADR-0033](../../docs/adr/0033-mau-duoc-trung-chuan-app-chung.md).

## App dùng web (Tauri, Electron)

Nạp theo thứ tự `tokens.css`, `products.css`, `app-ui.css`, rồi đặt:

```html
<html data-theme="light" data-product="tmylink">
  <body data-platform="desktop">
    <header class="tsu-glass">...</header>
    <button class="tsu-button tsu-button--primary">Thêm văn bản</button>
    <button class="tsu-button">Nhập Excel</button>
  </body>
</html>
```

`data-platform` là `desktop` hoặc `mobile`; thiếu nó thì bo góc và bóng rơi về bộ của website.

## Màu chủ đạo

Chọn màu nào cũng được, trùng sản phẩm khác cũng được (ADR-0033). Muốn dùng ngay màu đã kiểm sẵn (vd. `xanh-tuoi` - xanh dương tươi,
gradient bóng kính): lấy `hue`/`chroma` trong `tokens/color-presets.json`, khai `seed.preset` ở `tokens/products/<id>.json` rồi chạy
`node scripts/gen-product-palette.mjs <id>` (`DESIGN_SYSTEM.md` mục 1.2.0).

## Test tương phản điều hướng (bắt buộc, DESIGN_SYSTEM.md mục 1.1)

- CI chạy `python3 -I .standards/scripts/check-giao-dien-app.py <mã giao diện> <tệp chuỗi>` (thanh điều hướng thiếu màu biểu tượng,
  bộ chọn không theo thứ tự Sáng / Tối / Hệ thống).
- Flutter: chép [`flutter/tuong_phan_dieu_huong_test.dart`](flutter/tuong_phan_dieu_huong_test.dart) vào `test/`, sửa `taoTheme()`.
- Web, Tauri, Electron: chép [`web/tuong-phan-dieu-huong.spec.ts`](web/tuong-phan-dieu-huong.spec.ts) vào `tests/`, sửa `TRANG`.

## Flutter, C#, Qt

Đọc `design-tokens.json` (khối `color`, `app`) rồi gộp đè `products/<id>.json`:

| Phần | Giá trị |
| --- | --- |
| Nút chính | Gradient dọc `primary-from` → `primary-to`, chữ `on-primary`, viền sáng trong 1px `app.<chế độ>.button-edge`, bóng `0 6px 14px` màu `primary-shadow` |
| Bo góc | `app.radius` - KHÔNG dùng `shape` của sản phẩm (`shape` chỉ cho website) |
| Bóng | `app.<chế độ>.shadow-sm` thẻ, `shadow-md` menu, `shadow-lg` hộp thoại |
| Kính | Nền `app.<chế độ>.glass`, làm mờ `app.glass-blur`; nền tảng không làm mờ được hoặc người dùng tắt độ trong suốt thì dùng `bg-surface` |

Flutter: widget dùng chung đặt ở gói `tsumind_ui`, app không tự vẽ lại.
