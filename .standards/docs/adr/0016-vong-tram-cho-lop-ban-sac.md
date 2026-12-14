# ADR-0016: Vòng trầm - sản phẩm mới khi vòng sắc độ đậm đã kín

- **Trạng thái**: Bị thay một phần bởi [ADR-0033](0033-mau-duoc-trung-chuan-app-chung.md) (10/12/2026): bỏ luật cách màu giữa hai sản phẩm;
  còn hiệu lực sàn độ bão hoà 0.04 và khoảng cách với `danger`. Chấp nhận lần đầu 03/12/2026
- **Người quyết định**: phiên điều phối (chủ dự án giao agent chọn phương án bản sắc - `DESIGN_SYSTEM.md` từ v5.0.0 bộ quy ước)
- **Bổ sung**: `DESIGN_SYSTEM.md` v4.5.0 mục 1.2; `scripts/check-products.mjs`
- **Nguồn**: phiếu `logs/handover/20261203-HD8_tsutmylink-lop-ban-sac-va-dns-website.md`

## 1. Bối cảnh

Lớp bản sắc yêu cầu màu chính của hai sản phẩm cách nhau ≥ 20° sắc độ OKLCH và ΔE ≥ 0.045 ở cả Sáng và Tối, cách `danger` ≥ 15°.
Sau 13 sản phẩm, quét toàn vòng (H 0-359°, C 0.03-0.22, bảng màu sinh bằng `gen-product-palette.mjs`, đo trên mã hex thật) cho thấy
KHÔNG còn sắc độ nào đạt: khoảng trống rộng nhất (TsuSwico 68° - TsuTramon 105°) chỉ cho tối đa 18,3°; vùng 350°-47° vướng `danger`.
Tsu Tmy LINK (phiếu HD8) là sản phẩm đầu tiên không có chỗ; mọi sản phẩm sau cũng vậy.

## 2. Quyết định

1. Thêm **vòng trầm**: ở một chế độ, nếu hai màu chính khác độ bão hoà OKLCH (đo trên hex) ≥ **0.04**, ngưỡng cách sắc độ là **15°**
   và ngưỡng ΔE nâng lên **0.05** (thay 20° / 0.045). Cặp cùng vòng (độ bão hoà gần nhau) giữ nguyên 20° / 0.045.
2. Luật khác giữ nguyên: ΔE < 0.08 ⇒ khác cả `layout` lẫn `shape`; hoạ tiết không trùng; WCAG mục 1.1; cách `danger` ≥ 15°.
3. Sản phẩm vòng trầm dùng `chroma` 0.05-0.07 và sinh màu bằng cùng `gen-product-palette.mjs` (không chọn tay).
4. Tsu Tmy LINK: `hue` 87, `chroma` 0.06 (đồng thau trầm, `#B6A47B` / `#786740`), `layout: tai-lieu`, `shape: chuan`,
   `motif: song-cheo`, `fontDisplay: Inter`, `fontMono: Chivo Mono`.
   **Cập nhật 05/12/2026 (phiếu HD-0037, `13.44.0`)**: chủ dự án đổi sang hồng phấn trầm `hue` 7, `chroma` 0.06 (`#CA98A1` / `#8A5D66`),
   giữ nguyên bố cục/hình/hoạ tiết/phông. Hồng san hô `#C9304F` (C 0.19) trượt luật cách `danger` (tối 13° < 15°) và cách TsuContact - quét
   H 0-15, C 0.06-0.26 chỉ còn H 7 C 0.06 đạt.

## 3. Phương án đã cân nhắc

| Phương án | Ưu | Nhược |
| --- | --- | --- |
| **Vòng trầm (chọn)** | Mở thêm chỗ cho ~13 sản phẩm; khác biệt thật vì ΔE (cảm nhận) vẫn phải lớn hơn mức cũ | Màu trầm kém nổi hơn; cần ghi rõ ngưỡng thứ hai |
| Hạ ngưỡng chung xuống 18° | Đơn giản | Làm yếu khác biệt của MỌI cặp đang có; vẫn kín sau 1-2 sản phẩm |
| Sắc độ gần xám (C 0.03-0.04) | Xa mọi sản phẩm theo ΔE | Nút chính trông như nút vô hiệu; liên kết khó phân biệt với chữ thân |
| Gỡ chỗ của `tsudev` (đã có kế nhiệm) | Không đổi luật | Khoảng 212°-249° cũng chỉ ~18° mỗi bên - không đủ |

## 4. Hệ quả

- Cổng `check-products.mjs` có ba hằng mới `RING_CHROMA`, `RING_HUE_GAP`, `RING_DELTA_E`; thông báo lỗi ghi "(vòng trầm)".
- Danh mục `motif` đã dùng hết với `song-cheo`: sản phẩm mới thêm giá trị vào lược đồ + `DESIGN_SYSTEM.md` mục 1.2.4 cùng PR.
- Hai sản phẩm vòng trầm cạnh nhau vẫn phải cách 20° - vòng trầm cũng sẽ kín; khi đó cần ADR mới (vd. vòng sáng/tối theo L).

## 5. Bổ sung 08/12/2026 - sàn độ bão hoà 0.04 (phiếu HD-0060, TsuScan)

- **Bối cảnh**: logo TsuScan xanh điện `#2F8BFF` (H ~255). Quét toàn vòng H 0-359, C 0.03-0.22 bằng đúng luật cổng kiểm: vòng trầm C 0.05-0.07
  chỉ còn một chỗ (đồng thau H 84-89, chỗ TsuTmyLINK để lại); họ xanh chỉ còn H 228-232 ở C 0.03-0.04 (đạt nhờ chênh độ bão hoà ≥ 0.04 với
  TsuMIND/TsuCwico; cặp với `tsudev` miễn sắc độ vì đã có kế nhiệm).
- **Quyết định**: chủ dự án xem tệp mẫu (3 phương án, Sáng + Tối) và chọn xanh thép `hue` 230, `chroma` 0.04 (`#8CAAB9` / `#506C7A`),
  `layout: so-sanh` (mới), `shape: mem`, `motif: tia-quet` (mới), `fontDisplay: Lexend`, `fontMono: Chivo Mono`. Gần TsuCwico và TsuDisk
  (ΔE < 0.08) nên khác cả bố cục lẫn bo góc với hai sản phẩm này.
- **Luật**: `chroma` 0.04 là **sàn**; chỉ dùng khi vòng trầm 0.05-0.07 hết chỗ ở họ màu của logo và chủ dự án chọn qua tệp mẫu. Cổng
  `check-products.mjs` từ chối `chroma` < 0.04 (lý do ở mục 3: gần xám thì nút chính trông như nút vô hiệu). Vùng xanh nay cũng kín ở C 0.04;
  sản phẩm xanh tiếp theo cần ADR mới (vòng theo độ sáng L).
