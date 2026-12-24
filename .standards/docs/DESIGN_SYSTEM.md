# QUY ƯỚC GIAO DIỆN TOÀN PROJECT (DESIGN SYSTEM) - v5.4.0

> Áp dụng cho MỌI website, tool, phần mềm desktop (Electron/C#/Python/C++), app trong hệ sinh thái.
> Nguồn giá trị duy nhất: `tokens/design-tokens.json` (lớp nền chung) và `tokens/products/<id>.json` (lớp bản sắc).
> **v5.4.0** (24/12/2026, bộ quy ước v13.143.0, [ADR-0051](adr/0051-giao-dien-website-dung-chung.md), chủ dự án): website các sản phẩm **được dùng chung một
> giao diện** `tokens/web-default.json`; sản phẩm muốn khác thì khai riêng (mục 1.2). Bỏ luật cấm trùng bố cục.
> **v5.2.0** (13/12/2026, bộ quy ước v13.90.0, phiếu XD-0061, chủ dự án): **chọn màu chủ đạo bất kỳ, không tránh trùng** + bảng màu
> dùng chung `tokens/color-presets.json` (mục 1.2.0, có "xanh dương tươi" gradient bóng kính); tương phản biểu tượng/menu với nền thật
> và thứ tự bộ chọn **Sáng / Tối / Hệ thống** thành cổng `check-giao-dien-app.py` (mục 1.1); TsuScan đổi sang `xanh-tuoi`.
> **v5.1.0** (10/12/2026, bộ quy ước v13.77.0, [ADR-0033](adr/0033-mau-duoc-trung-chuan-app-chung.md), chủ dự án): màu **được trùng** giữa
> các sản phẩm (mục 1.2); một chuẩn giao diện cho mọi app - kính nhẹ, nút gradient dịu (mục 5.1).
> **v5.0.0** (10/12/2026, bộ quy ước v13.73.0, ADR-0030): bỏ chủ đề Pro (mục 1.3).
> `tokens/tokens.css`, `tokens/products.css` là bản **sinh tự động** từ JSON - KHÔNG sửa tay, sinh lại bằng
> `node scripts/build-tokens.mjs`.
> Cấm hard-code màu/cỡ chữ/radius trong source code - chỉ dùng token.
> Quy tắc khả năng truy cập đầy đủ: [`ACCESSIBILITY.md`](ACCESSIBILITY.md).
> Logo, wordmark, favicon, icon ứng dụng: [`BRAND_ASSETS.md`](BRAND_ASSETS.md).
> **Chọn mẫu giao diện với chủ dự án** (v4.6.0): agent hỏi bố cục/giao diện thì kèm MỘT tệp HTML tạm chứa mọi mẫu, lưu Downloads và tự mở
> trình duyệt - [`AGENT_PROTOCOL.md`](AGENT_PROTOCOL.md) mục 6.5 điểm 4a, khung `templates/mau-giao-dien/khung.html`, công cụ
> `scripts/mau-giao-dien.sh`. Tệp mẫu chép giá trị token vào CSS cho tự chứa; nó không phải mã sản phẩm nên không vi phạm điều cấm hard-code.
> **v4.7.0** (08/12/2026, phiếu HD-0060): lớp `scan` (TsuScan), bố cục `so-sanh`, hoạ tiết `tia-quet`, sàn độ bão hoà 0.04 (bổ sung ADR-0016).

## 1. Hệ màu & chế độ nền

> **Từ v5.0.0 (tsumind-standards, quyết định 21/11/2026 - chủ dự án giao agent chọn phương án): hai lớp.**
> **Lớp nền chung** (mục 1.1) giống nhau ở mọi sản phẩm: nền đen tuyền / trắng, chữ, viền, màu trạng thái, ngưỡng
> tương phản. **Lớp bản sắc** (mục 1.2) khai riêng từng sản phẩm: màu nhấn và, cho website, kiểu bố cục, bo góc, hoạ
> tiết, font tiêu đề. Màu và giao diện website được trùng nhau (ADR-0033, ADR-0051); chất lượng (độ đọc, tiếp
> cận, hành vi) đồng đều. Chế độ **Ấm** đã gỡ hẳn khỏi token; chỉ còn **Sáng / Tối / Hệ thống**, mặc định **Hệ thống**
> (`PRODUCT_POLICY.md` mục 1). Giá trị đã lưu `warm` `MUST` được đọc thành `light`.
>
> **Từ v6.0.0 (25/11/2026, chủ dự án yêu cầu - nền trắng nhìn lâu mỏi mắt): nền Sáng "giấy" xám-xanh.** Nền trang
> `#EEF1F5`, thẻ/bề mặt `#F8FAFC` (sáng hơn nền một bậc để thẻ nổi mà không cần bóng), viền và chữ phụ ngả slate cho
> cùng tông với xanh logo. Không còn nền trắng tinh `#FFFFFF` nào trong bảng Sáng. Bảng Tối không đổi.

### 1.1. Lớp nền chung (`tokens/design-tokens.json`)

Nền đen tuyền + chữ trung tính, đã chạy thật ở tsudev.com từ v3.8.0 (`ECOSYSTEM_IDENTITY.md` mục 4.2), nay là giá trị
chuẩn của token. Vai trò nhấn trong file này là bộ **mặc định của hệ** (xanh của lớp cũ `tsudev`) - sản phẩm khai `data-product` thì lớp
bản sắc ghi đè đúng các vai trò nhấn, KHÔNG đụng vai trò nền/chữ/trạng thái.

| Vai trò | Sáng | Tối |
|---|---|---|
| Nền `bg-base` / `bg-surface` / `bg-subtle` / `bg-hover` | `#EEF1F5` / `#F8FAFC` / `#E9EDF2` / `#E6EAF0` | `#0A0A0A` / `#0F1114` / `#15181D` / `#1C2027` |
| Viền `border` / `border-strong` | `#D5DBE3` / `#C3CBD6` | `#22272F` / `#2C323C` |
| Viền vùng tương tác `border-control` | `#64748B` | `#6E6E6E` |
| Chữ `text-primary` / `text-secondary` / `text-muted` | `#0A0A0A` / `#334155` / `#475569` | `#EDEDED` / `#B4B4B4` / `#8F8F8F` |
| Trạng thái success / warning / danger / info | `#15803D` `#B45309` `#DC2626` `#0369A1` | `#4ADE80` `#FBBF24` `#F87171` `#38BDF8` |
| Chữ trên nền trạng thái `on-status` | `#FFFFFF` | `#0A0A0A` |
| **Vai trò nhấn** (lớp 1.2 ghi đè): `text-link`, `primary`, `primary-hover`, `primary-active`, `on-primary`, `focus-ring`, `accent`, `glow`, `icon-info`, `icon-nav`, `primary-from`, `primary-to`, `primary-shadow`, `highlight` | xanh lớp cũ `tsudev` `#0868C4`... | xanh lớp cũ `tsudev` `#38BDF8`... |

**Hai vai trò viền, đừng gộp làm một.** `border-strong` là ranh giới **trang trí**
(đường chia khối, nét mảnh của card): không mang thông tin thao tác, WCAG không đòi
3:1, và kéo nó đậm lên làm giao diện nặng nề. `border-control` là ranh giới **vùng
tương tác** (viền nút phụ, viền ô nhập): chính nó nói cho người dùng biết bấm hay gõ
được ở đâu, nên 3:1 là bắt buộc. Dùng nhầm vai trò là lỗi, không phải chuyện thẩm mỹ.

**Quy tắc bắt buộc:**
- Ngưỡng tương phản, đo trên đúng các cặp mà giao diện thật sinh ra, ở cả Sáng và Tối, cho lớp nền VÀ cho từng sản phẩm:

  | Token | Nền đối chiếu | Ngưỡng | Căn cứ |
  | --- | --- | --- | --- |
  | `text-primary` | `bg-base`, `bg-surface`, `bg-subtle` | ≥ 10:1 | Mục tiêu nội bộ, trên mức AAA |
  | `text-primary` | `bg-hover` | ≥ 7:1 | WCAG AAA. Nền hover là trạng thái tạm thời của một hàng |
  | `text-secondary`, `text-muted`, `text-link`, `accent` | cả 4 nền | ≥ 4.5:1 | WCAG 2.1 AA cho chữ thường |
  | `border-control`, `focus-ring`, `icon-info`, `icon-nav` | `bg-base`, `bg-surface`, `bg-subtle` | ≥ 3:1 | WCAG 1.4.11 cho ranh giới thành phần, biểu tượng |
  | `on-primary` | `primary`, `primary-hover`, `primary-active` | ≥ 4.5:1 | WCAG 2.1 AA |
  | `on-primary` | mọi điểm của gradient `primary-from` → `primary-to` | ≥ 4.5:1 | WCAG 2.1 AA (mục 5.1) |
  | `text-primary`, `text-secondary` | kính `app.*.glass`, nền sau trắng tinh hoặc đen tuyền | ≥ 4.5:1 | WCAG 2.1 AA (mục 5.1) |
  | `on-status` | nền trạng thái | ≥ 4.5:1 | WCAG 2.1 AA |

- **Biểu tượng trên nền trạng thái (từ v4.1.0).** Ngưỡng 3:1 của `icon-nav`/`icon-info` `MUST` đo trên **nền thật
  phía sau biểu tượng ở MỌI trạng thái**: thường, đang chọn (viên/pill chỉ báo của thanh điều hướng, tab, chip),
  hover, nhấn, vô hiệu, cả Sáng và Tối. Lỗi điển hình (đo 24/11/2026 ở Sound Db, Quly Thu Chi): thanh điều hướng
  dưới vẽ biểu tượng đang chọn màu **trắng** trên viên chỉ báo màu nhạt ⇒ gần như mất hình. Quy tắc:
  biểu tượng đang chọn dùng `on-primary` trên viên `primary`, HOẶC `primary` trên viên `bg-subtle`/`primary` 12-16%
  độ phủ - không trộn. Flutter `NavigationBar`: đặt **cả** `indicatorColor` và `iconTheme` theo `WidgetState.selected`,
  `MUST NOT` để mặc định Material 3 suy từ `seedColor` khi đã ghi đè một nửa. Mỗi repo có giao diện `MUST` có test
  ảnh vàng (golden) hoặc test đo tương phản cho thanh điều hướng ở 2 chế độ.
- **Tương phản biểu tượng/menu với nền - BẮT BUỘC TUYỆT ĐỐI, có cổng (từ v5.2.0, XD-0061, chủ dự án 13/12/2026).** Mọi biểu
  tượng, icon, mục menu, nhãn tab, chip, nút phân đoạn `MUST` tương phản với **nền thật ngay sau nó** (biểu tượng ≥ 3:1, chữ
  ≥ 4.5:1) ở mọi trạng thái và cả Sáng/Tối; `MUST NOT` trùng hoặc gần màu nền. Lỗi đã lặp ba lần dù quy tắc có sẵn (Sound Db, Quly
  Thu Chi 24/11 → TsuScan 13/12) ⇒ repo có app/website `MUST` chạy trong CI:
  - cổng tĩnh `python3 -I .standards/scripts/check-giao-dien-app.py <mã giao diện> <tệp chuỗi>`: Flutter `NavigationBarThemeData`
    có `indicatorColor` mà thiếu `iconTheme`, `NavigationRailThemeData`/`NavigationRail` thiếu `selectedIconTheme`, `NavigationBar(...)`
    tự đặt `indicatorColor` (phải đặt ở theme kèm `iconTheme`), `TabBar`/`TabBarTheme(Data)` có `indicator:` (viên) mà thiếu `labelColor`,
    Android `BottomNavigationView`/`NavigationRailView` có `itemActiveIndicatorStyle` mà thiếu `itemIconTint` ⇒ LỖI;
  - test đo thật ở cả hai chế độ: Flutter chép `templates/app-ui/flutter/tuong_phan_dieu_huong_test.dart`, web/desktop web chép
    `templates/app-ui/web/tuong-phan-dieu-huong.spec.ts` (Playwright) - đo biểu tượng đang chọn/chưa chọn với nền thật phía sau.
- **Bộ chọn chế độ giao diện (từ v5.2.0, XD-0061).** Mọi sản phẩm hiện đúng ba lựa chọn theo **thứ tự Sáng / Tối / Hệ thống**, nhãn đúng
  chữ **"Hệ thống"** (không "Theo hệ thống", "Mặc định hệ thống"), mặc định vẫn là Hệ thống. Flutter `MUST NOT` dựng bộ chọn từ
  `ThemeMode.values` (thứ tự enum là system, light, dark). Cổng `check-giao-dien-app.py` dò bộ ba nhãn, danh sách `ThemeMode` và khoá
  chuỗi `*theme*system*` lệch.
- **Cổng canh:** `node scripts/check-contrast.mjs` (lớp nền) và `node scripts/check-products.mjs` (lớp bản sắc) chạy
  trong CI của repo trung tâm và chặn merge khi có cặp trượt. Quy tắc không có cổng canh chỉ là câu chữ - bảng token
  v1.0.0 từng vi phạm chính mục này ở `text-muted` suốt ba chế độ mà không ai phát hiện.
- `text-muted` chỉ dùng cho thông tin phụ không thiết yếu, nhưng vẫn là **chữ thường**
  nên ngưỡng là 4.5:1, không phải 3:1.
- Ba lựa chọn Sáng / Tối / Hệ thống (đúng thứ tự và nhãn này - v5.2.0), mặc định **Hệ thống** (từ v3.8.0); "Hệ thống" đi theo hệ điều hành (`prefers-color-scheme`, Qt `QStyleHints.colorScheme()`, Android `AppCompatDelegate`...) và đổi ngay khi hệ điều hành đổi. Người dùng chọn thì **lưu lại lựa chọn** (localStorage/config file).
- Không dùng trắng tuyệt đối `#FFFFFF` làm `bg-base` và không dùng đen tuyệt đối `#000000` ở bất kỳ chế độ nào (giảm chói/mỏi mắt).
- Màu trạng thái không đứng một mình: luôn kèm icon hoặc chữ (hỗ trợ người mù màu). Màu trạng thái **không** đổi theo sản phẩm - "lỗi" phải đỏ ở mọi nơi.

### 1.2. Lớp bản sắc sản phẩm (`tokens/products/<id>.json`)

#### 1.2.0. Màu chủ đạo: chọn bất kỳ, không tránh trùng (ADR-0033, bổ sung v5.2.0 - chủ dự án 13/12/2026)

- Mọi lập trình viên/agent **được chọn bất kỳ màu chủ đạo nào** hợp sản phẩm (theo logo, người dùng, hoặc chủ dự án chọn) cho phần mềm,
  tool, app, website. **Không cần và `MUST NOT` mất công tránh trùng** sản phẩm khác: một màu (vd. xanh dương tươi trẻ trung, năng động,
  hiện đại) dùng cho nhiều sản phẩm cùng lúc là đúng quy ước. Sản phẩm phân biệt nhau bằng logo, tên và nội dung, không bằng màu hay bố cục.
- Gradient nút chính, bóng mềm, kính mờ (mục 5.1) tự có cho **mọi** màu: `gen-product-palette.mjs` sinh `primary-from`/`primary-to`/
  `primary-shadow`/`glow` từ `hue` + `chroma` và cổng `check-products.mjs` đo tương phản - không ai phải tự pha.
- **Bảng màu dùng chung** `tokens/color-presets.json`: các màu đã kiểm sẵn (dùng ngay, không cần thử độ sáng). Dùng: trong
  `tokens/products/<id>.json` đặt `seed.preset` = id bảng và `hue`/`chroma` đúng bảng, rồi `node scripts/gen-product-palette.mjs <id>`.
  Thêm màu dùng chung mới = thêm một mục vào tệp (cổng kiểm đo mục đó đạt WCAG và cách `danger`).

  | Id | Màu | Hue | Chroma | Hợp với | Nút chính Tối / Sáng |
  | --- | --- | --- | --- | --- | --- |
  | `xanh-tuoi` | Xanh dương tươi | 256.5 | 0.19 | trẻ trung, năng động, hiện đại (TsuScan) | `#67A8FF` / `#0166D0` |
  | `xanh-lam` | Xanh lam đậm | 249 | 0.17 | tin cậy, chững chạc (TsuMIND) | `#4DAAFF` / `#046CB6` |
  | `xanh-ngoc` | Xanh ngọc | 212 | 0.13 | mát, kỹ thuật (TsuCwico) | `#0EB5CE` / `#087485` |
  | `cham` | Chàm | 273 | 0.17 | bảo mật, sâu (Tsu Guard) | `#8BA0FE` / `#4E5ECC` |
  | `tim` | Tím | 293 | 0.2 | sáng tạo | `#AE95FE` / `#774CD5` |
  | `luc` | Xanh lục | 160 | 0.14 | tài chính, tăng trưởng (Quly Thu Chi) | `#39BA81` / `#05794F` |
  | `cam` | Cam | 47 | 0.17 | ấm, năng lượng (La bàn) | `#FF843F` / `#AE4C05` |

- Giới hạn duy nhất còn lại (an toàn, không phải chống trùng): cách `danger` ≥ 15° (nút chính không giống nút Xoá), `chroma` ≥ 0.04, đạt WCAG.

Mỗi sản phẩm có giao diện (website, app desktop, app di động) `MUST` có đúng một tệp `tokens/products/<id>.json` ở
repo này, theo lược đồ `tokens/products/product.schema.json`. Màu, bo góc, font, hoạ tiết và bố cục website **được trùng**
sản phẩm khác (ADR-0033, [ADR-0051](adr/0051-giao-dien-website-dung-chung.md)). `layout`, `shape`, `motif`, `fontDisplay` chỉ áp cho **website** - app dùng chuẩn chung mục 5.1.

**Giao diện website chung** `tokens/web-default.json`: năm trường `layout`, `shape`, `motif`, `fontDisplay`, `fontMono` là **tuỳ chọn**. Không
khai trường nào thì lấy giá trị ở tệp này (hiện là `trinh-dien`, `mem`, `quang-sang`, Be Vietnam Pro, JetBrains Mono); khai trường nào thì
chỉ khác trường đó. Website mới `SHOULD` dùng giao diện chung. Website đang chạy không phải làm lại. Dù giống nhau, logo và tên của chính
sản phẩm `MUST` có ở thanh đầu, và đạt WCAG. Tệp khai:

| Trường | Nội dung | Ràng buộc |
| --- | --- | --- |
| `seed` + `hue` + `chroma` | Màu đo từ logo hoặc chủ dự án chọn (ghi nguồn, ngày, lý do) | **Được trùng** sản phẩm khác. Cách `danger` ≥ 15° sắc độ OKLCH ở CẢ Sáng và Tối; `chroma` ≥ 0.04 |
| `layout` | Kiểu bố cục website (mục 1.2.2) | Tuỳ chọn, được trùng |
| `shape` | Bộ bo góc website (mục 1.2.3) | Tuỳ chọn, được trùng |
| `motif` | Hoạ tiết chữ ký ở hero website (mục 1.2.4) | Tuỳ chọn, được trùng |
| `fontDisplay` | Font tiêu đề h1-h3 và số liệu lớn | Chỉ trong danh sách của lược đồ (đều có bộ ký tự tiếng Việt, giấy phép OFL); thân bài luôn là `--font-family` |
| `fontMono` | Font mã, lệnh cài, thông số, phiên bản (`--font-mono`) | `JetBrains Mono` (nền) hoặc `Chivo Mono`, cách chọn ở mục 4.1 |

**Màu không chọn tay.** `node scripts/gen-product-palette.mjs <id>` sinh 14 vai trò nhấn cho hai chế độ từ `hue` và
`chroma`: dò độ sáng OKLCH theo từng bước tới khi mọi cặp ở mục 1.1 đạt (Tối: nút sáng chữ mực đen ≥ 8:1; Sáng: nút
đậm chữ trắng ≥ 5:1). Sửa tay `colors` sẽ đỏ cổng kiểm ("lệch bản sinh"). Ngoại lệ duy nhất: `"locked": true` cho bảng
chủ dự án đã chốt tay (lớp cũ `tsudev` - `ECOSYSTEM_IDENTITY.md` mục 4.2; TsuFiles - mục 4.2.1; Tsu Tmy LINK - ADR-0033); cổng kiểm vẫn đo đủ.

**Danh bạ bản sắc hiện hành** (nguồn: `tokens/products/`; mẫu màu là nút chính ở chế độ Tối / Sáng):

| `data-product` | Sản phẩm | Hue | Nút chính Tối / Sáng | Bố cục | Bo góc | Hoạ tiết | Font tiêu đề | Font mã |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `contact` | TsuContact | 350 | `#F182BA` / `#AB437B` | cong-cu | tron | the-xep | Nunito | JetBrains Mono |
| `compass` | La bàn | 47 | `#FF843F` / `#AE4C05` | do-luong | tron | vong-dong-tam | Montserrat | Chivo Mono |
| `swico` | TsuSwico | 253.5 | `#5CA8FE` / `#0268C2` | cong-cu | sac | mach-in | Space Grotesk | Chivo Mono |
| `trafficmonitor` | TsuTramon | 105 | `#B3A90F` / `#716A04` | trinh-dien | mem | duong-bieu-do | JetBrains Mono | JetBrains Mono |
| `sounddb` | Sound Db | 130 | `#7DB530` / `#4B7403` | do-luong | chuan | song-am | Space Grotesk | Chivo Mono |
| `qulythuchi` | Quly Thu Chi | 160 | `#39BA81` / `#05794F` | bang-dieu-khien | mem | cot-tang-truong | Be Vietnam Pro | JetBrains Mono |
| `disk` | TsuDisk | 183 | `#24B9A8` / `#04776B` | cong-cu | chuan | khoi-phan-vung | Montserrat | Chivo Mono |
| `cwico` | TsuCwico | 212 | `#0EB5CE` / `#087485` | trinh-dien | sac | luoi-quet | Be Vietnam Pro | JetBrains Mono |
| `tsudev` | TsuDEV (tsudev.com, cũ - kế nhiệm `tsumind`) | 233 | `#38BDF8` / `#0868C4` | cong | chuan | quang-sang | Be Vietnam Pro | JetBrains Mono |
| `tsumind` | TsuMIND (tsumind.com) | 249 | `#4DAAFF` / `#046CB6` | cong | chuan | quang-sang | Exo 2 | Chivo Mono |
| `guard` | Tsu Guard | 273 | `#8BA0FE` / `#4E5ECC` | cong-cu | sac | cham-luoi | Be Vietnam Pro | Chivo Mono |
| `files` | TsuFiles | 293 | `#A970FF` / `#7C3AED` | cong-cu | mem | quy-dao | Lexend | Chivo Mono |
| `scan` | TsuScan | 256.5 | `#67A8FF` / `#0166D0` | so-sanh | mem | tia-quet | Lexend | Chivo Mono |
| `tmylink` | Tsu Tmy LINK | 262 | `#4785FF` / `#0148CB` | tai-lieu | chuan | song-cheo | Inter | Chivo Mono |
| `tsulich` | TsuLich | 6 | `#FF7C9D` / `#BF3160` | trinh-dien | chuan | vong-dong-tam | Be Vietnam Pro | JetBrains Mono |
| `lotus` | Lotus Share | 320 | `#E47DFB` / `#A03BB6` | trinh-dien | tron | canh-sen | Quicksand | JetBrains Mono |

Lý do chọn sắc độ **trước ADR-0033**, khi màu còn phải cách nhau (ghi trong `seed.note` của từng tệp): TsuContact (bạc hà trùng TsuDisk),
TsuTramon (id `trafficmonitor`, dùng chung logo cú TsuMIND), TsuSwico (logo đơn sắc trắng-xám than, vàng hổ phách; từ 12/12/2026 logo cú xanh dương `#046FCE` ⇒ gieo lại xanh, hue 253,5, XD-0058), La bàn (vòng xanh hoàng gia cách xanh lớp cũ `tsudev` 10°
ở chế độ Sáng - lấy cam của kim la bàn), Lotus Share (trước 21/11/2026 dùng chung `#A970FF` với TsuFiles - lấy tím ngả
hồng của cánh sen), Tsu Guard (ô nền logo xanh lam 249,5° trùng TsuMIND - lệch về chàm 273°, khoảng trống
duy nhất giữa TsuMIND và TsuFiles; logo giữ màu gốc), TsuScan (logo xanh điện
`#2F8BFF` trùng vùng TsuMIND; quét toàn vòng chỉ còn xanh thép C 0.04 hoặc đồng thau trầm - chủ dự án chọn xanh thép 08/12/2026; từ
13/12/2026 chủ dự án yêu cầu xanh dương tươi ⇒ bảng dùng chung `xanh-tuoi`, XD-0061).

**Chọn màu cho sản phẩm mới (ADR-0033).** Lấy màu hợp logo và người dùng của sản phẩm, trùng sản phẩm khác cũng được; luật cách sắc độ và
"vòng trầm" của ADR-0016 đã bỏ. Còn giữ **sàn độ bão hoà 0.04**: thấp hơn thì nút chính trông như nút vô hiệu, cổng kiểm từ chối.

#### 1.2.1. Cách dùng ở repo sản phẩm

- Web: nạp `.standards/tokens/tokens.css` rồi `.standards/tokens/products.css`, đặt
  `<html data-product="<id>" data-theme="light|dark">`. Không chép mã màu vào CSS riêng.
- Desktop/di động: đọc `.standards/tokens/products/<id>.json` lúc build (mục 7) và gộp đè lên `color.light`/`color.dark`. Bộ sinh đọc
  `fontDisplay`, `fontMono`, `shape`, `layout` hay `motif` `MUST` gộp `.standards/tokens/web-default.json` làm giá trị nền (ADR-0051).
- Thêm sản phẩm mới hoặc đổi màu: PR vào repo này (tệp JSON + chạy `gen-product-palette.mjs` + `build-tokens.mjs`),
  cổng kiểm xanh rồi mới sync xuống. `MUST NOT` ghi đè vai trò nhấn tại chỗ ở repo con.
- Khối liên kết về hệ sinh thái (chân trang có logo TsuMIND, thẻ trên tsumind.com/apps) giữ nhận diện TsuMIND, không
  đổi theo sản phẩm.

#### 1.2.2. Kiểu bố cục chữ ký (`layout`)

Áp cho trang chủ website sản phẩm (app theo mục 5.1). Header, khu vực tài khoản, chân trang, bộ chọn giao diện
vẫn theo `ECOSYSTEM_IDENTITY.md` mục 4 - bố cục chữ ký chỉ quyết phần THÂN.

| Giá trị | Bố cục | Hợp với |
| --- | --- | --- |
| `cong` | Hero ngắn rồi tới thẳng sản phẩm; lưới thẻ danh mục nhiều cột ở đầu trang danh bạ (vd. `/apps`) hoặc ngay dưới hero | Cổng tập hợp nhiều sản phẩm (tsumind.com) |
| `trinh-dien` | Hero hai cột (chữ trái, ảnh chụp app lớn tràn phải) + khối tính năng dạng bento | App cần cho xem giao diện trước khi tải |
| `cong-cu` | Vùng thao tác chính (kéo thả, chọn tệp, nút chạy) ngay màn đầu, căn giữa; giới thiệu nằm dưới | Công cụ làm một việc |
| `bang-dieu-khien` | Thanh bên trái cố định + vùng làm việc + thẻ số liệu trên cùng | App dữ liệu dùng hằng ngày |
| `do-luong` | Một mặt đồng hồ/biểu đồ lớn ở trung tâm, số liệu phụ xếp quanh | App đo đạc thời gian thực |
| `tai-lieu` | Cột đọc hẹp (≤ 72 ký tự) + mục lục dính bên phải | Sản phẩm chủ yếu là nội dung |
| `so-sanh` | Hero là khung so sánh trước/sau toàn bề rộng (thanh trượt chia đôi, chạy được bằng bàn phím) + một dòng chữ và nút tải dưới khung | Sản phẩm biến đổi đầu vào thành đầu ra thấy được (quét, làm nét, chuyển đổi) |

#### 1.2.3. Bộ bo góc (`shape`)

`tokens/products.css` ghi đè `--radius-sm/md/lg/control` theo bộ đã chọn. `radius-none` (khung layout) không đổi.

| Giá trị | sm / md / lg | Nút (`radius-control`) | Cảm giác |
| --- | --- | --- | --- |
| `sac` | 2 / 3 / 4px | 3px | kỹ thuật, chính xác |
| `chuan` | 4 / 6 / 8px | 6px | trung tính (giá trị nền) |
| `mem` | 6 / 10 / 14px | 10px | thân thiện, hằng ngày |
| `tron` | 8 / 14 / 20px | 999px (viên thuốc) | nhẹ, đời thường |

Flutter không dùng gói `tsumind_ui` (KN-0037): bộ sinh token gộp `colors.light/dark` của `products/<id>.json` lên lớp nền; bo góc lấy theo `app.radius` (mục 5.1), không theo
`shape`; phông đóng gói dạng TTF tĩnh vì Flutter không đọc woff2.

#### 1.2.4. Hoạ tiết chữ ký (`motif`)

Một hoạ tiết **tĩnh** (không chuyển động) ở nền hero và ảnh `og-image`, vẽ bằng `accent`/`glow` của chính sản phẩm,
độ phủ ≤ 15% để không giảm tương phản chữ đè lên. Được dùng lại ở sản phẩm khác.

`quang-sang` quầng sáng đỉnh trang · `luoi-quet` vạch quét ngang · `mach-in` đường mạch in · `the-xep` thẻ xếp chồng
lệch · `quy-dao` vòng quỹ đạo · `canh-sen` cánh sen nối điểm · `duong-bieu-do` đường biểu đồ lưu lượng ·
`cot-tang-truong` cột tăng dần · `khoi-phan-vung` thanh chia phân vùng · `song-am` sóng âm · `vong-dong-tam` vòng
đồng tâm · `cham-luoi` lưới chấm (Tsu Guard) · `song-cheo` sọc chéo (Tsu Tmy LINK) · `tia-quet` một tia sáng dọc mảnh có quầng hai bên (TsuScan; khác `luoi-quet` là lưới vạch ngang). Thêm giá trị mới: sửa lược đồ + mục này trong cùng PR.

### 1.3. (Bỏ từ v5.0.0) Chủ đề Pro

Bỏ theo [ADR-0030](adr/0030-go-pro-chi-ung-ho-mo-ngoai-app-qua-modal.md) (gỡ TsuMIND Pro, 10/12/2026): đã xoá `tokens/pro-themes.json`,
`tokens/pro-themes.css`, `scripts/gen-pro-themes.mjs`. Repo còn `data-pro-theme`, `TsuProTheme` hay bộ chọn chủ đề Pro `MUST` gỡ ở lần phát
hành kế; giao diện là lớp nền + lớp bản sắc, không có lớp thứ ba. Nội dung v4.7.0 xem lịch sử git.

## 2. Bo góc & viền (Radius)

| Token | Giá trị | Áp dụng |
|---|---|---|
| `radius-none` | `0px` | Khung layout, sidebar, header, footer, đường chia cột - **viền thẳng tắp** |
| `radius-sm` | `4px` | Badge, tag, checkbox, ô nhỏ trong table |
| `radius-md` | `6px` | **Input, dropdown, modal nhỏ** - bo tinh tế, không quá tròn |
| `radius-lg` | `8px` | **Modal lớn, table container, card** - mềm góc, không góc cạnh sắc |
| `radius-control` | `6px` | **Button** (từ v5.0.0 tách khỏi `radius-md` để bộ `tron` làm nút viên thuốc) |

Giá trị trên là bộ `chuan` của website; website chọn bộ khác ở mục 1.2.3, app dùng bộ chung mục 5.1; mã `MUST` dùng biến `--radius-*`, không ghi số px.

Viền luôn **phẳng 1px solid** màu `border` (viền được focus/hover dùng `border-strong` hoặc `primary`). Không dùng viền double/dashed cho component chuẩn.

## 3. Bố cục, mật độ & khoảng trắng (Layout & Density)

- Lưới spacing bội số **4px** (`--sp-1..12`). Layout vuông vắn, căn theo cột; không đặt phần tử lệch lưới.
- Mật độ 2 mức: **Comfortable** (mặc định, hàng table cao 44px, padding cell 12px 16px) và **Compact** (tool desktop nhiều dữ liệu, hàng 36px, padding 8px 12px).
- Chiều rộng khối văn bản dài tối đa **72ch** để mắt đảo dòng không mỏi.
- Modal: padding `24px`, cách nhau giữa field trong form `16px`, giữa section `32px`. Modal nhỏ rộng 400-480px, modal lớn 640-800px, luôn căn giữa màn hình trên lớp `overlay`.
- Đổ bóng tối giản: `shadow-sm` (button/input) → `shadow-md` (dropdown/toast) → `shadow-lg` (modal). Không dùng bóng màu, trừ bóng mềm `primary-shadow` dưới nút chính (mục 5.1).

### 3.1. Khung bố cục chung mọi app/website (từ v10.1.0)

Mọi website và app trong hệ sinh thái TsuMIND dùng cùng một khung để người dùng chuyển sản phẩm không phải học lại:

| Vùng | Quy chuẩn |
| --- | --- |
| Header | Cao 56-64px (web), dính đầu trang bằng `z-index.sticky`; trái: logo sản phẩm (cao 28-40px) về trang chủ sản phẩm; giữa/phải: điều hướng chính; ngoài cùng bên phải: khu vực tài khoản (`ECOSYSTEM_IDENTITY.md` mục 4.3). Di động: điều hướng thu vào nút menu, không bao giờ tràn ngang |
| Nội dung | Một cột chính rộng tối đa 1200px căn giữa, lề 16px (di động) / 24px (máy tính); văn bản dài ≤ 72ch |
| Chân trang | Theo `ECOSYSTEM_IDENTITY.md` mục 4 + khối "Thuộc hệ sinh thái TsuMIND" (mục 4.4); hàng cuối: bản quyền trái, bộ chọn giao diện phải |
| Nút | Một nút Primary mỗi vùng hành động; thứ tự [Huỷ] [Primary] căn phải; nút nguy hiểm dùng `danger`, không đặt cạnh Primary cùng màu |

**Lớp chồng (overlay) - `MUST`:**

- **Một lớp tại một thời điểm.** `MUST NOT` mở modal chồng modal, popup chồng popup. Cần bước tiếp theo thì thay nội
  dung trong cùng modal (bước 1 → 2) hoặc đóng modal hiện tại rồi mở cái mới.
- **Thứ tự lớp chỉ lấy từ token** `z-index` (`dropdown` 1000 < `sticky` 1020 < `modal-overlay` 1040 < `modal` 1050 <
  `toast` 1080 < `tooltip` 1090). `MUST NOT` hard-code `z-index` (kể cả `9999`); cần lớp mới thì thêm token ở
  `design-tokens.json`.
- **Không chồng lấn:** phần tử dính (header, thanh công cụ, nút nổi) `MUST NOT` che nội dung hay nút khác - chừa
  `padding`/`scroll-margin-top` bằng chiều cao phần dính; toast xếp dọc một góc, tối đa 3, không che nút chính của modal.
- Modal khoá cuộn trang nền, giữ focus bên trong (focus trap), Esc đóng và trả focus về nút đã mở nó; ngoại lệ duy
  nhất không đóng được là modal bắt buộc cập nhật ([`APP_INTEGRITY.md`](APP_INTEGRITY.md)).
- Không tự bật modal, biểu ngữ, popup khi người dùng chưa thao tác (chính sách không làm phiền, `AGENTS.md` mục 7.2).
- Kiểm tra trước merge: khổ 360px, 768px, 1280px ở cả Sáng/Tối - không cuộn ngang, không phần tử nào bị che.

## 4. Typography (chuẩn tiếng Việt, chống mỏi mắt)

- Font thống nhất (thân bài): **Be Vietnam Pro** (thiết kế gốc cho tiếng Việt, tổ hợp hai dấu đúng vị trí), kèm `'Be Vietnam Pro Fallback'` (khai `size-adjust`/`ascent-override` theo mục "Nạp font trên web"), rồi `'Segoe UI', 'Roboto', system-ui, sans-serif`. Từ 19/12/2026 (phiếu XD-TZ9FD) thay Inter: token cũ ghi Inter nhưng hệ chưa từng tự lưu trữ tệp Inter nào, website chính chạy Be Vietnam Pro. Web `MUST` tự lưu trữ woff2 (subset `latin` + `vietnamese`) kèm tệp giấy phép OFL cạnh tệp phông; không nhúng Google Fonts. Font code (`--font-mono`): theo `fontMono` của sản phẩm (mục 4.1), nền `JetBrains Mono` → `Cascadia Code` → `Consolas`.
- Body text: Desktop Tools **14-15px**, Web **15-16px**. Không bao giờ nhỏ hơn 12px (kể cả caption).
- Line-height: heading `1.3`, body `1.55`, văn bản dài `1.6`.
- Thang cỡ chữ: 12 / 13 / 14 / 15 / 16 / 18(H4) / 20(H3) / 24(H2) / 30(H1).
- Weight: 400 body, 500 label/menu, 600 heading & button, 700 chỉ dùng nhấn mạnh số liệu. Không dùng weight 300 (mảnh, khó đọc tiếng Việt có dấu).
- Không dùng ALL CAPS cho tiếng Việt có dấu ở đoạn dài; chỉ cho nhãn ngắn ≤ 2 từ với letter-spacing `0.04em`.
- **Nạp font trên web (v6.0.0, bài học tsumind.com 25/11/2026)**: font tự host `MUST` có subset `vietnamese`; 2-4 tệp
  woff2 của màn đầu (nét thường + đậm, subset `latin` + `vietnamese`) `SHOULD` được `<link rel="preload" as="font"
  crossorigin>`; `@font-face` dự phòng `SHOULD` có `size-adjust`/`ascent-override`/`descent-override` ĐO THẬT theo
  từng nhóm độ đậm (Be Vietnam Pro so với Arial: 105,4% nét 400-500, 102,4% nét 600-700; ascent 94,9%/97,7%, descent
  25,6%/26,4%). Thiếu các bước này thì mọi dòng chữ đổi bề rộng khi font thật tới - trang "nhúng" mỗi lần tải. Nạp
  càng ít họ font càng ít lần đổi font. Font tiêu đề sản phẩm có chữ hoa hai dấu (Ầ Ặ Ữ Ể) `SHOULD` được thử trước:
  Be Vietnam Pro dựng tổ hợp dấu đúng vị trí; Plus Jakarta Sans chạm dấu.

**Định dạng ngày giờ (bắt buộc toàn hệ thống):**
- Ngày: `DD/MM/YYYY` hiển thị dạng **số**, ví dụ `01/02/2027`. **Tuyệt đối không** in ra giao diện chuỗi chữ kiểu `dd/mm/yyyy`.
- Ngày giờ: `HH:mm DD/MM/YYYY`, ví dụ `14:30 19/08/2026`. Placeholder input ngày dùng ví dụ số thật: `VD: 01/02/2027`.

### 4.1. Phông mã theo sản phẩm (`fontMono`, v4.4.0, chủ dự án chốt 03/12/2026)

Phông mã hiện ở lệnh cài (`winget`/`scoop`), terminal, thông số, phiên bản, mã băm - trên website sản phẩm đó là chữ
người dùng chép nhiều nhất. Hai giá trị:

| `fontMono` | Đặc điểm | Dùng cho |
| --- | --- | --- |
| `Chivo Mono` | Số 0 **trơn** (không gạch/chấm), nét grotesque gọn, chữ thường rộng; subset `vietnamese` | Website chính `tsumind.com` (`MUST`) và sản phẩm phần mềm/công cụ có font tiêu đề hình học/grotesque (Exo 2, Montserrat, Space Grotesk, Lexend) hoặc nội dung chính là terminal/lệnh |
| `JetBrains Mono` | Giá trị nền; số 0 có chấm, nét kỹ thuật | Sản phẩm có font tiêu đề mềm/nhân văn (Nunito, Quicksand, Be Vietnam Pro) và sản phẩm đã dùng JetBrains Mono làm font tiêu đề (một họ, không trộn hai phông mono) |

- Chọn trong PR thêm/sửa `tokens/products/<id>.json`; ghi lý do khi lệch bảng trên (vd. Tsu Guard: tiêu đề Be Vietnam Pro
  nhưng màn đầu là terminal ⇒ `Chivo Mono`). Phông mã là MỘT nét của bản sắc - được trùng sản phẩm khác
  (mục 1.2).
- `tokens/products.css` ghi đè `--font-mono` khi `fontMono` khác nền; CSS riêng `MUST` dùng `var(--font-mono)`, không
  ghi tên phông.
- Web tự host (mục 4 "Nạp font"): Chivo Mono là phông biến thiên, một tệp mỗi subset - chép
  `chivo-mono-400-700-{latin,latin-ext,vietnamese}.woff2` từ website chính (`apps/frontend-main/public/fonts/` repo
  `tsumind-org/tsumind`) hoặc website Tsu Guard (`website/public/fonts/`, kèm `OFL-ChivoMono.txt` - `MUST` kèm giấy phép).
  `MUST` có subset `vietnamese` - thiếu thì phông hệ thống dự phòng vỡ dấu ("xử lý", bài học KN8 Tsu Guard). Chỉ
  preload khi phông mã nằm ở màn đầu (hero có lệnh cài/terminal).
- App desktop/di động: theo cùng giá trị khi app có vùng mã/terminal; không bắt buộc nhúng nếu app chỉ hiện phiên bản.

## 5. Chuẩn hóa Component (Web + Desktop dùng chung)

**4 trạng thái bắt buộc cho MỌI vùng tương tác:**

| Trạng thái | Quy ước |
|---|---|
| Default | Màu token gốc, viền 1px `border` |
| Hover | Nền chuyển `primary-hover` (nút chính phẳng; nút gradient giữ màu, nâng bóng - mục 5.1) hoặc `bg-hover` (nút phụ/hàng table); con trỏ `pointer`; chuyển màu `120ms` |
| Focus | Vòng focus `2px solid focus-ring`, offset `2px` - luôn nhìn thấy được bằng bàn phím |
| Disabled | Opacity `0.5`, con trỏ `not-allowed`, không nhận hover/focus, không đổ bóng |

**Controls:**
- **Button**: cao 36px (compact 32px), padding `8px 16px`, `radius-control`, chữ 600. Ba biến thể: Primary (gradient mục 5.1 ở app, website `SHOULD`; nền phẳng `primary` khi nền tảng không vẽ được gradient; chữ `on-primary`), Secondary (nền `bg-surface`, viền `border-control`, chữ `text-primary`), Ghost (không viền, hover `bg-hover`). Nút Danger dùng nền `danger`.
- **Input/Dropdown**: cao 36px, nền `bg-surface`, viền `border`, radius-md; focus viền `primary` + focus-ring; lỗi viền `danger` + dòng báo lỗi 13px màu `danger` bên dưới. Dropdown menu: nền `bg-surface`, shadow-md, radius-md, item cao 32px kèm **icon 16px nét mảnh (stroke 1.5px, bộ Lucide/Fluent)** đặt trước chữ, cách chữ 8px.
- **Checkbox** 16px radius-sm; **Toggle** 36×20px, bật = nền `primary`, tắt = nền `border-strong`.

**Feedback:**
- **Toast**: góc phải-trên, nền `bg-surface`, viền trái 3px màu trạng thái, shadow-md, tự đóng 4s (lỗi: 6s hoặc đóng tay).
- **Modal**: overlay token `overlay`, hộp `bg-surface` (app: kính, mục 5.1) radius-lg shadow-lg; header 20px/600, nút hành động căn phải chân modal (Primary ngoài cùng bên phải), đóng bằng ESC + nút ×.
- **Progress bar**: cao 6px, nền `bg-subtle`, phần chạy `primary`, radius-sm.
- **Badge status**: chữ 12px/500, padding `2px 8px`, radius-sm, nền màu trạng thái nhạt 12% + chữ màu trạng thái đậm.

**Màn đầu & thẻ (v6.0.0):**
- Khối màn đầu (hero, header, thẻ thấy được lúc tải) `MUST NOT` bắt đầu ở `opacity: 0` hay ngoài vị trí (fade-in,
  slide-in): khung hình đầu phải có nội dung. Hiệu ứng hiện dần chỉ cho khối dưới màn đầu, và mã bật trạng thái ẩn
  `MUST` đo + đánh dấu khối đang trong khung nhìn TRƯỚC khi bật ẩn.
- Thẻ `SHOULD NOT` mang dải viền màu trên đầu; màu sản phẩm/thể loại hiện ở viền khi rê hoặc ở ô biểu tượng.
- Nền thẻ theo thể loại `SHOULD` là nền phẳng pha ≤ 5% sắc nhấn + hoạ tiết hình học tĩnh thuần CSS (lưới chấm, giấy kẻ,
  sọc, bàn cờ...) mờ dần về phía chữ, thay cho quầng chuyển sắc loang.
- Biểu tượng trong thẻ tương tác `MAY` có chuyển động đúng nghĩa khi rê/focus (chỉ `transform`/`opacity`), `MUST` tắt
  dưới `prefers-reduced-motion`.

**Data Display:**
- **Table**: container radius-lg viền `border`; header nền `bg-subtle` chữ 600, phân cách hàng bằng viền dưới 1px `border`, hover hàng `bg-hover`, số căn phải, ngày hiển thị `DD/MM/YYYY`.
- **Tree View**: thụt cấp 20px, mũi tên xoay 16px, node đang chọn nền `bg-subtle` + viền trái 2px `primary`.
- **List View**: item cao 40px (compact 32px), phân cách viền 1px `border`, chọn = nền `bg-subtle`.
- **Vùng bản ghi**: mọi Table/List View có thể vượt 10 dòng `MUST` có chân vùng bản ghi
  cao 48px chia ba - **bộ chọn số bản ghi ở góc dưới bên trái** (mốc `10/20/50/100/200`,
  mặc định `10`), dòng tóm tắt ở giữa, phân trang bên phải. Quy ước đầy đủ và bắt buộc:
  [`DATA_TABLE.md`](DATA_TABLE.md). Áp cho cả bảng nằm trong Modal.

### 5.1. Chuẩn giao diện chung của mọi app (v5.1.0, ADR-0033, chủ dự án chốt 10/12/2026)

Áp cho mọi phần mềm, tool, app máy tính và di động. Hai app TsuMIND đặt cạnh nhau chỉ khác **màu chính, logo, nội dung**. Mục tiêu: gọn, nhẹ,
sạch, hiện đại, tối giản, có bóng và kính vừa đủ. Giá trị ở khối `app` của `design-tokens.json`; mẫu dùng ngay:
[`templates/app-ui/`](../templates/app-ui/README.md).

| Phần | Quy định (`MUST`) |
| --- | --- |
| Khung | Thanh đầu có logo + tên sản phẩm; máy tính: điều hướng bên trái, di động: thanh dưới; mỗi màn một việc, một nút chính |
| Bo góc, phông | `app.radius` (nút và ô nhập 10px, thẻ và hộp thoại 14px), phông Be Vietnam Pro (token chung) cho cả tiêu đề (phông mã theo `fontMono`, mục 4.1); không dùng `shape`, `fontDisplay` của website |
| Nút chính | Gradient dọc `primary-from` → `primary-to` cùng tông, viền sáng trong 1px `button-edge`, bóng mềm `primary-shadow` |
| Nút phụ | Nền `bg-surface`, viền `border-control`, bóng `shadow-sm`; nút nguy hiểm theo màu `danger`, không gradient |
| Trạng thái nút | Hover nâng bóng, giữ nguyên màu gradient; nhấn hạ 1px và bỏ bóng; focus có `focus-ring`; vô hiệu mờ 0.5, không bóng |
| Kính mờ | CHỈ thanh đầu, menu thả, hộp thoại. Chữ trên kính dùng `text-primary` hoặc `text-secondary`, không `text-muted`. Hộp thoại có ô nhập, dòng lỗi hoặc chữ màu trạng thái: phần thân đặt trên nền đặc `bg-surface` |
| Thẻ, bảng, danh sách | Nền đặc `bg-surface`, viền 1px, bóng `shadow-sm`. Không kính, không gradient |
| Màu `highlight` | Chỉ trang trí (vạch, cột biểu đồ có nhãn, hoạ tiết); không làm chữ, trạng thái hay viền vùng tương tác |

- **Nhẹ**: không lồng kính trong kính, không làm mờ vùng đang cuộn dài, không animation làm mờ. Máy không hỗ trợ làm mờ, người dùng tắt độ
  trong suốt (`prefers-reduced-transparency`, cài đặt Windows) hoặc bật tương phản cao ⇒ `MUST` dùng nền đặc.
- `MUST NOT` tự đặt mã gradient, bóng hay độ mờ ở repo con. Flutter dùng widget của gói `tsumind_ui`.
- Website `SHOULD` dùng cùng kiểu nút chính và giao diện website chung (mục 1.2, `PRODUCT_POLICY.md` mục 5.1).
- App đã phát hành chuyển ở lần phát hành kế có sửa giao diện. Repo fork chỉ áp cho màn hình của mình.

## 6. Quy ước tên phiên bản phát hành (app/tool/phần mềm - KHÔNG áp dụng website)

> Quy ước đầy đủ cho cả ba khuôn phiên bản của hệ sinh thái (bộ quy ước, app, website)
> nằm ở [`VERSIONING.md`](VERSIONING.md). Mục này giữ lại phần dùng thường xuyên nhất.

Chuỗi phiên bản: `YY.M.DDNN` - `YY` 2 số cuối năm; `M` tháng **không** số 0 đầu; `DD` ngày 2 chữ số; `NN` số thứ tự phát hành **trong ngày**, bắt đầu `01`.

Tên tệp: `{tên-gói}_{phiên bản}_{os}-{arch}[-{loại}].{ext}`, thẻ git `v{phiên bản}` (VERSIONING.md mục 2.2).

Ví dụ ngày 17/11/2026, TsuCwico Windows 64-bit:
1. Bản 1: `tsucwico_26.11.1701_windows-x64-setup.exe`, thẻ `v26.11.1701`
2. Bản 2 cùng ngày: `tsucwico_26.11.1702_windows-x64-setup.exe`, thẻ `v26.11.1702`

Chuỗi version trong code/manifest = `26.11.1701` (đồng bộ với tên file). Mỗi lần phát hành ghi 1 dòng vào `CHANGELOG.md` theo dạng `26.11.1701 - 17/11/2026 - nội dung thay đổi`.

## 7. Cách truy xuất token theo nền tảng

| Nền tảng | Cách dùng |
|---|---|
| Web (React/Vue/HTML) | Import `tokens/tokens.css` rồi `tokens/products.css`, dùng `var(--primary)`… Đặt `data-theme` + `data-product` trên `<html>` và `data-platform="web"` trên `<body>`. Tiêu đề dùng `var(--font-display)`, nút dùng `var(--radius-control)` |
| Tauri, Electron | Như Web, `data-platform="desktop"` (hoặc `mobile`), thêm `templates/app-ui/app-ui.css` |
| C# (WPF/WinForms) | Parse `design-tokens.json`, gộp đè `products/<id>.json` → nạp vào ResourceDictionary/Theme class |
| Python (PyQt/Tkinter) | Parse hai JSON (nền + sản phẩm) → sinh QSS/style dict |
| C++ (Qt) | Parse hai JSON (nền + sản phẩm) → biến QSS |

Quy trình đổi giao diện:

1. **Chỉ sửa `tokens/design-tokens.json`** (lớp nền) hoặc `tokens/products/<id>.json` (lớp bản sắc: sửa `hue`/`chroma`
   rồi chạy `node scripts/gen-product-palette.mjs <id>`, không sửa tay `colors`).
2. Chạy `node scripts/build-tokens.mjs` để sinh lại `tokens/tokens.css` và `tokens/products.css`.
3. Chạy `node scripts/check-contrast.mjs` và `node scripts/check-products.mjs` - phải đạt toàn bộ.
4. Chạy `./scripts/make-manifest.sh` rồi `./scripts/check-standards.sh`.
5. Tăng phiên bản theo [`VERSIONING.md`](VERSIONING.md) mục 1 - **đổi giá trị một token
   màu ở lớp nền luôn là thay đổi phá vỡ (MAJOR)**, kể cả khi chỉ để sửa lỗi. Thêm sản phẩm mới là MINOR; đổi
   màu của MỘT sản phẩm là MINOR kèm phiếu sang đúng repo đó.
6. Repo con chạy `./scripts/sync-standards.sh` và tự cập nhật ở lần build kế tiếp.

`MUST NOT` sửa tay `tokens.css` / `products.css`. Mọi thay đổi ở đó sẽ bị lần sinh sau ghi đè, và cổng
kiểm sẽ báo lệch.
