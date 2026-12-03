# Huy hiệu "bản cũ" dùng chung - chấm than vàng/đỏ (từ bộ quy ước 13.14.0)

Bộ biểu tượng DUY NHẤT cho chỉ báo "app chưa cập nhật" trên toàn hệ TsuMIND. Quy tắc dùng: [`docs/APP_INTEGRITY.md`](../../docs/APP_INTEGRITY.md)
mục 2.6. Repo sản phẩm KHÔNG tự vẽ bản riêng; cần cỡ/kiểu chưa có ⇒ phiếu `HD` cho bộ quy ước.

| Mức | Khi nào | Tệp | Nhãn trợ năng (vi / en) |
| --- | --- | --- | --- |
| `warning` (vàng → hổ phách) | chậm đúng **1** bản phát hành | `badge-update-warning*` | Có phiên bản mới - cần cập nhật / Update available - please update |
| `critical` (đỏ san hô → đỏ thẫm) | chậm **≥ 2** bản phát hành | `badge-update-critical*` | Đã cũ nhiều phiên bản - cần cập nhật ngay / Several versions behind - update now |

## Tệp

| Thư mục | Nội dung |
| --- | --- |
| `svg/` | SVG gốc 64 × 64: `badge-update-<mức>.svg` (bóng kính 3D, dùng khi huy hiệu ≥ 25 px), `-small.svg` (rút gọn cho huy hiệu ≤ 24 px: viền dày, không lớp bóng phủ lên dấu), `-hc.svg` (tương phản cao: phẳng, viền đen) |
| `png/` | `badge-update-<mức>[-hc]-<n>.png`, n = 16, 20, 24, 32, 48, 64, 128, 256 (16-24 lấy từ `-small`) |
| `ico/` | `badge-update-<mức>[-hc].ico` - đủ 8 cỡ, ảnh PNG nhúng (Windows Vista+); dùng trực tiếp làm **overlay icon thanh tác vụ** |
| `ghep-huy-hieu.mjs` | ghép huy hiệu vào góc dưới phải biểu tượng app, sinh PNG 8 cỡ + `.ico` cho mỗi mức |
| `MANIFEST.json` | SHA-256 nguồn + đầu ra; CI bộ quy ước chạy `node scripts/build-update-badge.mjs --check` |

## Ghép vào biểu tượng app (repo sản phẩm)

```bash
npm i -D sharp@0.35.5      # công cụ miễn phí, chỉ cần lúc dựng tài sản
node .standards/templates/update-badge/ghep-huy-hieu.mjs --icon assets/icon-1024.png --ra assets/icon-update --hc
```

- Đầu ra commit vào repo sản phẩm (app đổi biểu tượng lúc chạy; KHÔNG ghép lúc chạy). Cùng đầu vào ⇒ cùng byte (tái lập được).
- `--ra` **KHÔNG** đặt trong thư mục do dây chuyền nhận diện sở hữu (`OWNED_DIRS` của `build-brand`, vd. `src-tauri/icons/`,
  `assets/brand/app/`): cổng `--check` của dây chuyền báo tệp THỪA ⇒ CI đỏ. Dùng thư mục riêng, vd. `src-tauri/badges/` (phiếu KN-0001).
- Vị trí: sát góc dưới phải. Cạnh huy hiệu = `--ti-le` × cạnh biểu tượng (0.38-0.45, mặc định 0.42) ở cỡ ≥ 32 px; 16-24 px luôn 0.5.
- Biểu tượng 16 px: huy hiệu chỉ còn 8 px - đọc như chấm màu; nghĩa nằm ở nhãn trợ năng/tooltip (bắt buộc, mục 2.6).

## Hình và màu

- Hình: tròn, viền trắng + đường mảnh tối 32 % (tách nền sáng lẫn tối), thân gradient toả tròn từ trên-trái, ánh phản xạ đáy, lớp bóng
  kính phủ nửa trên; dấu chấm than thuôn bo tròn + bóng đổ nhẹ. Hai mức CÙNG hình, khác màu - không chỉ dựa vào màu (`ACCESSIBILITY.md`).
- Tương phản dấu chấm than / thân (WCAG 2.1, đo 03/12/2026, điểm bất lợi nhất của gradient): vàng `#2E1A00` trên `#D46B08` 4.67:1 (thân
  chính `#FFA41B` 8.37:1); đỏ `#FFFFFF` trên `#FF5A4F` 3.08:1 (thân chính `#D92632` 4.91:1) - đạt 3:1 cho đối tượng đồ hoạ (1.4.11).
  Tương phản cao: đen trên `#FFD400` 14.67:1, trắng trên `#B00020` 7.33:1.
- Đổi hình/màu: sửa bảng `MAU` / hàm `ve*()` trong `scripts/build-update-badge.mjs` (repo bộ quy ước) rồi chạy lại - KHÔNG sửa tay `svg/`,
  `png/`, `ico/` (cổng `--check` bắt).
