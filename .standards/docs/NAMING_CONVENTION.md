# TsuMIND - Quy ước đặt tên thống nhất toàn hệ sinh thái

| Mục | Giá trị |
|---|---|
| Tên tài liệu | TsuMIND Naming Convention (TMNC) |
| Phiên bản | 1.11.0 (mục 6.2 bố cục `<owner>/<repo>` - ADR-0049). 1.10.1 (bộ quy ước `v13.98.1`: mục 21.4 điểm 4 cổng quét thêm `packaging/package.json`, cấu hình Tauri, Homebrew, MSIX, `.desktop`; mã gói trong hằng/trường; miễn trừ theo chuỗi, có hạn - LO-0043). 1.10.0 (bộ quy ước `v13.98.0`: mục 21.4 mã gói và định danh cài đặt `tsudev` → `tsumind` ở bản phát hành kế + bảng theo kênh + cổng `check-ma-goi.py` - phiếu HD-0217). 1.9.2 (bộ quy ước `v13.93.0`: mục 21.2 thêm đường `/.well-known/tsudev/` - phiếu XD-0062). 1.9.1 (bộ quy ước `v13.66.0`: mục 21.3 cảnh báo khi `NAMING_OLD=` rỗng tắt `naming-old.txt` - phiếu KN-0041). 1.9.0 (bộ quy ước `v13.64.0`: mục 21.3 cảnh báo dương tính giả của `NAMING_OLD`, mẫu lookahead, tệp `naming-old.txt` - phiếu KN-0039). 1.8.2 (bộ quy ước `v13.56.0`: mục 21.3 kiểm cổng thật đỏ trước khi nghiệm thu, câu nguồn gốc kèm `<chủ>/<repo>` - phiếu KN-0035). 1.8.1 (bộ quy ước `v13.50.1`: mục 13 trình định dạng dời chú thích, `project.pbxproj` - qulythuchi). 1.8.0 (bộ quy ước `v13.49.0`: mục 13 miễn trừ hẹp nhất, `NAMING_MAX` - phiếu KN-0029). 1.7.0 (bộ quy ước `v13.37.0`: mục 3.3, 11.6 tên/tagline tiếng Anh thành tuỳ chọn - ADR-0021). 1.6.0 (bộ quy ước `v13.33.0`: mục 21.3 tên cũ của sản phẩm và dự án gốc - phiếu HD-0009). 1.5.0 (bộ quy ước `v13.27.0`: mục 21 ưu tiên TsuMIND + `tsumind.com` - phiếu HD-0006). 1.4.0 (bộ quy ước `v13.20.0`: mục 20 định danh kỹ thuật tiếng Anh, team `maintainers` - phiếu TEN1). 1.3.0 (bộ quy ước `v13.15.0`: mục 19 không gian định danh theo ADR-0017; 10.2 thêm loại nhánh `perf`, `sec`). 1.2.0 (bộ quy ước `v12.2.0`: 6.2 thư mục dự án theo ADR-0010). 1.1.1 - `v11.1.1` (14.2 tệp UTF-16) |
| Trạng thái | Bắt buộc áp dụng (Normative) |
| Phạm vi | Mọi dự án, repo, website, ứng dụng, thư viện, script, pipeline thuộc hệ sinh thái TsuMIND |
| Đối tượng | Lập trình viên, kỹ sư DevOps, người viết tài liệu, **và mọi AI agent/coding agent** |
| Ngôn ngữ tài liệu | Tiếng Việt (thuật ngữ kỹ thuật giữ nguyên tiếng Anh) |
| Vị trí chuẩn | `tsumind-org/tsumind-standards` `docs/NAMING_CONVENTION.md`; repo con đọc bản chỉ-đọc ở `.standards/docs/` |
| Đi cùng | [`TSUMIND_MIGRATION.md`](TSUMIND_MIGRATION.md) (kế hoạch chuyển TsuDEV → TsuMIND), [`BRAND_ASSETS.md`](BRAND_ASSETS.md) mục 16 (bộ logo TsuMIND) |

> **Từ khóa bắt buộc.** Các từ **PHẢI / KHÔNG ĐƯỢC** là yêu cầu bắt buộc; **NÊN / KHÔNG NÊN** là khuyến nghị mạnh, chỉ bỏ qua khi có lý do được ghi lại trong PR; **CÓ THỂ** là tùy chọn.

---

## 0. Chỉ thị dành cho AI agent (đọc trước)

Nếu bạn là AI agent hoặc coding agent làm việc trong bất kỳ repo nào của TsuMIND:

1. **PHẢI** đọc toàn bộ tài liệu này trước khi tạo, đổi tên hoặc sửa bất kỳ file, thư mục, định danh, chuỗi hiển thị nào có chứa tên thương hiệu.
2. **KHÔNG ĐƯỢC** tự sáng tạo biến thể tên mới. Chỉ dùng các dạng được liệt kê ở **Mục 3** và **Mục 5**.
3. **PHẢI** chọn dạng viết theo *ngữ cảnh sử dụng* (Mục 5), không chọn theo cảm tính hay theo thói quen.
4. Khi gặp biến thể sai (Mục 4) trong code đang có: nếu nằm trong phạm vi nhiệm vụ thì **sửa luôn**; nếu ngoài phạm vi thì **ghi nhận trong PR** và không lan truyền thêm.
5. Khi không chắc dạng nào đúng: **dừng lại và hỏi chủ dự án**, không đoán.
6. **PHẢI** dùng tên TsuMIND và tên miền `https://tsumind.com`, và đổi tên cũ gặp trong phần đang làm (**Mục 21**).
7. Trước khi hoàn tất nhiệm vụ, **PHẢI** chạy kiểm tra ở Mục 14 và đối chiếu checklist Mục 15.

---

## 1. Mục đích và nguyên tắc nền tảng

### 1.1 Mục đích
Hiện tại cùng một thương hiệu đang xuất hiện dưới nhiều cách viết (`TsuMIND`, `tsumind`, `TSUMIND`, `Tsu MIND`, `TSU MIND`; và với dự án Cwico: `Cwico`, `TsuCWICO`, `TSUCWICO`, `tsuwico`, `Tsu Cwico`, `TSU Cwico`). Điều này gây nhiễu nhận diện thương hiệu, khó tìm kiếm, dễ lỗi khi tự động hóa và làm hệ sinh thái trông thiếu chuyên nghiệp. Tài liệu này quy định **một nguồn sự thật duy nhất** cho việc đặt tên.

### 1.2 Nguyên tắc
| # | Nguyên tắc | Ý nghĩa |
|---|---|---|
| P1 | **Một thương hiệu - một tên chuẩn** | Mỗi thực thể có đúng một tên chuẩn (canonical name). Mọi dạng khác là *dẫn xuất theo ngữ cảnh* hoặc *bị cấm*. |
| P2 | **Dạng viết theo ngữ cảnh** | Hiển thị cho người dùng, định danh trong code, đường dẫn file, biến môi trường… mỗi loại có một kiểu viết cố định. |
| P3 | **Dẫn xuất máy móc được** | Từ tên chuẩn có thể suy ra mọi dạng khác bằng quy tắc, không cần phán đoán. |
| P4 | **Nhất quán xuyên dự án** | Cùng một khái niệm ở repo A và repo B phải đặt tên theo cùng một mẫu. |
| P5 | **Rõ nghĩa, tìm được** | Tên mô tả đúng vai trò; không viết tắt tùy tiện; grep được. |
| P6 | **Ổn định** | Định danh công khai (bundle ID, package name, URL, tên API) không đổi tùy tiện sau khi phát hành. |

---

## 2. Thuật ngữ

| Thuật ngữ | Định nghĩa |
|---|---|
| **Hệ sinh thái** | Toàn bộ sản phẩm, repo, website, tài liệu thuộc thương hiệu TsuMIND. |
| **Tên chuẩn (canonical name)** | Tên thương hiệu duy nhất, đúng chính tả và viết hoa, dùng làm gốc để dẫn xuất. |
| **Slug** | Dạng chữ thường, không dấu, nối bằng `-`, dùng cho repo, URL, thư mục. |
| **Token** | Một từ cấu thành tên. Ví dụ `TsuMIND` gồm hai token: `tsu`, `mind`. |
| **Sản phẩm (product)** | Một dự án độc lập thuộc hệ sinh thái, ví dụ Cwico. |
| **Module** | Thành phần bên trong một sản phẩm (core, ui, cli, updater…). |

---

## 3. Danh mục thương hiệu chuẩn (Brand Registry)

Đây là **nguồn sự thật**. Mọi dự án mới phải được thêm vào bảng này trước khi bắt đầu code.

### 3.1 Thương hiệu gốc

| Thuộc tính | Giá trị chuẩn |
|---|---|
| Tên chuẩn (hiển thị) | **TsuMIND** |
| Cách đọc | "Tsu-Mind" |
| Token cho định danh code | `TsuMind` (PascalCase), `tsuMind` (camelCase), `tsu_mind` (snake_case) |
| Slug | `tsumind` |
| Hằng/biến môi trường | `TSUMIND` |
| Cách viết hoa | `Tsu` viết hoa chữ đầu, `MIND` viết hoa toàn bộ, **liền nhau, không khoảng trắng** |

### 3.2 Sản phẩm: Cwico

| Thuộc tính | Giá trị chuẩn |
|---|---|
| Tên đầy đủ (tiếng Việt) | **Bộ công cụ rà quét và gỡ bỏ phần mềm Windows chuyên sâu** |
| Tên thương hiệu sản phẩm (hiển thị) | **TsuCwico** |
| Tên rút gọn trong ngữ cảnh đã rõ thuộc TsuMIND | **Cwico** |
| Token cho định danh code | `TsuCwico` (Pascal), `tsuCwico` (camel), `tsu_cwico` (snake) |
| Slug | `tsucwico` |
| Hằng/biến môi trường | `TSUCWICO` |
| Dạng đầy đủ kèm hệ sinh thái | `TsuMIND Cwico` (dùng trong văn bản giới thiệu, tiêu đề website, tài liệu) |
| Mô tả ngắn (tagline VI) | Rà quét sâu, gỡ sạch phần mềm Windows. |
| Mô tả ngắn (tagline EN) | Deep scan and thorough uninstall toolkit for Windows. |

