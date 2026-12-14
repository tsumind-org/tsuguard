# assets/brand - bộ nhận diện Tsu Guard

Chuẩn: tsumind-standards `BRAND_ASSETS.md` mục 12 + 15 (logo sản phẩm riêng). Một ảnh gốc, một dây chuyền, mọi tệp
khác đều SINH ra - `MUST NOT` sửa tay tệp sinh hay cắt tay từng cỡ.

## Đổi logo trong tương lai

```bash
cargo install vtracer --version 0.6.4 --locked   # một lần
npm --prefix tools/brand ci                      # một lần (sharp + svgo ghim phiên bản)
# 1. thay assets/brand/source/logo-tsuguard.png (hoặc thêm tệp mới, sửa "source")
# 2. sửa brand.json: sha256, "tile" (ô nền xanh), "emblem" (vùng biểu tượng, bỏ chữ)
npm --prefix tools/brand run build               # sinh lại mọi tệp, xoá tệp cũ thừa
# 3. soát mắt trên nền Sáng + Tối, commit cả nguồn lẫn tệp sinh
npm --prefix tools/brand run check               # CI chạy lệnh này (job "brand")
```

## Ảnh gốc

| Tệp | Mô tả | SHA-256 |
| --- | --- | --- |
| `source/logo-tsuguard.png` | 1408x768, chủ dự án giao 03/12/2026: ô vuông bo góc xanh chuyển sắc, khiên + ổ khoá + ô cửa sổ + dải vô cực, chữ TSUGUARD, nền xám nhạt, dấu ✦ của công cụ tạo ảnh | `2053532db5b767fd1e67a1373a5a15d630af18d831f4805b06c797aba4fdb1f6` |

Ảnh gốc là bằng chứng gốc, không sửa. Biểu tượng trong ảnh chỉ ~274x318 px ⇒ dây chuyền **vector hoá** (không phóng
to điểm ảnh): mọi cỡ (tới 1024 và hơn) vẽ lại từ đường cong nên không vỡ, không mờ.

## Dây chuyền (`tools/brand/build-brand.mjs`)

1. Đối chiếu SHA-256 ảnh gốc với `brand.json`.
2. Khớp nền chuyển sắc của ô bằng bình phương tối thiểu hai lượt (sai TB 2,7/255) ⇒ dựng lại ô thành
   `linearGradient` sạch - **bỏ chữ TSUGUARD**, nền xám và dấu ✦.
3. Tách biểu tượng theo nền cục bộ (khoá màu + khử nhân ⇒ không viền xanh; lòng khiên, khe cửa sổ, lỗ khoá trong suốt).
4. k-means hạt giống cố định (2 bậc: `#81C1EB`, `#D6F0FC`; bậc bóng đổ tối bị bỏ), mặt nạ lồng nhau, phóng x4 Lanczos,
   `vtracer` spline ⇒ SVG; SVGO tối ưu.
5. Biến thể theo nền (mỗi màu ≥ 3:1 - WCAG 1.4.11) và raster hoá bằng librsvg ở ĐÚNG cỡ đích (≤ 48px làm nét nhẹ).

Chạy lại ra đúng từng byte (CI `--check` bắt lệch, thiếu, thừa).

## Tệp sinh và dùng ở đâu

| Tệp | Dùng khi |
| --- | --- |
| `svg/tsuguard-mark.svg` | Logo nền trong suốt cho nền **Tối** (màu gốc) |
| `svg/tsuguard-mark-light.svg` | Logo nền trong suốt cho nền **Sáng** (nét trắng ⇒ xanh `#0452A8`, nét xanh nhạt ⇒ `#197ACD`) |
| `svg/tsuguard-mark-adaptive.svg` | Tự đổi theo `prefers-color-scheme` - nơi không biết chủ đề (favicon) |
| `svg/tsuguard-app-icon.svg` | Icon ứng dụng vector: ô bo góc chuyển sắc + biểu tượng (không chữ) |
| `svg/tsuguard-app-icon-maskable.svg` | Ô tràn viền, biểu tượng trong vùng an toàn (maskable PWA/Android) |
| `app/icon-{16..1024}.png`, `app/tsuguard.ico` | Icon desktop: `.ico` 7 lớp 16/24/32/48/64/128/256 cho `.exe`, lối tắt, bộ cài, winget/Scoop |
| `web/` | Website `guard.tsumind.com` (chép vào gốc site): `favicon.ico` (7 lớp), `favicon.svg`, `favicon-96x96.png`, `apple-touch-icon.png` (180, nền liền), `android-chrome-{192,512}`, `maskable-{192,512}`, `site.webmanifest`, `head-snippet.html`, `tsuguard-app-icon-{128,256,512}.{avif,webp,png}` cho `<picture>` AVIF → WebP → PNG |

Dây chuyền cũng ghi thẳng vào app khay (thư mục do nó sở hữu, `--check` canh):

- `apps/tray/src-tauri/icons/` - icon cửa sổ, `.exe` (Tauri), khay `tray-{16,20,24,28,32,48,64}.png` (100-300 % DPI), `toast-icon.png`, `uninstall.ico`, ảnh bộ cài `nsis-header.bmp` (150x57) + `nsis-sidebar.bmp` (164x314). `icon.icns` đã gỡ: macOS tạm dừng (ADR-0009).
- `apps/tray/public/brand/` - logo header (`tsuguard-mark{,-light}.svg`, CSS chọn theo `data-theme`) + `favicon.svg`.

## Ngoại lệ của cổng `check-logo-nen.py` (CI, job `brand`)

| Mẫu `--bo-qua` | Lý do |
| --- | --- |
| `assets/brand/app/*` | Icon hệ điều hành (ô nền đặc sinh từ logo trong suốt, cỡ 16-1024 theo yêu cầu `.ico`/khay), BRAND_ASSETS 15.1 điểm 1 |
| `assets/brand/source/*` | Ảnh gốc do chủ dự án giao (bằng chứng, có nền + chữ), không dùng trực tiếp ở giao diện |
| `website/public/brand/tsumind-logo-*` | Logo hệ sinh thái TsuMIND của khối "nhà làm" (mục 15.5), chép nguyên từ bộ quy ước, không thuộc sản phẩm này |
| `website/public/anh/*` | Ảnh chụp màn hình cửa sổ khay (PB5, `npm --prefix website run chup-khay`), không phải logo: nền đặc là nền thật của giao diện |

`apps/tray/src-tauri/icons/` (icon khay `tray-16..64`, `toast-icon.png`, ảnh bộ cài `nsis-*.bmp`, `uninstall.ico`) là tệp hệ
điều hành/bộ cài, không quét (cùng loại với `assets/brand/app/`); vẫn do dây chuyền sinh và `--check` canh.

## Còn thiếu (làm cùng website, BRAND_ASSETS mục 12.1)

- `og-image.png` 1200x630: cần chữ tên + tagline dạng path SVG (không phụ thuộc phông máy build) - làm khi dựng
  website `guard.tsumind.com`.
- Khối "nhà làm" (logo TsuMIND, mục 15.5) giữ logo hệ sinh thái, không thay bằng logo này.