> **Quy tắc dùng tên rút gọn.** `Cwico` chỉ được dùng khi ngữ cảnh đã rõ đang nói về sản phẩm này (ví dụ đoạn thứ hai trở đi của một tài liệu). Lần xuất hiện đầu tiên trong mỗi tài liệu, màn hình, trang web PHẢI dùng `TsuCwico` hoặc `TsuMIND Cwico`.

### 3.3 Mẫu đăng ký cho sản phẩm mới

Mỗi sản phẩm mới phải điền đủ bảng sau và được chủ dự án duyệt:

```yaml
product:
  canonical_display: TsuXxxx          # tên thương hiệu sản phẩm
  short_display: Xxxx                 # tên rút gọn (nếu có)
  full_name_vi: "..."                 # tên đầy đủ tiếng Việt, viết hoa chữ cái đầu câu
  full_name_en: "..."                 # tuỳ chọn - chỉ khi có Phase thêm ngôn ngữ (ADR-0021)
  slug: tsuxxxx
  pascal: TsuXxxx
  camel: tsuXxxx
  snake: tsu_xxxx
  env_prefix: TSUXXXX
  tagline_vi: "..."
  tagline_en: "..."                   # tuỳ chọn - chỉ khi có Phase thêm ngôn ngữ (ADR-0021)
```

### 3.4 Danh mục sản phẩm hiện có (chốt 27/11/2026)

Chủ dự án chốt 27/11/2026: tên sản phẩm có tiền tố `Tsu` **viết liền** (`TsuCwico`, không `Tsu Cwico`). Áp dụng ngay cho
mọi văn bản mới; văn bản cũ đổi theo Phase chuyển đổi của từng repo ([`TSUMIND_MIGRATION.md`](TSUMIND_MIGRATION.md) Phase
TM7). Tên không có tiền tố `Tsu` giữ nguyên. Cột cuối là định danh cũ: từ 30/11/2026 (D-16, `TSUMIND_MIGRATION.md` mục 0.4-0.5) **đổi sang dạng TsuMIND** theo quy trình chuyển, giữ bản cầu nối tới TM11. Khoá ký/updater không đổi.

| Sản phẩm | Hiển thị cũ | Hiển thị chuẩn | Slug / repo | Website | Tiền tố env | Định danh cũ → mới (D-16) |
|---|---|---|---|---|---|---|
| Hệ sinh thái | TsuDEV | **TsuMIND** | `tsumind` (repo hiện `tsudev`) | `tsumind.com` | `TSUMIND_` | `com.tsudev.*` → `com.tsumind.*` |
| Cwico | Tsu Cwico | **TsuCwico** | `tsucwico` | `cwico.tsumind.com` | `TSUCWICO_` | winget `tsudev.cwico` → `tsumind.TsuCwico`; `com.tsudev.cwico` → `com.tsumind.cwico` |
| Swico | Tsu Swico | **TsuSwico** | `tsuswico` | `swico.tsumind.com` | `TSUSWICO_` | winget `tsudev.SWICO` → `tsumind.TsuSwico` |
| Contact | Tsu Contact | **TsuContact** | `tsucontact` | `contact.tsumind.com` | `TSUCONTACT_` | Scoop `tsudev-contact` → `tsucontact`; winget `tsudev.TsuContact` → `tsumind.TsuContact` |
| Tramon | Tsu Tramon | **TsuTramon** | `tsutramon` | `tramon.tsumind.com` | `TSUTRAMON_` | winget `tsudev.TrafficMonitor` → `tsumind.TsuTramon`; Scoop `tsudev-trafficmonitor` → `tsutramon` |
| Disk | TsuDisk | **TsuDisk** | `tsudisk` | `disk.tsumind.com` | `TSUDISK_` | winget `tsudev.TsuDisk` → `tsumind.TsuDisk` |
| Files | TsuFiles | **TsuFiles** | `tsufiles` | `files.tsumind.com` | `TSUFILES_` | `com.tsudev.tsufiles` → `com.tsumind.tsufiles`; winget → `tsumind.TsuFiles`; khoá Velopack GIỮ |
| Scan | Tsu Scan | **TsuScan** | `tsuscan` | `scan.tsumind.com` | `TSUSCAN_` | `com.tsudev.tsuscan` → `com.tsumind.tsuscan` |
| Guard | TsuGuard | **TsuGuard** | `tsuguard` | `guard.tsumind.com` | `TSUGUARD_` | - |
| Link (thư viện) | Tsu Link | **TsuLink** | `tsulink` | - | `TSULINK_` | `com.tsudev.tsulink` → `com.tsumind.tsulink` |
| Lotus Share | Lotus Share | Lotus Share | `lotus-share` | `lotus.tsumind.com` | `LOTUS_SHARE_` | `com.tsudev.lotus*` → `com.tsumind.lotus*` |
| Sound Db | Sound Db | Sound Db | `sound-db` | `sound.tsumind.com` | `SOUND_DB_` | `com.tsudev.sounddb` → `com.tsumind.sounddb` |
| Quly Thu Chi | Quly Thu Chi | Quly Thu Chi | `qulythuchi` | `qulythuchi.tsumind.com` | `QULYTHUCHI_` | `com.tsudev.qulythuchi` → `com.tsumind.qulythuchi` |
| La bàn | La bàn | La bàn | `app-la-ban` | `compass.tsumind.com` | `COMPASS_` | `com.tsudev.laban` → `com.tsumind.laban` |
| Giao diện Flutter dùng chung | `tsudev_ui` | `tsumind_ui` | `tsudev-ui-flutter` → `tsumind-ui-flutter` | - | - | `tsudev_ui` → `tsumind_ui`; gói cũ giữ bản cuối re-export |

- Reverse-DNS (D-16): **chỉ thay đoạn `tsudev` bằng `tsumind`**, giữ phần sau (`com.tsudev.tsuscan` → `com.tsumind.tsuscan`,
  `com.tsudev.lotus` → `com.tsumind.lotus`). Sản phẩm mới: `com.tsumind.<slug>`.
- Winget `tsumind.<TênChuẩn>` (`tsumind.TsuCwico`); Scoop/APT/RPM/Homebrew theo slug sản phẩm (`tsucontact`).
- Định danh **đã phát hành** đổi theo [`TSUMIND_MIGRATION.md`](TSUMIND_MIGRATION.md) mục 0.5 (bản cầu nối, chuyển dữ liệu).
  Tới TM11, chỗ còn giữ tên cũ cho cầu nối gắn `TMNC-EXCEPTION`.
- Mảng trò chơi `TsuGameLabs` là thương hiệu riêng, không thuộc bảng này.

---

## 4. Biến thể bị cấm và dạng thay thế

Các dạng dưới đây **KHÔNG ĐƯỢC** xuất hiện trong code, tài liệu, giao diện, metadata, tên repo hoặc tên file mới. Dạng đúng phụ thuộc ngữ cảnh (Mục 5).

### 4.1 Thương hiệu gốc

| Biến thể sai | Lý do | Thay bằng |
|---|---|---|
| `Tsumind` | MIND phải viết hoa | `TsuMIND` (hiển thị) / `TsuMind` (định danh) |
| `tsumind` (trong văn bản hiển thị) | Chữ thường chỉ dùng cho slug | `TsuMIND` |
| `TSUMIND` (trong văn bản hiển thị) | Chỉ dùng cho hằng/biến môi trường | `TsuMIND` |
| `Tsu MIND`, `Tsu Mind` | Có khoảng trắng | `TsuMIND` |
| `TSU MIND`, `TSU Mind` | Có khoảng trắng, sai hoa/thường | `TsuMIND` |
| `Tsu-MIND`, `Tsu_MIND` | Có dấu nối | `TsuMIND` |

### 4.2 Sản phẩm Cwico

| Biến thể sai | Lý do | Thay bằng |
|---|---|---|
| `Cwico` (xuất hiện lần đầu, thiếu tiền tố) | Thiếu nhận diện hệ sinh thái | `TsuCwico` hoặc `TsuMIND Cwico` |
| `TsuCWICO` | Viết hoa sai ở phần sản phẩm | `TsuCwico` |
| `TSUCWICO` (hiển thị) | Chỉ dành cho hằng/biến môi trường | `TsuCwico` |
| `tsuwico` | **Thiếu chữ `c`, sai chính tả** | `tsucwico` (slug) hoặc `TsuCwico` |
| `Tsu Cwico` | Có khoảng trắng | `TsuCwico` |
| `TSU Cwico` | Có khoảng trắng, sai hoa/thường | `TsuCwico` |
| `tsu-cwico` | Tách token bằng dấu nối | `tsucwico` (slug thương hiệu liền) |

> **Ngoại lệ cần chủ dự án duyệt:** nếu repo hiện có đã công khai dưới tên cũ và việc đổi tên làm hỏng liên kết, hãy dùng cơ chế redirect của nền tảng (Mục 16) thay vì xóa tên cũ.

---

## 5. Ma trận dạng viết theo ngữ cảnh

Đây là bảng quan trọng nhất. **Chọn dạng viết dựa vào nơi tên xuất hiện.**

| Ngữ cảnh | Quy tắc | TsuMIND | TsuCwico |
|---|---|---|---|
| Văn bản hiển thị cho người dùng (UI, website, tài liệu, README, store listing) | Tên chuẩn | `TsuMIND` | `TsuCwico` / `TsuMIND Cwico` |
| Tiêu đề phần mềm (title bar, About, splash) | Tên chuẩn | `TsuMIND` | `TsuCwico` |
| Tên repo GitHub, tên thư mục gốc, URL | slug chữ thường | `tsumind` | `tsucwico` |
| Tên repo có hậu tố vai trò | `slug-vaitro` | `tsumind-core` | `tsucwico-cli` |
| Tên file, thư mục thông thường | `kebab-case` | `tsumind-config.json` | `tsucwico-scanner.md` |
| Namespace / package (C#, Kotlin, Java) | PascalCase theo từng cấp | `TsuMind` | `TsuMind.Cwico` |
| Class, struct, enum, interface, type | PascalCase | `TsuMindClient` | `TsuCwicoScanner` |
| Hàm, phương thức, biến (JS/TS, Swift, Kotlin, Java, Dart) | camelCase | `tsuMindVersion` | `scanInstalledApps()` |
| Hàm, biến, module (Python, Rust, Ruby) | snake_case | `tsu_mind_version` | `scan_installed_apps()` |
| Hằng số | SCREAMING_SNAKE_CASE | `TSUMIND_API_URL` | `TSUCWICO_MAX_DEPTH` |
| Biến môi trường | `TSUMIND_` hoặc `TSUCWICO_` + tên | `TSUMIND_ENV` | `TSUCWICO_LOG_LEVEL` |
| Khóa cấu hình (JSON/YAML/TOML) | `snake_case` | `tsumind_env` | `deep_scan` |
| Khóa i18n / localization | `dot.separated.lowercase` | `tsumind.app.name` | `tsucwico.scan.title` |
| CSS class, ID, custom property | `kebab-case`, tiền tố sản phẩm | `.tsumind-header` | `--tsucwico-accent` |
| Tên bảng/cột CSDL | `snake_case`, số nhiều cho bảng | `tsumind_users` | `tsucwico_scan_results` |
| Endpoint API (URL path) | `kebab-case`, số nhiều | `/v1/tsumind/projects` | `/v1/cwico/scan-jobs` |
| Tên sự kiện/analytics | `snake_case` | `tsumind_app_opened` | `tsucwico_scan_completed` |
| Tên file thực thi Windows | PascalCase + `.exe` | `TsuMIND.exe` | `TsuCwico.exe` |
| Bundle ID / Package ID | Reverse-DNS chữ thường | `com.tsumind.app` | `com.tsumind.cwico` |
| Tên Docker image | `slug` | `tsumind/core` | `tsumind/cwico` |

> **Quy tắc viết hoa từ viết tắt trong định danh.** Trong PascalCase/camelCase, `MIND` được xử lý như **một từ thường** (`TsuMind`, `tsuMind`), không viết `TsuMIND` hay `tsuMIND`. Dạng `TsuMIND` chỉ dành cho **văn bản hiển thị**.

### 5.1 Quy tắc dẫn xuất máy móc

Từ tên chuẩn `TsuXxxx`, tách token `tsu` + `xxxx`:

```
display   : TsuXxxx                     (giữ nguyên)
slug      : tsuxxxx                     (chữ thường, nối liền)
pascal    : TsuXxxx
camel     : tsuXxxx
snake     : tsu_xxxx
env       : TSUXXXX_ + TÊN_BIẾN
reverse   : com.tsumind.xxxx            (sản phẩm nằm dưới tên miền hệ sinh thái)
```

---

## 6. Repo, thư mục và file

### 6.1 Repo
- Dạng: `tsumind` cho repo gốc/tổng quan; `tsu<sanpham>` hoặc `tsumind-<sanpham>` cho sản phẩm; **chọn một mẫu duy nhất và áp dụng cho mọi sản phẩm** (xem Mục 17, điểm cần xác nhận).
- Repo phụ trợ: `<slug-sanpham>-<vaitro>` với vai trò thuộc danh sách: `core`, `cli`, `ui`, `api`, `web`, `docs`, `installer`, `updater`, `sdk`, `infra`, `plugins`.
- **KHÔNG** dùng chữ hoa, khoảng trắng, dấu gạch dưới, hoặc tên cá nhân trong tên repo.

Ví dụ đúng: `tsucwico`, `tsucwico-cli`, `tsucwico-docs`, `tsumind-web`.
Ví dụ sai: `TsuCWICO`, `Tsu Cwico`, `tsu_cwico`, `tsuwico`, `Cwico-new`, `cwico-final-v2`.

### 6.2 Thư mục dự án (`~/projects/*`)
- **Từ 24/12/2026 (ADR-0049)**: repo nằm ở `~/projects/<owner>/<repo>`, trùng từng ký tự với tên trên GitHub. Tạo, đổi tên, dời, xoá theo
  [`PROJECTS_LAYOUT.md`](PROJECTS_LAYOUT.md) mục 7. Repo mới đặt tên theo mục 6.1, không bắt buộc tiền tố loại dự án.
- Cây BÊN TRONG repo: [`PROJECT_STRUCTURE.md`](PROJECT_STRUCTURE.md); ví dụ dưới đây chỉ minh hoạ phần trong repo.
- Thư mục con dùng `kebab-case` (ngoại lệ: thư mục quy ước của ngôn ngữ, ví dụ Python package dùng `snake_case`, C# project dùng PascalCase theo namespace).

Cấu trúc khuyến nghị:

```text
tsucwico/
├─ README.md
├─ LICENSE
├─ CHANGELOG.md
├─ CONTRIBUTING.md
├─ docs/
│  ├─ naming-convention.md         # liên kết/bản sao quy ước này
│  └─ architecture.md
├─ src/
│  ├─ TsuMind.Cwico.Core/          # C#: tên project = namespace
│  └─ TsuMind.Cwico.Cli/
├─ tests/
├─ scripts/
└─ .github/
   └─ workflows/
```

### 6.3 File
| Loại file | Quy tắc | Ví dụ |
|---|---|---|
| Tài liệu Markdown thường | `kebab-case.md` | `scan-engine-design.md` |
| Tài liệu chuẩn của repo | `UPPERCASE.md` | `README.md`, `LICENSE`, `CHANGELOG.md`, `CONTRIBUTING.md` |
| Source theo ngôn ngữ | Theo quy ước ngôn ngữ (Mục 8) | `ScanEngine.cs`, `scan_engine.py`, `scan-engine.ts` |
| Script shell/PowerShell | `kebab-case` + đuôi đúng | `build-release.ps1`, `clean-cache.sh` |
| File cấu hình | `kebab-case` hoặc theo công cụ | `tsucwico.config.json`, `.editorconfig` |
| Workflow CI | `kebab-case.yml` | `build-windows.yml`, `release-testflight.yml` |
| Tài nguyên (ảnh, icon) | `kebab-case`, mô tả + kích thước | `tsucwico-logo-512.png` |
| File phát hành (artifact) | `<TênChuẩn>-<phiênbản>-<nềntảng>.<đuôi>` | `TsuCwico-1.2.0-win-x64.exe` |

**KHÔNG** dùng khoảng trắng, ký tự có dấu tiếng Việt, hoặc hậu tố mơ hồ (`final`, `new`, `copy`, `v2`, `backup`) trong tên file.

---

## 7. Đặt tên trong code (nguyên tắc chung)

### 7.1 Quy tắc chung
1. Tên viết bằng **tiếng Anh**, không dấu, không viết tắt khó hiểu. Chấp nhận các từ viết tắt phổ biến: `id`, `url`, `api`, `ui`, `db`, `cli`, `io`, `ctx`, `cfg`.
2. Tên phải **mô tả mục đích**, không mô tả kiểu dữ liệu (`installedApps` thay vì `list1`, `appArray`).
3. Hàm đặt bằng **động từ**: `scanRegistry`, `removeLeftoverFiles`.
4. Biến boolean bắt đầu bằng `is`, `has`, `can`, `should`: `isElevated`, `hasLeftovers`.
5. Tập hợp dùng **số nhiều**: `installedApps`; phần tử đơn dùng số ít: `installedApp`.
6. **Không** nhúng tên thương hiệu vào tên hàm/biến nội bộ nếu namespace/module đã thể hiện sẵn (`TsuMind.Cwico.Scanner` thay vì `TsuCwicoScanner` bên trong namespace `TsuMind.Cwico`). Chỉ gắn tiền tố thương hiệu cho **định danh công khai** hoặc **dùng ngoài phạm vi module** (biến môi trường, tên bảng, tên sự kiện, CSS, khóa i18n).
7. Không dùng tên gây nhầm với thương hiệu bên thứ ba.

### 7.2 Mẫu đặt tên theo loại

| Loại | Mẫu | Ví dụ |
|---|---|---|
| Class dịch vụ | `<DanhTừ><VaiTrò>` | `RegistryScanner`, `LeftoverCleaner` |
| Interface | `I` + PascalCase (C#/Java) / PascalCase không tiền tố (Swift, TS ưu tiên) | `IUninstaller` |
| Enum | PascalCase số ít; giá trị PascalCase (C#/Swift) hoặc SCREAMING_SNAKE (Python/TS) | `ScanMode.Deep` |
| Exception/Error | `<Mô tả>Exception` / `<Mô tả>Error` | `RegistryAccessException` |
| Test | `<Đơn vị>Tests` + tên hành vi | `ScannerTests.ReturnsEmptyWhenNoApps` |
| Thư viện nội bộ | `tsumind-<chứcnăng>` | `tsumind-logging` |

---

## 8. Quy ước theo ngôn ngữ

| Ngôn ngữ | Namespace/Package | Class/Type | Hàm/Phương thức | Biến/Tham số | Hằng | File |
|---|---|---|---|---|---|---|
| **C# / .NET** | `TsuMind.Cwico.Core` | PascalCase | PascalCase | camelCase; field riêng `_camelCase` | PascalCase hoặc `SCREAMING` cho `const` công khai theo nhóm | `PascalCase.cs` |
| **PowerShell** | Module `TsuMind.Cwico` | n/a | `Verb-TsuCwicoNoun` | `$camelCase` | `$script:UPPER` | `kebab-case.ps1` |
| **Python** | `tsumind_cwico` | PascalCase | snake_case | snake_case | SCREAMING_SNAKE | `snake_case.py` |
| **TypeScript/JS** | `@tsumind/cwico-*` (npm scope) | PascalCase | camelCase | camelCase | SCREAMING_SNAKE | `kebab-case.ts` (component React: `PascalCase.tsx`) |
| **Swift** | Module `TsuMindCwico` | PascalCase | camelCase | camelCase | camelCase (`static let`) | `PascalCase.swift` |
| **Kotlin/Java (Android)** | `com.tsumind.cwico.*` (chữ thường) | PascalCase | camelCase | camelCase | SCREAMING_SNAKE | `PascalCase.kt` |
| **Dart/Flutter** | `tsumind_cwico` | PascalCase | camelCase | camelCase | camelCase / `kPrefix` không dùng; ưu tiên camelCase | `snake_case.dart` |
| **Shell/Bash** | n/a | n/a | `snake_case` | `snake_case`; biến export `UPPER` | UPPER | `kebab-case.sh` |
| **SQL** | n/a | n/a | n/a | `snake_case` | n/a | `NNN_mota_ngan.sql` |

Ví dụ PowerShell cho cmdlet công khai: `Get-TsuCwicoLeftover`, `Invoke-TsuCwicoScan`.

---

## 9. Định danh phân phối và hệ thống

| Hạng mục | Quy tắc | Ví dụ |
|---|---|---|
| Bundle ID iOS/macOS | `com.tsumind.<sanpham>` chữ thường | `com.tsumind.cwico` |
| Application ID Android | Như trên | `com.tsumind.cwico` |
| Windows Product Name (metadata `.exe`) | Tên chuẩn hiển thị | `TsuCwico` |
| Windows Company Name | `TsuMIND` | `TsuMIND` |
| Windows File Description | Tên đầy đủ tiếng Việt hoặc tagline | xem Mục 11 |
| Thư mục cài đặt | `%ProgramFiles%\TsuMIND\TsuCwico` | |
| Dữ liệu người dùng | `%AppData%\TsuMIND\TsuCwico` | |
| Registry key | `HKCU\Software\TsuMIND\TsuCwico` | |
| Tên Windows Service | `TsuCwicoService` | |
| Tên file log | `tsucwico-YYYYMMDD.log` | `tsucwico-20261127.log` |
| Mutex / pipe name | `TsuMIND.TsuCwico.<mục đích>` | `TsuMIND.TsuCwico.SingleInstance` |
| URL scheme / deep link | `tsucwico://` | |
| Tên miền/đường dẫn web | slug chữ thường | `tsumind.<tên-miền>/cwico` |

> Định danh công khai (bundle ID, Application ID, URL scheme, tên service) chỉ đổi khi chủ dự án phê duyệt vì ảnh hưởng cập nhật, dữ liệu người dùng và chữ ký. Đợt TsuDEV → TsuMIND đã được duyệt (D-16, 30/11/2026), làm theo `TSUMIND_MIGRATION.md` mục 0.5.

---

## 10. CI/CD, release và phiên bản

### 10.1 Pipeline
| Hạng mục | Quy tắc | Ví dụ |
|---|---|---|
| Tên workflow (`name:` trong YAML) | Tiếng Anh, Title Case, có tên sản phẩm | `TsuCwico - Build Windows` |
| Tên job/step | `kebab-case` cho `id`, mô tả rõ cho `name` | `id: build-win-x64` |
| Secrets / Variables | `TSUMIND_` hoặc `TSUCWICO_` + mô tả, SCREAMING_SNAKE | `TSUCWICO_SIGNING_CERT_BASE64` |
| Tên artifact | Như Mục 6.3 | `TsuCwico-1.2.0-win-x64` |
| Cấu hình Codemagic/Xcode Cloud | Tên workflow `tsucwico-<nềntảng>-<mụcđích>` | `tsucwico-ios-testflight` |

### 10.2 Git
| Hạng mục | Quy tắc | Ví dụ |
|---|---|---|
| Nhánh chính | `main` | |
| Nhánh làm việc | `<máy>/<loại>/<mô-tả-kebab>` với máy ∈ `dell`, `lm`, `vp` (ADR-0048; phiên cloud `claude/...`, nhánh mở trước 24/12/2026 giữ tên), loại ∈ `feat`, `fix`, `docs`, `chore`, `refactor`, `test`, `ci`, `release`, `perf`, `sec` (mục 19) | `dell/feat/deep-registry-scan` |
| Commit | Conventional Commits, tiếng Anh, thì hiện tại | `feat(scanner): add leftover folder detection` |
| Scope commit | Tên module viết thường | `scanner`, `ui`, `installer` |
| Tag phát hành | `v` + SemVer | `v1.2.0`, `v1.3.0-beta.1` |
| Tiêu đề PR | Giống commit | |
| Nhãn issue | `kebab-case` | `good-first-issue`, `needs-triage` |

Nếu commit/PR nhắc đến thương hiệu, phải dùng dạng hiển thị chuẩn (`TsuMIND`, `TsuCwico`).

---

## 11. Nội dung giới thiệu, mô tả và tài liệu

### 11.1 Quy tắc ngôn ngữ và giọng văn
- Tên thương hiệu viết **đúng nguyên dạng ở mọi vị trí**: đầu câu, giữa câu, tiêu đề. **KHÔNG** tự động viết hoa toàn bộ hay hạ chữ thường (kể cả khi dùng CSS `text-transform` hay hàm đổi hoa/thường cho tiêu đề; phải loại tên thương hiệu khỏi phép đổi).
- Tên đầy đủ tiếng Việt viết **hoa chữ cái đầu câu**, không viết hoa từng từ: "Bộ công cụ rà quét và gỡ bỏ phần mềm Windows chuyên sâu".
- Thuật ngữ nước ngoài giữ nguyên: Windows, GitHub, TestFlight, App Store.
- Văn phong: rõ ràng, chuyên nghiệp, trung tính; tránh khẩu ngữ, tránh tuyên bố tuyệt đối không kiểm chứng ("tốt nhất", "100% sạch").

### 11.2 Khối giới thiệu chuẩn (boilerplate)

**Tiếng Việt - dạng ngắn (1 câu):**
> **TsuCwico** là bộ công cụ rà quét và gỡ bỏ phần mềm Windows chuyên sâu thuộc hệ sinh thái **TsuMIND**.

**Tiếng Việt - dạng đầy đủ (đoạn mở đầu README/website):**
> **TsuCwico** (tên đầy đủ: *Bộ công cụ rà quét và gỡ bỏ phần mềm Windows chuyên sâu*) giúp rà quét ứng dụng đã cài, phát hiện và dọn dẹp tệp, thư mục, mục registry còn sót lại, giúp giải phóng dung lượng ổ đĩa. Dự án thuộc hệ sinh thái **TsuMIND**.

**English - short:**
> **TsuCwico** is a deep scan and uninstall toolkit for Windows, part of the **TsuMIND** ecosystem.

> Mô tả tính năng trong boilerplate phải khớp thực tế sản phẩm; người phụ trách cập nhật khi tính năng thay đổi.

### 11.3 Khối ghi chú cuối tài liệu/README
```markdown
---
© TsuMIND. Thuộc hệ sinh thái TsuMIND.
```

### 11.4 Mẫu README tối thiểu
```markdown
# TsuCwico

> Bộ công cụ rà quét và gỡ bỏ phần mềm Windows chuyên sâu - thuộc hệ sinh thái TsuMIND.

## Giới thiệu
## Tính năng
## Yêu cầu hệ thống
## Cài đặt
## Sử dụng
## Phát triển
## Quy ước đặt tên
Xem [TSUMIND_NAMING_CONVENTION.md](docs/naming-convention.md).
## Giấy phép
```

### 11.5 Header file mã nguồn (tùy chọn nhưng nên thống nhất)
```text
// TsuMIND - TsuCwico
// <Mô tả ngắn vai trò của file>
```

### 11.6 Metadata gói/ứng dụng
| Trường | Giá trị |
|---|---|
| `name` (package.json, pyproject…) | slug hoặc scope (`tsucwico`, `@tsumind/cwico-core`) |
| `displayName` / `title` | `TsuCwico` |
| `description` | Tagline VI (ADR-0021); thư viện/gói dành cho lập trình viên trên kho công khai (npm, crates.io, pub.dev) dùng tagline EN |
| `author` / `publisher` / `company` | `TsuMIND` |
| `homepage`, `repository` | URL slug chuẩn |

---

## 12. Ví dụ đối chiếu đúng/sai

| Tình huống | ❌ Sai | ✅ Đúng |
|---|---|---|
| Tiêu đề trang web | `TSU Cwico - Gỡ phần mềm` | `TsuCwico - Gỡ bỏ phần mềm Windows chuyên sâu` |
| Tên repo | `TsuCWICO`, `tsuwico` | `tsucwico` |
| Biến môi trường | `tsucwico_log` | `TSUCWICO_LOG_LEVEL` |
| Class C# | `TsuCWICOScanner` | `TsuCwicoScanner` hoặc `Scanner` trong `TsuMind.Cwico` |
| Namespace | `Tsumind.CWICO` | `TsuMind.Cwico` |
| Tên file thực thi | `tsu cwico.exe` | `TsuCwico.exe` |
| Khóa i18n | `TSU_CWICO_TITLE` | `tsucwico.app.title` |
| Văn bản UI | `Chào mừng đến với TSU MIND` | `Chào mừng đến với TsuMIND` |
| Bundle ID | `com.TsuMIND.TsuCWICO` | `com.tsumind.cwico` |
| Tên artifact | `cwico_final_v2.exe` | `TsuCwico-1.2.0-win-x64.exe` |
| Hàm | `DoStuff()`, `scan1()` | `ScanInstalledApps()` |

---

## 13. Ngoại lệ được phép

Chỉ các trường hợp sau được giữ nguyên tên không theo quy ước:
1. Tên do **bên thứ ba** quy định (tên API, tên thư viện, khóa registry hệ điều hành, tên file hệ thống).
2. **Tương thích ngược** đã phát hành công khai (định danh bất biến ở Mục 9, dữ liệu người dùng cũ, URL đã phát hành) - phải có cơ chế redirect/migration.
3. **Trích dẫn nguyên văn** (changelog lịch sử, issue cũ, tài liệu trích dẫn).
4. Tên **bắt buộc** do kho ứng dụng/nền tảng áp đặt (khi tên chuẩn đã bị chiếm): phải được chủ dự án phê duyệt và ghi lại trong Brand Registry.

Mọi ngoại lệ **PHẢI** ghi chú ngay tại vị trí đó bằng comment ngắn:
```text
// TMNC-EXCEPTION: tên do Windows quy định, không đổi.
```

Ngoại lệ theo **cả tệp/thư mục** (lịch sử bàn giao, changelog, chữ hợp đồng chờ bộ quy ước đổi) khai ở `allowlist-legacy.txt`
gốc repo, mỗi dòng một mẫu đầu dòng khớp `<tệp>:<số dòng>:`:

- Mẫu là **GNU grep BRE**: nhóm/lựa chọn viết `^\(lib\|test\)/`, lặp `\+`. Viết kiểu ERE `^(lib|test)/` là BRE hợp lệ nhưng
  khớp chữ nguyên văn - miễn trừ không có tác dụng (cổng in cảnh báo).
- Mẫu sai cú pháp BRE (vd. `\(` không đóng) làm `scripts/check-naming.sh` thoát **2** (fail-closed). Trước v10.10.0 cổng nuốt
  lỗi này và báo `OK` giả (phiếu TM7X) - repo có cổng chép từ bản cũ PHẢI đồng bộ lại `scripts/check-naming.sh`.
- Cổng quét cả tệp mới chưa commit (`git grep --untracked`, vẫn tôn trọng `.gitignore`).
- **Miễn trừ hẹp nhất có thể** (phiếu KN-0029): theo dòng (`TMNC-EXCEPTION`) > theo tệp (`allowlist-legacy.txt`) > theo mẫu nội
  dung. Allowlist theo tệp CHỈ cho tài liệu lịch sử. `MUST NOT` viết mẫu allowlist "giữ mọi dòng chứa định danh vĩnh viễn" (vd.
  `^[^:]*:[0-9]*:.*tsudev_pro` cho SKU cửa hàng): nó che luôn vi phạm thật trên CÙNG dòng (dòng có cả `tsudev_pro` và `<app>.tsudev.com`
  vẫn qua). Định danh vĩnh viễn trong mã ⇒ `TMNC-EXCEPTION` tại từng dòng (chú thích cuối dòng). Trình định dạng hay tách dòng/dời
  chú thích (`dart format`) ⇒ cách chắc nhất là gom chuỗi vào MỘT hằng có chú thích trên cùng dòng (qulythuchi). Tệp công cụ tự xoá chú
  thích khi lưu (Xcode `project.pbxproj`) ⇒ allowlist theo `<tệp>:<số dòng>:`, không theo định danh.
- Ô bảng Markdown có ký tự `|` nguyên văn: trong mẫu viết `.` thay `|` (BRE coi `|` là chữ thường nên cổng cảnh báo nhầm kiểu ERE; `.` khớp mọi ký tự - chấp nhận được vì mẫu
  đã neo `<tệp>:<số dòng>:` ở đầu).
- Cổng mặc định in 50 dòng vi phạm đầu, vượt thì in thêm số dòng theo tệp; `NAMING_MAX=0` in hết để dọn một lượt.

---

## 14. Kiểm tra tự động

### 14.1 Quét biến thể bị cấm (grep)

```bash
# Chạy ở thư mục gốc repo. Kết quả rỗng = đạt.
grep -RInE --exclude-dir={.git,node_modules,build,dist,bin,obj,.venv} \
  -e '\bTsumind\b' \
  -e '\bTsu[ _-]MIND\b' \
  -e '\bTSU[ _-]?MIND\b' \
  -e '\bTsuCWICO\b' \
  -e '\bTSU[ _-]?CWICO\b' \
  -e '\bTsu[ _-]Cwico\b' \
  -e '\btsuwico\b' \
  -e '\btsu-cwico\b' \
  . | grep -v 'TMNC-EXCEPTION'
```

> Lưu ý: dòng `TSUMIND_...` / `TSUCWICO_...` (biến môi trường, hằng) là **hợp lệ** nên mẫu trên dùng ranh giới từ `\b` và loại trừ hậu tố `_`; nếu công cụ báo nhầm, kiểm tra thủ công theo Mục 5.

### 14.2 Tích hợp CI
- Thêm bước **naming-lint** vào workflow `pull_request`, chạy lệnh ở 14.1 và **làm fail build** khi có kết quả.
- Lệnh 14.1 (và `git grep -I`) bỏ qua tệp UTF-16 (`.rc`, `.reg`, `.ini` Windows) vì coi là nhị phân. Cổng chuẩn
  `scripts/check-naming.sh` (từ `v11.1.1`) chuyển mã tệp UTF-16 có BOM sang UTF-8 rồi quét cùng mẫu; chuyển mã lỗi ⇒ thoát 2.
  Repo có `.rc` `MUST` dùng cổng này, không dùng lệnh grep tay (`TSUMIND_MIGRATION.md` 0.6.4).
- Dùng `.editorconfig` và linter của ngôn ngữ (Roslyn analyzers, ESLint `naming-convention`, `ruff`/`pylint`, SwiftLint, ktlint, `dart analyze`) để ép quy ước chữ hoa/thường trong code.
- Thêm `CODEOWNERS` cho file Brand Registry và tài liệu này.

### 14.3 Quy ước ESLint mẫu (TypeScript)
```json
{
  "rules": {
    "@typescript-eslint/naming-convention": [
      "error",
      { "selector": "default", "format": ["camelCase"] },
      { "selector": "typeLike", "format": ["PascalCase"] },
      { "selector": "variable", "modifiers": ["const", "global"], "format": ["UPPER_CASE", "camelCase"] }
    ]
  }
}
```

---

## 15. Checklist trước khi mở PR

- [ ] Mọi tên thương hiệu trong văn bản hiển thị là `TsuMIND` / `TsuCwico` (không khoảng trắng, đúng hoa/thường).
- [ ] Repo, thư mục, URL dùng slug chữ thường đúng mẫu.
- [ ] Định danh code đúng kiểu theo ngôn ngữ; `MIND` được xử lý là `Mind` trong PascalCase/camelCase.
- [ ] Biến môi trường, hằng, secret dùng tiền tố `TSUMIND_` / `TSUCWICO_`.
- [ ] Không có biến thể bị cấm ở Mục 4 (đã chạy lệnh Mục 14.1).
- [ ] Tên hàm là động từ, tên biến mô tả rõ, boolean có tiền tố `is/has/can/should`.
- [ ] Tên file/artifact không chứa `final`, `new`, `copy`, `v2`.
- [ ] Nội dung giới thiệu/mô tả dùng đúng boilerplate Mục 11.
- [ ] Định danh công khai không bị đổi ngoài phê duyệt.
- [ ] Ngoại lệ (nếu có) đã gắn `TMNC-EXCEPTION` và nêu lý do trong PR.

---

## 16. Quy trình đổi tên/di chuyển hệ thống cũ (migration)

Áp dụng cho các repo/thư mục/website đang dùng tên sai (ví dụ `TsuCWICO`, `tsuwico`, `Tsu Cwico`).

| Bước | Hành động |
|---|---|
| 1 | Kiểm kê: chạy lệnh Mục 14.1 và liệt kê mọi vị trí dùng tên cũ (code, tài liệu, CI, website, store, metadata). |
| 2 | Chốt tên đích trong Brand Registry (Mục 3). |
| 3 | Đổi tên repo trên nền tảng (GitHub tự redirect URL cũ); cập nhật remote cục bộ: `git remote set-url origin <url-mới>`. |
| 4 | Đổi tên thư mục cục bộ trong `~/projects/*` cho trùng slug repo. |
| 5 | Sửa nội dung: tên hiển thị, định danh code, cấu hình CI, secrets (tạo secret mới theo tiền tố chuẩn, xóa secret cũ sau khi pipeline xanh). |
| 6 | Website: đặt redirect 301 từ URL cũ sang URL mới; cập nhật `canonical`, `sitemap`, `og:title`. |
| 7 | Định danh bất biến (bundle ID, service name…): **không đổi** trừ khi có phê duyệt; nếu đổi, có kế hoạch migrate dữ liệu người dùng. |
| 8 | Ghi vào `CHANGELOG.md`: "Chuẩn hóa tên theo TsuMIND Naming Convention v1.0.0". |
| 9 | Chạy lại kiểm tra Mục 14 và checklist Mục 15 trước khi gộp PR. |

Nên tách việc đổi tên thành **PR riêng**, không trộn với thay đổi tính năng, để dễ review và dễ hoàn tác.

---

## 17. Các điểm đã chốt (27/11/2026)

| # | Điểm | Đã chốt |
|---|---|---|
| 1 | Dạng viết tên sản phẩm | `Tsu` + từ viết hoa chữ đầu, viết liền: `TsuCwico`, `TsuSwico`, `TsuTramon` |
| 2 | Mẫu tên repo sản phẩm | `tsu<sanpham>` (đúng mẫu đang chạy: `tsucwico`, `tsuswico`, `tsufiles`); repo phụ trợ `<slug>-<vaitro>` |
| 3 | Namespace | `TsuMind.<SanPham>` (C#: `TsuMind.Cwico`); đổi trong phiếu TM7 của repo (30/11/2026) |
| 4 | Reverse-DNS | `com.tsumind.<...>`: định danh cũ chỉ thay đoạn `tsudev` (D-16, 30/11/2026, thay bản 27/11) |
| 5 | Tên đầy đủ và tagline | Mỗi repo tự điền mẫu Mục 3.3 vào tài liệu brand của mình, chủ dự án duyệt trong PR |
| 6 | Tên miền và URL | `tsumind.com`; sản phẩm ở subdomain một cấp `<sanpham>.tsumind.com` (không dùng `tsumind.com/<sanpham>`); `tsudev.com` chuyển hướng 301 vĩnh viễn |

## 19. Không gian định danh (ADR-0017, 03/12/2026)

Mỗi định danh dùng để gọi, tra hoặc liên kết PHẢI có khuôn, nơi cấp, phạm vi duy nhất và cổng kiểm. Định danh tự đoán số (như mã phiếu
trước ADR-0017) là nguồn trùng - sự cố `HD7`. Số liệu rà toàn `~/projects` 03/12/2026: ADR-0017 mục 1.

### 19.1. Bảng không gian

| Không gian | Khuôn | Nơi cấp | Duy nhất trong | Cổng | Bảo mật |
|---|---|---|---|---|---|
| Mã phiếu | `<LOAI>-<NNNN>`; phiếu con `<LOAI>-<NNNN>.<repo>`; mã tạm `<LOAI>-T<XXXX>`; tệp `logs/handover/YYYYMMDD_<MÃ>_<chu-de>.md` | `tsu-phieu moi` (sổ máy + `flock` + đối chiếu `~/projects` + AKB) | Toàn hệ | 5k `check-phieu.sh` (TRƯỢT) | Mục 19.2 |
| LOAI phiếu | `BG`, `DP`, `HD`, `KN`, `LO`, `NM`, `RS`, `WEB`, `XD`, `XK` | PR sửa ADR-0017 mục 2.2 + `tsu-phieu.py` | Toàn hệ | 5k (LOAI lạ ⇒ TRƯỢT) | - |
| Phase | `## Phase <id> - <tên>`; Phase xử lý phiếu: `<id>` = mã phiếu; còn lại `P<n>` tăng dần; id cũ giữ nguyên | Phiên lập PLAN | `docs/PLAN.md` của repo | 5k (trùng ⇒ LƯU Ý) | Không tên khách hàng/dữ liệu cá nhân trong tên Phase |
| ADR | `docs/adr/NNNN-<chu-de-kebab>.md`, số 4 chữ số | `tsu-phieu adr-so` - số lớn nhất trên MỌI nhánh local + remote + 1 (không `ls \| tail` trên nhánh đang đứng) | Repo | 5k (trùng số trong cây ⇒ TRƯỢT) | Như chủ đề phiếu |
| Nhánh git | `<loại>/<mô-tả-kebab>`, loại ∈ mục 10.2 + `perf`, `sec`; nhánh theo Phase `<loại>/<id-phase>-<mô-tả>` (vd. `docs/hd-0042-so-dang-ky`) | Phiên mở nhánh | Repo (không dùng lại tên nhánh đã gộp cho việc khác) | 5k: `GITHUB_HEAD_REF` lệch ⇒ LƯU Ý | Tên nhánh công khai ở repo public - như chủ đề phiếu |
| Tag | Sản phẩm/bộ quy ước `v<SemVer>`; triển khai `deploy-YYYY.MM.DD.N` | Workflow phát hành | Repo | 5b (thẻ phát hành) | Tag **không bao giờ** dời hay dùng lại (updater, checksum, chữ ký trỏ vào tag) |
| Tệp bí mật máy | Tầng 1 `~/.config/tsumind/<nen-tang>-<tai-khoan>-<nhom-quyen>.env`; tầng 2 `<repo>-<nen-tang>.env` (ADR-0003) | Chủ dự án tạo | Máy | Sổ hạn `so-han.py` | Tên tệp không chứa `token`/`secret`/giá trị; quyền 600, thư mục 700 |
| Biến bí mật | `UPPER_SNAKE`: `<NEN_TANG>_<VAI_TRO>` (vd. `CLOUDFLARE_API_TOKEN`, `RESEND_API_KEY`); GitHub Secret cùng tên | Chủ dự án / `tsu-kv` | Repo hoặc tệp `.env` | gitleaks + hook `noleak-guard` | Tên biến được ghi trong tài liệu, giá trị KHÔNG BAO GIỜ |
| ID AKB | `<LOAI>-YYYYMMDD-HHMM-<4 hex>-<slug>` | `akb new` | Toàn hệ | `akb` | `KNOWLEDGE_BASE.md` (không bí mật/dữ liệu cá nhân) |
| Tên phiên agent | Do harness đặt (vd. `<repo>-<n>`) | Harness | Một thời điểm | - | Chỉ để nhắn; phiếu ghi **repo**, không lấy tên phiên làm khoá tra cứu |
| Repo, thư mục, tệp, mã nguồn | Mục 6, 7, 8, 9 | Mục 3.3 (sản phẩm mới) | Org / repo | `check-naming.sh` (mục 14) | Tên không chứa khoảng trắng (trừ tài sản vendor giữ nguyên tên gốc) |

### 19.2. Bảo mật tên phiếu, nhánh, Phase, ADR

Repo public ⇒ các tên này là thông tin công khai. Phần chủ đề chỉ `[a-z0-9]` nối bằng `-`, ≤ 60 ký tự, không ký tự điều khiển/`..`/`/`;
không tên loại bí mật, không chuỗi giống khoá/ngẫu nhiên, không IP, tên máy, tên người, khách hàng, dữ liệu cá nhân. Số tuần tự không mã
hoá thông tin nội bộ (ngày giờ, người gửi, repo private). Chi tiết + danh sách từ cấm: ADR-0017 mục 2.5.

### 19.3. Cách dùng nhanh

```bash
tsu-phieu moi KN bay-wsl-cham --repo ~/projects/tsudev-standards/tsudev-standards --tao   # cấp KN-NNNN + tạo tệp
tsu-phieu moi DP quy-uoc-moi --con tsufiles,tsuguard                                      # phiếu cha + mã phiếu con
tsu-phieu tam KN                     # máy không có sổ ⇒ mã tạm; về máy agent: tsu-phieu chinh-thuc <tệp>
tsu-phieu kiem                       # cổng 5k tại repo hiện tại
tsu-phieu don --kiem                 # chạy thử dọn phiếu đóng > 30 ngày; --xoa để xoá thật (ghi DA-DON.tsv + SHA)
tsu-phieu adr-so                     # số ADR kế tiếp trên mọi nhánh
tsu-phieu tra HD-0042                # tra mã (cấp, bí danh, đã dọn kèm lệnh git show)
```

## 20. Định danh kỹ thuật hiển thị ra ngoài: tiếng Anh (phiếu TEN1, 04/12/2026)

Văn bản, tài liệu, giao diện tiếng Việt giữ nguyên (người đọc là người Việt). Mục này CHỈ áp cho **định danh kỹ thuật** mà nền tảng
hiển thị ra ngoài hoặc mã/cấu hình tham chiếu: team, ruleset, GitHub Environment, nhãn issue/PR, id job workflow, tài nguyên đám mây
(bucket, Worker, project, zone record), định danh gói.

- `MUST` tiếng Anh, `kebab-case` (hoặc khuôn riêng của nền tảng, vd. định danh gói `com.tsumind.<x>`), theo quy
  ước phổ biến của nền tảng; phạm vi một sản phẩm thì gắn tên sản phẩm ở đầu.
- `MUST NOT` tự đặt định danh mới bằng tiếng Việt bỏ dấu (`chu-so-huu`, `nguoi-duyet`, `main-bao-ve`, `ban-quyen-...`). Gặp tên cũ dùng
  chung ⇒ ghi phiếu cho phiên điều phối, không tự đổi (đổi tên team/ruleset làm CODEOWNERS/cổng gãy im lặng).
- Định danh đã công bố mà đổi sẽ gãy người dùng (tên repo, tag, URL updater, khoá cấu hình đã phát hành, tên tệp script trong gói đồng
  bộ) giữ nguyên - quy tắc này chỉ áp cho định danh mới và các đợt đổi có kế hoạch như 20.2.

- Đường dẫn URL của website sản phẩm và nhãn giao diện: [`URL_AND_UI_TERMS.md`](URL_AND_UI_TERMS.md) (ADR-0045).

### 20.1. Tên chuẩn

| Loại | Tên chuẩn | Không dùng |
|---|---|---|
| Team người duyệt code owner toàn org | `maintainers` (`@tsumind-org/maintainers`) | `chu-so-huu` |
| Team theo sản phẩm | `<san-pham>-maintainers` (vd. `tsutmylink-maintainers`) | `<san-pham>-chu-so-huu` |
| Team chuyên trách | `security`, `release-managers` | `bao-mat`, `nguoi-phat-hanh` |
| Ruleset | `main-protection`, `release-tags`, `release-tags-admin-only` | `Bảo vệ main`, `main-bao-ve`, `Tag phát hành ...` |
| GitHub Environment | `production`, `staging`, `preview` | `san-xuat`, `thu-nghiem` |
| Nhãn | `bug`, `security`, `dependencies`, `needs-owner`, `release` | `loi`, `can-chu-du-an` |

### 20.2. Đổi team `chu-so-huu` → `maintainers` (chuyển tiếp)

Tạo team MỚI (không đổi slug team cũ: CODEOWNERS trỏ slug cũ sẽ báo `Unknown owner` im lặng tới khi sửa) cùng thành viên + quyền repo
của team cũ; KHÔNG thêm tài khoản agent (team này là người duyệt code owner - SECURITY_BASELINE 12.5). Trong thời gian chuyển tiếp cổng
5c và hàng đợi phê duyệt nhận cả hai tên; cổng bản quyền miễn trừ cặp `["@tsumind-org/chu-so-huu", "@tsumind-org/maintainers"]` (mẫu
`templates/ban-quyen/ban-quyen.example.json`). Từng repo đổi CODEOWNERS (+ `doi_ten_duoc_phep` trong `config/ban-quyen.json`) theo
phiếu con; khi `codeowners/errors` mọi repo sạch và không còn chỗ trỏ tên cũ ⇒ gỡ team cũ, bỏ tên cũ khỏi cổng ở bản MINOR kế.

## 21. Ưu tiên: tên TsuMIND và tên miền `https://tsumind.com` (chủ dự án 04/12/2026, phiếu HD-0006)

Hệ sinh thái TsuDEV đã đổi thành **TsuMIND**. Mọi lập trình viên và agent **PHẢI** làm theo mục này ở mọi dự án, phần mềm, công cụ, app.

1. **Nội dung mới** chỉ dùng tên TsuMIND, `https://tsumind.com`, `<sanpham>.tsumind.com`, org `tsumind-org`, định danh `com.tsumind.<slug>`.
   **KHÔNG ĐƯỢC** thêm `TsuDEV`, `tsudev` hay liên kết `tsudev.com` mới.
2. **Gặp tên cũ** trong phần đang sửa thì đổi ngay trong cùng PR: giao diện, website, README, tài liệu, chú thích mã, hồ sơ cửa hàng.
3. **Repo còn tên cũ** thì mở Phase dọn tên và làm trước tính năng mới. Chỉ lỗi bảo mật mức cao và lỗi chặn người dùng được đi trước.
4. **Cả siêu dữ liệu ngoài git**: trang chủ, mô tả, nhãn của repo GitHub, hồ sơ org, hồ sơ cửa hàng.
5. **Đổi từng chỗ, không tìm-thay thế hàng loạt.** Mở địa chỉ mới trước, kể cả đường dẫn con: trả `200` mới đổi liên kết. Địa chỉ mới chưa chạy
   thì giữ liên kết cũ kèm `TMNC-EXCEPTION: <lý do>`, và ghi việc dựng địa chỉ mới vào `docs/PLAN.md`.
6. **Kiểm**: `NAMING_LEGACY=full NAMING_STRICT=1 .standards/scripts/check-naming.sh` đạt; repo đã sạch thì bật lệnh này trong CI.

### 21.1. Đổi thẳng, không cần cầu nối

Chủ dự án xác nhận 04/12/2026: **chưa có người dùng thật nào cài sản phẩm của hệ**. Vì vậy đổi cả địa chỉ updater, API, bản kê phiên bản, issuer
OIDC, định danh app (`com.tsudev.*`), tên gói winget/Scoop/APT, khoá cấu hình và thư mục dữ liệu. Không cần phát hành bản cầu nối hay giữ đường cũ
cho app đã cài. Mục này thắng các quy định cầu nối ở `TSUMIND_MIGRATION.md` mục 0.4-0.5 và `PACKAGING.md` mục 2.2-2.3. Điều kiện này hết hiệu lực
với sản phẩm đã có người dùng thật: từ lúc đó, đổi định danh phải có cầu nối.

Mỗi lần đổi vẫn **PHẢI**: đổi cả hai đầu (nơi gọi và nơi phục vụ) trong cùng đợt, chạy thử bản mới, và sao lưu trước khi đổi tên cơ sở dữ liệu
hay kho tệp trên máy chủ.

### 21.2. Phần phải giữ

| Giữ nguyên | Lý do |
|---|---|
| Khoá ký phát hành, khoá updater, chứng chỉ | Là khoá, không phải tên. Đổi tên không được làm đổi khoá |
| Tên repo, org, tài khoản GitHub cũ: không tạo lại, không dùng lại | Người khác chiếm tên cũ là chiếm được mọi liên kết cũ |
| Tên miền `tsudev.com` và chuyển hướng 301 | Không để tên miền cũ rơi vào tay người khác |
| `rpId` passkey cũ | Chủ dự án đăng ký passkey mới và đăng nhập được rồi mới gỡ, nếu không sẽ tự khoá mình ngoài trang điều hành |
| Mã sản phẩm mà cửa hàng không cho đổi | Muốn tên mới thì tạo sản phẩm mới trên cửa hàng, hỏi chủ dự án trước |
| Lịch sử: CHANGELOG, nhật ký, phiếu, ADR cũ; thông báo bản quyền; vector mật mã đã phát hành | Là hồ sơ đúng tại thời điểm ghi |
| Host chưa có bản `tsumind.com` | Tới khi host mới chạy; repo chủ dựng host mới trước |
| Đường `/.well-known/tsudev/` (bản kê phiên bản, `site.json`) | Hợp đồng vĩnh viễn với app đã cài, không đổi, không phục vụ song song (`APP_INTEGRITY.md` mục 2.1, phiếu XD-0062). Mã đánh dấu `TMNC-EXCEPTION` |

### 21.3. Tên cũ của sản phẩm và tên dự án gốc (phiếu HD-0009)

Gặp tên cũ của sản phẩm trong phần đang làm thì **PHẢI** đổi sang tên chuẩn ở mục 3.4, trong cùng PR.

| Tên cũ | Tên chuẩn |
|---|---|
| Filee, `filee` | TsuFiles, `tsufiles` |
| LocalSend, `localsend` | Lotus Share, `lotus-share` |
| TrafficMonitor, `trafficmonitor` | TsuTramon, `tsutramon` |

**Phạm vi đổi**: giao diện, README, tài liệu, website, hồ sơ cửa hàng, tên tệp, định danh và chú thích trong mã, câu tự giới thiệu trong tệp giấy
phép, dòng bản quyền của chính chủ dự án (`tsudev` → `TsuMIND`).

**KHÔNG ĐƯỢC đổi hay xoá**:

1. Dòng bản quyền và văn bản giấy phép của tác giả gốc, ví dụ `Copyright 2022-2026 Tien Do Nam`. MIT và Apache-2.0 buộc giữ khi sản phẩm còn
   mã của họ; xoá hẳn hoặc thay bằng TsuMIND là vi phạm giấy phép. **Được chuyển chỗ**: `LICENSE` chỉ ghi TsuMIND, dòng gốc chép nguyên văn kèm
   toàn văn giấy phép sang `THIRD-PARTY-NOTICES`, và tệp này `MUST` đi kèm mã nguồn lẫn mọi bản phát hành. Chép xong mới xoá ở `LICENSE`, trong
   cùng commit. Thông báo bản quyền ở đầu tệp mã giữ nguyên tại chỗ.
2. Câu ghi nguồn gốc ("Dựa trên LocalSend"), liên kết tới dự án gốc, tên giao thức và định danh cần để tương thích với dự án gốc.
3. Mã kế thừa nguyên văn ở repo còn gộp bản mới từ dự án gốc (`.standards-upstream`): đổi khi sửa dòng đó, không đổi hàng loạt.

**Kiểm**: `NAMING_OLD='Filee' .standards/scripts/check-naming.sh` (nhiều tên ngăn bằng `|`). Lệnh bỏ qua `LICENSE*`, `NOTICE*`,
`THIRD-PARTY-NOTICES*` và dòng có chữ `Copyright`; phần còn lại được giữ theo điểm 2, 3 thì khai ở `allowlist-legacy.txt`.
Thêm `NAMING_STRICT=1` để lệnh thoát 1 khi còn dòng vi phạm; trước khi lấy lệnh làm tiêu chí nghiệm thu, thử thêm một dòng chứa tên cũ - cổng
`MUST` đỏ (phiếu KN-0035). Câu ghi nguồn gốc theo điểm 2 `SHOULD` kèm `<chủ>/<repo>` của dự án gốc (vd. "dựa trên `localsend/localsend`") để
công cụ đổi tên hàng loạt nhận ra và bỏ qua.

**Dương tính giả** (phiếu KN-0039): mẫu là PCRE bọc `(?i:...)` và khớp **chuỗi con**, nên tên cũ là tiền tố của từ tiếng Anh thường bắt nhầm
định danh hợp lệ - `Filee` khớp `FileExists`, `AddFileEntry`, `MoveFileEx`, `RebuildProfileEditor` (khoảng 30/1199 dòng ở tsufiles).

- Trước khi bật `NAMING_STRICT=1`, đếm các từ khớp: `git grep -ohiP '\w*filee\w*' | sort | uniq -c | sort -rn` - từ nào không phải tên cũ là
  dương tính giả.
- Loại bằng lookahead/lookbehind trong chính mẫu, ví dụ `NAMING_OLD='filee(?!x|ntr|rr|dit)'`; đo lại số dòng trước/sau và ghi cả hai vào PR.
- `MUST NOT` thêm `\b` quanh tên cũ (bỏ sót vi phạm thật dính liền chữ khác như `fileeDir`, `CloseFilee`), `MUST NOT` dùng allowlist theo tệp
  hay theo mẫu rộng để che dương tính giả - allowlist rộng che luôn vi phạm thật.
- Mẫu dùng lâu dài ghi vào `naming-old.txt` ở gốc repo (mỗi dòng một mẫu, bỏ dòng trống và dòng `#`, ghép bằng `|`): không đặt `NAMING_OLD`
  thì cổng đọc tệp này, CI và người chạy tay dùng cùng một mẫu. Đặt `NAMING_OLD` thì biến thắng tệp (`NAMING_OLD=` rỗng tắt cả
  tệp và cổng in CẢNH BÁO ra stderr - biến rỗng thường do CI thiếu cấu hình, vd. `vars.X` chưa đặt); tệp không bị quét, được bỏ BOM/CRLF, tệp không còn mẫu nào thì cổng thoát 2.

### 21.4. Mã gói và định danh cài đặt: `tsudev` → `tsumind` (`MUST`, chủ dự án 15/12/2026, phiếu HD-0217)

Chủ dự án 15/12/2026: mọi lập trình viên/agent, khi xây dựng hay phát triển bất kỳ sản phẩm nào, **PHẢI** kiểm tra mã gói và lệnh cài rồi chuẩn
hoá sang `tsumind`. Căn cứ: bản đã cài từ tên `tsudev` CHƯA có người dùng thật (mục 21.1) ⇒ đổi lúc này gần như không tốn gì; để lâu thì đổi
về sau gãy thật. Quyết định này THAY lý do "giữ tên cũ vì đã có người cài" mà một số repo còn ghi.

1. Mã gói và định danh **mới** `MUST` dùng `tsumind`. Định danh `tsudev` **hiện có** `MUST` đổi ở **bản phát hành kế** của repo (không đợi
   Phase dọn tên riêng); ghi việc vào `docs/PLAN.md` của repo theo phiếu con `HD-0217.<repo>`.
2. Bảng đối chiếu theo kênh:

| Kênh | Đích | Cách đổi an toàn |
|---|---|---|
| winget | `tsumind.<SanPham>` (vd. `tsumind.TsuCwico`) | Nộp manifest MỚI; manifest ID cũ để nguyên tới khi gói mới được duyệt, rồi mới xin gỡ/đánh dấu thay thế. PR ID cũ còn chờ duyệt ⇒ đóng và nộp lại bằng ID mới |
| Scoop | `tsu<ten>` hoặc `<ten>` theo slug (`tsucwico`, `lotus-share`) | Manifest mới; manifest cũ (nếu có) giữ, trỏ cùng bản, `notes` ghi đổi tên |
| APT/RPM | `tsumind-<ten>` hoặc slug sản phẩm | Gói mới có `Provides`/`Replaces`/`Conflicts` (deb) hoặc `Obsoletes`/`Provides` (rpm) gói `tsudev-<ten>` ⇒ máy đã cài tự chuyển; gói cũ thành gói chuyển tiếp như `tsudev-lotus` ⇒ `lotus-share` |
| Homebrew | formula/cask theo slug | `formula_renames.json`/`cask_renames.json` |
| Lệnh cài | `https://tsumind.com/install.sh`, `https://tsumind.com/install.ps1`, `pkg.tsumind.com` | Đổi README/website khi kênh mới **đã có thật** (phiếu `WEB` cho website chính) |
| Tên miền sản phẩm | `<x>.tsumind.com` | Dựng mới trả `200` trước, rồi `<x>.tsudev.com` chuyển 301 (mục 21 điểm 5) |
| Repo dưới `tsudev-tsudev` | `tsumind-org/<ten>` | Quy trình chuyển repo (bật lại secret scanning, push protection, CodeQL; đối chiếu trước/sau), tên cũ bất khả xâm phạm |
| Định danh app (`com.tsudev.*`), thư mục dữ liệu | `com.tsumind.*`, `TsuMIND\<Sp>` | `TSUMIND_MIGRATION.md` mục 0.5, 0.5.1 (định danh ngầm quyết định thư mục dữ liệu ⇒ bước chép + test) |

3. **KHÔNG đổi** (giữ rào mục 21.2): khoá ký phát hành và updater; tên repo, tài khoản, org cũ; đường `/.well-known/tsudev/` (hợp đồng vĩnh viễn,
   XD-0062 - HD-0217 đề xuất đường `tsumind` song song nhưng quyết định XD-0062 giữ nguyên: người dùng không thấy đường này, hai đường là hai nơi CI
   phải ghi và có thể lệch chữ ký); định danh mật mã đang có dữ liệu (muối HKDF/scrypt `tsudev-*`, `typ` chữ ký, scope OIDC đã cấp - chỉ đổi kèm
   phương án đọc cả cũ lẫn mới + ADR); migration đã áp dụng.
4. **Cổng**: `check-standards.sh` mục 5m chạy `.standards/scripts/check-ma-goi.py` - `tsudev` trong manifest winget/Scoop, gói APT/RPM (trừ
   dòng `Provides`/`Replaces`/`Conflicts`/`Breaks`/`Obsoletes`), `app-integrity.json`, `network-egress.json`, `packaging/package.json` (trừ khoá giữ tên cũ như
   `formerNames`, `legacyTagPrefix`, `tagRegex`), cấu hình Tauri `tauri*.conf.json`,
   Homebrew `Casks/`/`Formula/`, `AppxManifest.xml`, `*.desktop`, `packaging/deb|rpm/make_config.yaml`, lệnh cài và hằng/trường chứa mã gói
   (`WINGET_ID`, `pkg`, `apt`... mang giá trị `tsudev.X`) ở README/tài liệu/website
   ⇒ LƯU Ý tới hết 31/01/2027, TRƯỢT từ 01/02/2027. Ngoại lệ có lý do, hẹp nhất có thể:
   - theo dòng: `TMNC-EXCEPTION: <lý do>` trên cùng dòng (README, mã, YAML);
   - theo tệp, cho nơi không đặt được chú thích cùng dòng (JSON Scoop/`app-integrity.json`, tệp `control`): tệp `.standards-ma-goi-bo-qua` ở
     gốc repo con, mỗi dòng `<glob>  # <lý do>` - thiếu lý do hoặc glob chỉ gồm ký tự đại diện (`*`, `**/*`) là VI PHẠM; cổng in LƯU Ý số tệp được miễn.
     `SHOULD` dùng dạng hẹp `<glob> :: <chuỗi>  # <lý do>` (chỉ miễn đúng chuỗi đó, vd. `src-tauri/tauri.conf.json :: com.tsudev.x`) trước khi
     miễn cả tệp.
   - hạn: miễn trừ tạm (chờ kênh mới, chờ bản phát hành kế) `MUST` ghi `hạn DD/MM/YYYY` trong lý do; quá ngày đó, hoặc hạn viết khác mẫu, cổng tính là vi phạm. Chỉ
     định danh vĩnh viễn mới được không ghi hạn.

   Ca miễn trừ hợp lệ: URL tới thẻ phát hành cũ
     `tsudev-<x>-v*` (thẻ không đổi), gói chuyển tiếp `Package: tsudev-<x>`, applicationId Android `com.tsudev.*` đã phát hành
     (`PACKAGING.md`), liên kết tới tài khoản giữ tên.

## 18. Quản trị tài liệu

| Hạng mục | Quy định |
|---|---|
| Chủ sở hữu | Chủ dự án TsuMIND |
| Vị trí chuẩn | `docs/naming-convention.md` trong mỗi repo (hoặc liên kết tới repo trung tâm) |
| Thay đổi | Qua PR có phê duyệt của chủ sở hữu; tăng phiên bản theo SemVer |
| Phiên bản patch | Sửa lỗi chính tả, làm rõ |
| Phiên bản minor | Thêm sản phẩm/ngôn ngữ/ngữ cảnh mới |
| Phiên bản major | Thay đổi tên chuẩn hoặc quy tắc làm vỡ tương thích |

### Lịch sử thay đổi
| Phiên bản | Ngày | Nội dung |
|---|---|---|
| 1.9.1 | 2026-12-09 | Mục 21.3: `NAMING_OLD=` rỗng mà có `naming-old.txt` ⇒ cảnh báo stderr (phiếu KN-0041). |
| 1.9.0 | 2026-12-08 | Mục 21.3: `NAMING_OLD` khớp chuỗi con - đếm từ khớp, mẫu lookahead, cấm `\b`/allowlist rộng; tệp `naming-old.txt` (phiếu KN-0039). |
| 1.8.2 | 2026-12-08 | Mục 21.3: thử cổng `NAMING_OLD` đỏ thật trước khi nghiệm thu; câu nguồn gốc kèm `<chủ>/<repo>` (phiếu KN-0035). |
| 1.8.0 | 2026-12-06 | Mục 13: miễn trừ hẹp nhất (dòng > tệp > mẫu nội dung), cấm mẫu allowlist theo định danh vĩnh viễn; `NAMING_MAX` (phiếu KN-0029). |
| 1.7.0 | 2026-12-04 | Mục 3.3, 11.6: tên/tagline tiếng Anh thành tuỳ chọn (ADR-0021). |
| 1.6.0 | 2026-12-04 | Mục 21.3: gặp tên cũ của sản phẩm, kể cả tên dự án gốc, thì đổi sang tên hệ TsuMIND; giữ bản quyền tác giả gốc (phiếu HD-0009). |
| 1.5.0 | 2026-12-04 | Mục 21: ưu tiên tên TsuMIND và tên miền `tsumind.com` cho mọi dự án (phiếu HD-0006). |
| 1.3.0 | 2026-12-03 | Mục 19 "Không gian định danh" (ADR-0017): mã phiếu cấp phát toàn hệ, Phase, ADR, nhánh, tag, bí mật, AKB; bảo mật tên. |
| 1.1.0 | 2026-11-27 | Vào bộ quy ước `v10.0.0`: danh mục mọi sản phẩm (Mục 3.4), chốt Mục 17, bỏ em-dash. |
| 1.0.0 | 2026-11-27 | Bản đầu tiên: chuẩn hóa thương hiệu TsuMIND, sản phẩm Cwico, quy ước repo/file/code/nội dung giới thiệu. |
