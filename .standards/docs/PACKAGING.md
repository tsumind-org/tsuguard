# PHÂN PHỐI VÀ CÀI ĐẶT BẰNG LỆNH (v1.10.0)

> Mọi app/tool TsuMIND có bản cài cho máy tính `SHOULD` cài được bằng **một lệnh terminal** qua trình quản lý gói
> chính thống của từng hệ điều hành, với gói do chính TsuMIND đóng gói, ký và kiểm. Tài liệu này quy định kênh,
> tên gói, chữ ký, quy trình CI và cách trình bày lệnh cài trên website. Chi phí: **0 đồng**
> ([`FREE_TIER_STACK.md`](FREE_TIER_STACK.md)). Cửa hàng ứng dụng (Microsoft Store, Google Play, App Store), ký mã,
> notarize và chống báo nhầm antivirus: [`DISTRIBUTION_TRUST.md`](DISTRIBUTION_TRUST.md).

## 1. Kênh phân phối được duyệt

| Nền tảng | Kênh | Lệnh người dùng | Mức |
| --- | --- | --- | --- |
| Windows | **winget** (kho `microsoft/winget-pkgs`) | `winget install --id tsumind.<TenChuan> -e` | `SHOULD` cho mọi app Windows |
| Windows | **Scoop** bucket `tsumind-org/scoop-bucket` | `scoop bucket add tsumind https://tsumind.com/git/scoop-bucket` rồi `scoop install tsumind/<ten>` (mục 1.1) | `SHOULD` cho bản portable / CLI |
| Debian, Ubuntu, Mint | **Kho APT** ký GPG tại `https://pkg.tsumind.com/apt` | `sudo apt install tsumind-<ten>` hoặc tên thương hiệu (sau bước thêm kho, mục 5) | `SHOULD` cho app Linux |
| Fedora, RHEL, openSUSE | **Kho RPM** ký GPG tại `https://pkg.tsumind.com/rpm` | `sudo dnf install tsumind-<ten>` | `MAY` |
| macOS (và Linux) | **Homebrew** tap `tsumind-org/homebrew-tap` | `brew install --cask tsumind-org/tap/<ten>` (công thức dòng lệnh: bỏ `--cask`) | `SHOULD` cho app macOS |
| Android | **GitHub Releases** + kho F-Droid riêng `https://pkg.tsumind.com/fdroid` (CHƯA triển khai - không đưa lên website) | Obtainium / thêm kho vào F-Droid (Obtainium cần URL repo GitHub ⇒ chỉ ghi trong README repo, KHÔNG đưa lên website - ADR-0036) | `MAY` (Play Store vẫn là kênh chính nếu có) |
| Mọi nơi | **Lệnh cài một dòng** (mục 6) | `irm https://tsumind.com/install.ps1 \| iex` · `curl -fsSL https://tsumind.com/install.sh \| sh` | `MAY` |

### 1.1. Tên kho Scoop cục bộ (v1.4.0, phiếu HD5)

- Tên kho cục bộ chuẩn là **`tsumind`** (D-18): website, README, ghi chú phát hành và script cài `MUST` in
  `scoop bucket add tsumind https://tsumind.com/git/scoop-bucket` + `scoop install tsumind/<ten>`.
- Tên kho cục bộ là chữ người dùng gõ trên máy họ, không phải định danh kho: máy đã thêm kho dưới tên cũ `tsudev`
  (cùng URL) vẫn `scoop update` bình thường, không cần làm gì.
- Script cài (`install.ps1`, hướng dẫn tự động) `MUST` tìm kho theo **URL** (cả địa chỉ GitHub cũ lẫn `tsumind.com/git`) trong `scoop bucket list`: đã có (dù tên
  `tsudev` hay `tsumind`) ⇒ dùng tên đang có, `MUST NOT` thêm kho thứ hai trỏ cùng URL (hai bản sao cùng gói làm
  `scoop update` báo trùng và người dùng không biết bản nào đang chạy).

Không dùng kênh ngoài bảng (Chocolatey, Snap Store, Flathub, AUR, npm cho app desktop...) khi chưa có đề xuất
trong `proposals/`. Lý do: mỗi kênh thêm một nơi phải giữ khóa, phải cập nhật, phải trả lời báo lỗi; kênh bỏ quên
sẽ thành bản cũ có lỗ hổng mà người dùng vẫn tải.

## 2. Tên gói và mã định danh

| Kênh | Khuôn | Ví dụ |
| --- | --- | --- |
| winget `PackageIdentifier` | `tsumind.<TenChuan>` (từ v1.5.0; bảng tên chuẩn `NAMING_CONVENTION.md`) | `tsumind.TsuTramon`, `tsumind.TsuFiles` |
| Scoop, Homebrew, APT, RPM | `tsumind-<ten>` chữ thường, gạch nối ASCII; gói đã công bố `tsudev-<ten>` `MUST` đổi ở bản phát hành kế (`NAMING_CONVENTION.md` mục 21.4, HD-0217), gói cũ thành gói chuyển tiếp theo mục 2.2 | gói mới `tsumind-<ten>`; còn phải đổi `tsudev-files`, `tsudev-sound-db`, `tsudev-luyen-go-phim` |
| Scoop, Homebrew, APT, RPM - sản phẩm có **thương hiệu riêng** (mục 2.1) | tên thương hiệu chữ thường, gạch nối ASCII | `tsuswico`, `tsucontact`, `lotus-share` |
| Android `applicationId` | `com.tsumind.<ten>`; mã đã phát hành `com.tsudev.<ten>` đổi theo `TSUMIND_MIGRATION.md` mục 0.5 | `com.tsumind.lotus` |

- Mã đã công bố **MUST NOT** bị xoá hay dùng lại: máy đã cài mất đường cập nhật. Chuyển sang mã mới chỉ bằng cầu nối ở
  mục 2.2 (winget: mục 2.3). Đây là cùng lý do với quy tắc tên repo cũ ở `AGENTS.md` mục 4.
- Tên gói Linux có tiền tố `tsumind-` để không đụng gói của dự án gốc (vd. `trafficmonitor`, `localsend`).
- Phiên bản gói = phiên bản bản phát hành theo [`VERSIONING.md`](VERSIONING.md) mục 2 (`YY.M.DDNN`).

### 2.1. Tên gói theo thương hiệu riêng (từ v1.1.0)

- Sản phẩm có thương hiệu riêng **được chủ dự án duyệt** (dòng Tsu: `tsuswico`, `tsucwico`, `tsucontact`, `tsufiles`;
  thương hiệu độc lập: `lotus-share`) `MAY` dùng tên thương hiệu làm tên gói thay khuôn `tsumind-<ten>`.
- Tên gói theo thương hiệu `MUST`: chữ thường, chỉ `a-z`, `0-9`, gạch nối ASCII; `MUST NOT` trùng tên gói của bản phân
  phối (Debian/Ubuntu/Fedora), của Homebrew core/cask chính thức, hay của dự án gốc khi là bản fork. Kiểm trước khi
  công bố: `apt-cache policy <ten>`, `dnf info <ten>`, `brew info --cask <ten>`, `scoop search <ten>` trên máy sạch.
- Tên `MUST` được ghi đích danh ở repo kho gói (`tsumind-org/linux-packages` `products.json` khóa `tenRieng`) và trong
  `packaging/package.json` của sản phẩm. Không ghi đích danh thì CI kho gói dùng khuôn `tsumind-<ten>` (đổi từ `tsudev-<ten>`, HD-0217 - phiếu con kho gói).
- Tên gói **mới** chọn thương hiệu ngay từ đầu thì không có gì để chuyển. Sản phẩm **đã công bố** gói theo khuôn cũ mà
  muốn đổi sang tên thương hiệu thì `MUST` theo mục 2.2.

### 2.2. Đổi tên gói đã công bố (từ v1.1.0)

Nguyên tắc: **máy đã cài bằng tên cũ `MUST` tiếp tục nhận bản mới mà người dùng không phải làm gì**, giống quy tắc tên
repo cũ ở `AGENTS.md` mục 4. Đổi tên gói không bao giờ là "xoá tên cũ, tạo tên mới".

| Kênh | Cách làm bắt buộc | Không đủ / cấm |
| --- | --- | --- |
| APT | Mỗi bản phát hành kèm gói **chuyển tiếp rỗng** tên cũ, cùng phiên bản: `Depends: <ten-moi> (>= V)`, `Section: oldlibs`. Bản rỗng thay bản cũ nên tệp cũ tự được gỡ; `Replaces:`/`Breaks:` chỉ cần khi hai gói dùng chung đường dẫn tệp | Chỉ thêm `Provides:` ở gói mới - `apt upgrade` không tự chuyển máy đã cài |
| RPM | Gói mới khai `Provides: <ten-cu> = V` + `Obsoletes: <ten-cu> < V` (nfpm: `provides` + `replaces`), theo Fedora Packaging Guidelines "Renaming/Replacing" | Thiếu `Provides:` - gói khác `Requires: <ten-cu>` sẽ gãy |
| Homebrew (tap riêng) | **Giữ** cask tên cũ, `deprecate! date: ..., because: "is renamed to <moi>", replacement_cask: "<moi>"`, vẫn trỏ bản mới | `cask_renames.json` - với tap bên thứ ba **không** chuyển máy đã cài (đã thử 12/11/2026, CI đỏ) |
| Scoop | **Giữ** manifest tên cũ, vẫn trỏ bản mới (cùng `autoupdate`), `notes` ghi lệnh chuyển: `scoop uninstall <cu>; scoop install tsumind/<moi>` | Xoá manifest cũ - `scoop update` báo "không tìm thấy" và máy cài dừng ở bản cũ |
| winget | Mã đã duyệt (`tsudev.SWICO`, `tsudev.cwico`): nộp mã mới `tsumind.<Ten>` ở bản phát hành kế (HD-0217), mã cũ giữ tới khi mã mới được duyệt; cầu nối hai mã theo mục 2.3 chỉ khi sản phẩm đã có người dùng thật (`NAMING_CONVENTION.md` mục 21.1). Mã chưa từng được duyệt (PR còn chờ): đóng PR, nộp lại bằng mã mới | Xoá manifest mã cũ; nộp mã mới mà không có bản cầu nối ở mã cũ |
| Android | `applicationId` **không bao giờ đổi** (Play và mọi trình cập nhật coi là app khác); chỉ đổi tên hiển thị | - |

- Danh sách tên cũ `MUST` ghi trong `packaging/package.json` khóa `linux.formerNames` (và tương đương cho Scoop/Homebrew
  của sản phẩm) để CI sinh gói chuyển tiếp, không gõ tay.
- CI kho gói `MUST` kiểm **đường nâng cấp thật từ bản cũ**: cài gói tên cũ ở phiên bản cũ đã công bố rồi chạy
  `apt upgrade` / `dnf upgrade` / `brew upgrade` / `scoop update`, kết quả phải ra gói tên mới và không còn tệp mồ côi
  của gói cũ. Ít nhất: Ubuntu LTS mới nhất, Debian ổn định, Fedora mới nhất, macOS, Windows.
- Gói tên cũ `MUST` được giữ và tiếp tục nhận bản mới **tối thiểu 12 tháng** sau khi đổi tên; gỡ hẳn sau đó cần đề xuất
  được duyệt và một bản phát hành cuối ghi rõ lệnh chuyển. Tên cũ `MUST NOT` bị dùng lại cho gói khác, kể cả sau khi gỡ.
- **Báo bên dùng trong cùng đợt** (`MUST`, KN-0017, KN-0023): đổi tên gói, tên tệp phát hành hay khuôn thẻ ⇒ gửi phiếu `HD` cho `scoop-bucket`, `homebrew-tap`,
  `linux-packages` và mọi repo có CI hay test cắm tên cũ; tìm bằng `grep -rn '<tên-cũ>' .github/ apps/ packages/ scripts/`. `checkver` `SHOULD` nhận cả tên cũ
  lẫn tên mới. Phép kiểm âm theo tên tệp (`test ! -e <tên-cũ>`) phải đổi cùng đợt, nếu không nó luôn xanh mà không kiểm gì.
- **Kho gói của nền tảng đang dừng** (KN-0018): giữ kho và bản đã phát hành, chuyển CI sang Ubuntu (`ruby -c`, danh mục khớp nguồn). Công cụ cập nhật `MUST` bỏ qua,
  không dừng, khi Release mới không còn tệp của nền tảng đó.
- Trang Tải về và `/apps` (mục 8) chỉ in tên **mới**; tên cũ chỉ xuất hiện trong ghi chú chuyển đổi.

### 2.3. winget: chuyển `tsudev.*` sang `tsumind.*` (từ v1.5.0, Phase TM9b)

> Từ 04/12/2026: chưa có người dùng thật ⇒ nộp thẳng mã mới, cầu nối hai mã là tuỳ chọn (`NAMING_CONVENTION.md` mục 21.1).

Theo FAQ của `microsoft/winget-pkgs` ("published by a new publisher", đọc 04/12/2026; đọc lại trước mỗi lần nộp):

1. **Điều kiện**: bộ cài bản mới ghi `Publisher` mới (`TsuMIND`) vào mục gỡ cài đặt của Windows. winget nhận diện máy đã cài qua mục này.
2. Nộp **cùng một phiên bản** dưới hai mã, hai PR riêng:
   - mã **cũ** `tsudev.<Ten>`: giữ `Publisher` CŨ, có `AppsAndFeaturesEntries` với `Publisher` cũ ở từng bộ cài, **không** khai `ProductCode`;
   - mã **mới** `tsumind.<TenChuan>`: siêu dữ liệu mới đầy đủ, có `AppsAndFeaturesEntries` **kèm** `ProductCode`.
3. Người dùng mã cũ nâng lên bản cầu nối, sau đó winget khớp máy sang mã mới. Các bản sau chỉ nộp ở mã mới; manifest mã cũ giữ nguyên.
4. `MUST` thử trên Windows Sandbox trước khi nộp: cài bản cũ, nâng lên bản cầu nối, `winget list` phải ra mã mới và chỉ còn MỘT mục cài đặt.
   FAQ gọi đây là cách tốt nhất hiện có, không bảo đảm khớp tuyệt đối; thử không đạt thì giữ mã cũ và ghi lý do.
5. PR đang chờ, **chưa từng duyệt** mã nào: đổi sang mã `tsumind.*` trước khi được duyệt để khỏi phải làm cầu nối. Gói mới chỉ giữ MỘT PR ở
   phiên bản mới nhất; đóng các PR phiên bản cũ của chính mình.
6. Nộp, sửa hay đóng PR ở kho bên thứ ba cần chủ dự án duyệt (G8).

## 3. Một nguồn khai báo: `packaging/package.json` trong repo sản phẩm

Mỗi repo sản phẩm có phân phối `SHOULD` có tệp `packaging/package.json`, là **nguồn duy nhất** để sinh manifest
winget, Scoop, công thức Homebrew, cấu hình `nfpm` (deb/rpm) và khối "Cài bằng lệnh" của website:

```json
{
  "schema": 1,
  "name": "tsumind-files",
  "winget": "tsumind.TsuFiles",
  "homepage": "https://files.tsumind.com",
  "license": "AGPL-3.0-only",
  "description": { "vi": "Quản lý tệp nhanh, an toàn", "en": "Fast, secure file manager" },
  "assets": {
    "windows-x64":  { "file": "tsumind-files-{version}-win-x64.zip",  "kind": "portable", "bin": "tsumind-files.exe" },
    "linux-x64":    { "file": "tsumind-files-{version}-linux-x64.tar.gz", "kind": "tar", "bin": "tsumind-files" },
    "linux-arm64":  { "file": "tsumind-files-{version}-linux-arm64.tar.gz", "kind": "tar", "bin": "tsumind-files" },
    "macos-arm64":  { "file": "tsumind-files-{version}-osx-arm64.tar.gz", "kind": "tar", "bin": "tsumind-files" }
  },
  "channels": ["winget", "scoop", "apt", "rpm", "brew"]
}
```

Không viết tay manifest từng kênh rồi để lệch nhau. Tệp sinh ra ghi dòng đầu "sinh tự động từ packaging/package.json".

### 3.1. Dựng gói tập trung (từ v1.2.0)

- Gói APT/RPM **không** dựng trong repo sản phẩm. Repo `tsumind-org/linux-packages` đọc danh sách sản phẩm ở
  `products.json` và `packaging/package.json` của từng repo sản phẩm, lấy tệp Linux từ GitHub Release, dựng + ký + đẩy
  kho. Repo sản phẩm `MUST NOT` giữ khóa ký kho hay token R2 - mỗi bản sao bí mật là một chỗ rò thêm, và kho tập trung
  là nơi duy nhất cần quyền ghi `pkg.tsumind.com`.
- Kho gói kiểm bản phát hành mới **mỗi giờ**; lần xuất bản chạy trong Environment `packages` có yêu cầu duyệt. Repo sản
  phẩm chỉ cần phát hành đúng tên tệp đã khai ở `assets`.
- Scoop / Homebrew theo cùng nguyên tắc: bucket/tap tự sinh manifest từ Release, repo sản phẩm không giữ token ghi vào
  chúng.
- Repo sản phẩm **private** (vd. TsuGameLabs) `MUST` có repo công khai riêng `<org>/tsumind-<id>-releases` (repo đã có tên `tsudev-<id>-releases` giữ tên, không đổi - mục 4 `AGENTS.md`) chỉ chứa
  `README.md`, `LICENSE`, `packaging/package.json` và GitHub Releases. Kho gói và trình cập nhật đọc từ repo đó; mã
  nguồn vẫn private. Không dùng token đọc repo private cho việc này.

## 4. Chữ ký và kiểm chứng (bắt buộc với mọi kênh)

1. Mỗi bản phát hành `MUST` có `SHA256SUMS` liệt kê mọi tệp tải về, và `MUST` có **chứng thực nguồn gốc build**
   bằng `actions/attest-build-provenance` (Sigstore, miễn phí cho repo public). Lệnh kiểm `gh attestation verify <tệp> -R tsumind-org/<repo>`
   chỉ ghi trong README repo và hồ sơ nộp duyệt; website/app hướng dẫn người dùng kiểm bằng SHA-256 + chữ ký công bố trên website (v1.7.0,
   ADR-0036 - không lộ tên repo trên bề mặt người dùng thấy).
2. Manifest winget / Scoop / Homebrew `MUST` ghim SHA-256 của tệp tải về; CI sinh từ `SHA256SUMS`, không chép tay.
   **Dữ liệu Release là dữ liệu không tin cậy** (v1.6.0, phiếu KN-0019): công cụ sinh manifest/cask/gói `MUST` lọc theo danh sách cho phép
   trước khi ghi - phiên bản khớp trọn `[0-9][0-9A-Za-z.-]{0,63}`, mã băm khớp trọn `[0-9a-f]{64}`; sai ⇒ dừng, không ghi. `MUST` có test
   với ca chèn mã (`1"; system("x")`, xuống dòng, chuỗi rỗng). Cask Homebrew là mã Ruby chạy trên máy người cài.
3. Kho APT/RPM `MUST` ký bằng khóa GPG riêng cho kho (không dùng chung khóa ký APK, khóa cập nhật app hay khóa cá
   nhân). Khóa chính giữ ngoại tuyến bởi chủ project; CI chỉ giữ **khóa con ký** (subkey, hạn 2 năm) trong secret
   của GitHub Environment `packages` có bật yêu cầu duyệt. Khóa công khai công bố tại
   `https://pkg.tsumind.com/tsumind-archive-keyring.gpg` (bản `.asc` cùng chỗ) và vân tay ghi trên trang `/apps` của tsumind.com.
4. Windows chưa có chứng thư Authenticode thì SmartScreen vẫn cảnh báo; trang tải `MUST` nói rõ điều này và chỉ
   cách kiểm `SHA256SUMS`. Ký Authenticode miễn phí qua SignPath Foundation chỉ áp dụng cho repo có giấy phép OSI.

## 5. Kho APT/RPM tại `pkg.tsumind.com`

- Lưu trên **Cloudflare R2** (gói miễn phí 10 GB, không tính phí băng thông ra) gắn tên miền `pkg.tsumind.com`;
  không cần máy chủ.
- Host cũ `pkg.tsudev.com` chạy song song, `MUST NOT` đặt 301: máy đã thêm kho vẫn gọi mọi đường dẫn ở đó. Tên tệp khoá và kho RPM mới:
  `tsumind-archive-keyring.gpg`/`.asc`, `rpm/tsumind.repo` (đã xuất bản 04/12/2026, khoá giống từng byte bản cũ). Tên cũ vẫn phục vụ tới
  Phase LP3 của linux-packages; tài liệu mới chỉ dùng tên mới.
- Gói `.deb` / `.rpm` dựng bằng **nfpm** từ chính bản build Linux đã phát hành (không build lại), siêu dữ liệu kho
  sinh bằng `apt-ftparchive` (APT, ký `InRelease` + `Release.gpg`) và `createrepo_c` (RPM, ký `repomd.xml.asc`).
- Lệnh thêm kho in trên website, dạng `signed-by` (không dùng `apt-key` đã bỏ):

```bash
curl -fsSL https://pkg.tsumind.com/tsumind-archive-keyring.gpg | sudo tee /usr/share/keyrings/tsumind.gpg >/dev/null
echo "deb [signed-by=/usr/share/keyrings/tsumind.gpg] https://pkg.tsumind.com/apt stable main" | sudo tee /etc/apt/sources.list.d/tsumind.list
sudo apt update && sudo apt install lotus-share
```

- Tên gói in trên website lấy từ `https://pkg.tsumind.com/catalog.json`, không suy từ khuôn: gói `tsudev-*` đang đóng băng theo ADR-0009 giữ
  tên tới khi Linux mở lại (phiếu LO-0013).
- Kho giữ **3 phiên bản gần nhất** mỗi gói; bản cũ hơn vẫn tải được từ GitHub Releases.
- Đẩy lên R2 qua **API tương thích S3** bằng khóa R2 phạm vi một bucket (không dùng token Cloudflare toàn tài khoản).

### 5.1. Danh mục máy đọc `catalog.json` (từ v1.2.0)

Mỗi kênh có một danh mục máy đọc, **sinh cùng lần** với kho/manifest (không phải bước riêng có thể quên):

| Kênh | Địa chỉ |
| --- | --- |
| APT + RPM | `https://pkg.tsumind.com/catalog.json` |
| Scoop | `https://raw.githubusercontent.com/tsumind-org/scoop-bucket/main/catalog.json` |
| Homebrew | `https://raw.githubusercontent.com/tsumind-org/homebrew-tap/main/catalog.json` |

Địa chỉ danh mục, URL tệp cài trong manifest và URL git của bucket/tap là **lớp máy** (ADR-0036): giữ nguyên, website chỉ đọc chúng lúc build.

- `schema: 1`. Mỗi gói có tối thiểu: `name`, `version`, `homepage`, `arch`, `install` (lệnh ngắn), `installFull` (kèm
  bước thêm kho/bucket/tap) và `replacedBy` (`null` hoặc tên mới khi gói đã đổi tên, mục 2.2). Danh mục APT/RPM thêm
  `setup` (lệnh thêm kho) và `key` (vân tay khóa ký).
- Danh mục **chỉ gồm gói đang thật sự có** trong kho. Lần dựng `MUST` tự đối chiếu danh mục với chỉ mục APT và tệp
  `.rpm`; CI của bucket/tap `MUST` từ chối khi `catalog.json` cũ hơn manifest. Danh mục sai còn tệ hơn không có, vì
  website (mục 8) in lệnh theo nó.
- winget không có danh mục riêng: website kiểm mã `PackageIdentifier` tồn tại trong `microsoft/winget-pkgs` lúc build.
- Một job đối chiếu chạy **hằng ngày** so mọi kênh với Release thật mới nhất của repo sản phẩm (SHA-256 sai, URL chết,
  kênh chậm hơn Release) và báo đỏ khi lệch.

## 6. Lệnh cài một dòng

`curl | sh` tiện nhưng là điểm tấn công tập trung. Script `install.sh` / `install.ps1` tại tsumind.com `MUST`:

- chỉ làm ba việc: phát hiện hệ điều hành + kiến trúc, **ưu tiên chuyển sang trình quản lý gói** (winget, apt,
  dnf, brew) nếu có, nếu không thì tải tệp từ GitHub Releases của `tsumind-org` và kiểm SHA-256 trước khi giải nén;
- không chạy mã tải về khác ngoài gói đã kiểm; không cần quyền quản trị trừ khi gọi trình quản lý gói;
- được phục vụ với CSP và `Cache-Control: no-cache`, có bản `.sha256` công bố cạnh script, và nằm trong repo
  `tsumind-org/tsumind` để mọi thay đổi qua PR;
- (từ v1.2.0) đọc tên gói và lệnh từ `catalog.json` (mục 5.1), không giữ danh sách gói riêng trong script;
- (từ v1.2.0) so vân tay khóa ký kho với **giá trị ghi cứng trong script** trước khi thêm kho APT/RPM, dừng khi lệch.
  `MUST NOT` tin vân tay tải về cùng khóa hay đọc từ `catalog.json`: kẻ chiếm được kho thay được cả khóa lẫn vân tay
  đi kèm, nhưng không thay được script đã qua PR và có `.sha256` công bố.

## 7. Quy trình CI khi phát hành

Workflow phát hành của repo sản phẩm, chạy khi đẩy nhãn `v*`:

1. Build → `SHA256SUMS` → `actions/attest-build-provenance` → tạo GitHub Release.
2. Job `packaging` (cần Environment `packages`):
   - winget: `komac update tsumind.<TenChuan> --version <v> --urls <...> --submit` (token PAT tối thiểu quyền
     `public_repo` cho fork `winget-pkgs` của tài khoản đóng gói, lưu trong Environment);
   - Scoop / Homebrew: sinh tệp từ `packaging/package.json`, mở PR vào `tsumind-org/scoop-bucket` /
     `tsumind-org/homebrew-tap` (bucket/tap có CI kiểm SHA-256 và tự merge khi xanh);
   - APT/RPM: **không có bước nào ở repo sản phẩm** (từ v1.2.0) - kho gói tập trung tự nhận bản mới trong vòng một
     giờ (mục 3.1), dựng bằng nfpm, ký, đẩy R2 qua API S3.
3. Job `verify-install` chạy **cài thật** bằng đúng lệnh in trên website; lệnh nào hỏng thì bản phát hành bị đánh dấu
   đỏ và mở Issue tự động:
   - Windows / macOS: runner `windows-latest`, `macos-latest` ở repo sản phẩm hoặc bucket/tap.
   - APT/RPM: ở kho gói, sau **mỗi lần xuất bản**, cài thật từ `https://pkg.tsumind.com` trên Ubuntu 22.04 + 24.04,
     Debian 12 + 13, Fedora mới nhất (x64) và Ubuntu 24.04, Debian 12, Fedora trên máy ARM64 khi có gói arm64. Gói đổi
     tên kiểm cả đường nâng cấp từ tên cũ (mục 2.2).

Repo private (không có Actions miễn phí đủ dùng) chạy cùng các bước bằng script cục bộ trong `packaging/tools/`, phát
hành tệp vào repo `-releases` công khai (mục 3.1).

## 8. Trình bày trên website

- Trang Tải về của mọi `*.tsumind.com` có phân phối `MUST` có khối **"Cài bằng lệnh"**: tab theo hệ điều hành
  (Windows: winget / Scoop · Linux: apt / dnf · macOS: brew), mỗi tab một khối mã có nút chép, chọn sẵn tab theo
  `navigator.userAgentData` / `userAgent`.
- Trang `/apps` của tsumind.com liệt kê lệnh cài của mọi sản phẩm, vân tay khóa GPG và cách kiểm chứng.
- Kênh chưa có gói thật thì **không** hiện tab (không hiện lệnh sẽ báo "không tìm thấy gói").
- **Lệnh cài chuẩn, không ghi địa chỉ GitHub** (v1.10.0, ADR-0046 mục 2.1 điểm 2, HD-0249). Lệnh `/win`, `/linux`, `scoop bucket add` đã đo
  trên production 23/12/2026 (tsumind, workflow `install-scripts.yml`, lượt 51344940120); lệnh winget và `brew` chưa có lượt đo tự động:

  | Hệ | Lệnh chính | Thêm nguồn tay |
  | --- | --- | --- |
  | Windows | `irm https://tsumind.com/win/<gói> \| iex` | `scoop bucket add tsumind https://tsumind.com/git/scoop-bucket` |
  | Windows (winget) | `winget install --id tsumind.<TenChuan> -e` | không cần |
  | Linux | `curl -fsSL https://tsumind.com/linux/<gói> \| sh` | kho APT/DNF `pkg.tsumind.com` |
  | macOS | `brew install --cask tsumind-org/tap/<gói>` | không cần, `brew` tự thêm |

  `tsumind.com/git/<kho>` chuyển hướng 307 về nơi chứa kho, nên git in "redirecting to ..." là đúng thiết kế. `MUST NOT` đổi thành chuyển tiếp qua máy chủ:
  bản đó trả 502 hơn nửa số lượt tải (LO-0068, đã sửa 23/12/2026; đo lại 60/60 lượt GET và 30/30 lượt clone đạt).

  Nhiều gói nối bằng `+`; `win/list`, `linux/list` liệt kê gói. `<gói>` lấy từ danh mục (mục 8.1), không gõ tay. Hệ đã dừng (ADR-0009) vẫn không hiện trên giao diện.
- `MUST NOT` in `tsumind.com/git/homebrew-tap` trong lệnh cài: chuyển hướng 307 làm Homebrew tự đổi `origin`.
- `MUST NOT` dùng `tsumind/` làm chủ trên GitHub (`github.com/tsumind/...`, tap `tsumind/tap`, `uses: tsumind/...`): tài khoản đó của người khác. Cổng 5r chặn.
  `scoop install tsumind/<gói>` (nhãn cục bộ) và `@tsumind/*` (npm) không thuộc diện này.
- **Đo lệnh cài bằng công cụ thật** (`MUST`, HD-0249): `git ls-remote` đạt chưa chứng minh Scoop chạy được. Thử trên Windows PowerShell 5.1, cả khi
  `$ErrorActionPreference = 'Stop'` (git ghi cảnh báo chuyển hướng ra stderr thì script dừng), và lặp nhiều lượt: một lượt xanh
  không bắt được LO-0068. Script gọi `scoop bucket add` trên 5.1 `MUST` đặt `$ErrorActionPreference = 'Continue'` quanh lệnh đó.
  Script tải bằng `irm` phải lưu KHÔNG BOM: 5.1 giữ BOM làm hỏng dòng đầu, còn `Get-Content` bỏ nên thử bằng tệp không thấy lỗi.
  Khối `shell: powershell` trong workflow viết không dấu.
- Nút "Tải về" dẫn tệp trên miền TsuMIND.
- Trường hiển thị trong manifest (`homepage` Scoop/Homebrew, `PackageUrl`/`PublisherUrl`/`ReleaseNotesUrl`/`LicenseUrl` winget) `MUST`
  trỏ website TsuMIND từ bản phát hành kế (`winget show` hiện các trường này cho người dùng); URL tệp cài, `checkver`, `autoupdate` giữ GitHub.

### 8.1. Lệnh sinh lúc build từ danh mục (từ v1.2.0)

- Lệnh trong khối "Cài bằng lệnh" `MUST` **sinh lúc build** từ danh mục của kênh (mục 5.1): `pkg.tsumind.com/catalog.json`
  cho apt/dnf, `catalog.json` của bucket/tap cho Scoop/Homebrew, mã winget kiểm trong `winget-pkgs`. Chọn gói theo khóa
  `homepage` = địa chỉ website đang build. `MUST NOT` chép tay tên gói hay lệnh: lệnh chép tay lệch **im lặng** khi gói
  đổi tên hoặc kênh rút gói, và không cổng nào bắt được.
- `MUST NOT` gọi danh mục **lúc chạy** trong trình duyệt. Site tĩnh phải dựng và phục vụ được khi kho tạm sập; lệnh lệch
  lộ ra ở lần build sau (cổng đỏ), không lộ ra trước mặt người dùng. Bản chụp danh mục được commit (vd.
  `pkgCatalog.generated.ts` sinh bằng `npm run pkg:catalog`) để build tái lập được.
- Gói có `replacedBy` khác `null` **không** hiện lệnh; chỉ hiện gói tên mới (mục 2.2).
- Cổng kiểm `SHOULD` đỏ khi website khai một hệ điều hành mà danh mục không có kênh lệnh nào cho nó (mẫu: `tsumind`
  `packages/ui/test/installChannels.test.ts`).

## 9. Checklist trước khi công bố một kênh

- [ ] `packaging/package.json` hợp lệ, tên gói đúng mục 2.
- [ ] Gói đổi tên: tên cũ còn nhận bản mới theo bảng mục 2.2, CI kiểm đường nâng cấp từ bản cũ xanh.
- [ ] `SHA256SUMS` và chứng thực build có trên Release.
- [ ] Manifest kênh ghim SHA-256, sinh tự động.
- [ ] Job `verify-install` xanh trên cả ba hệ điều hành liên quan.
- [ ] Gói có trong `catalog.json` của kênh (mục 5.1); website sinh lệnh từ danh mục lúc build, không chép tay (mục 8.1).
- [ ] Lệnh trên website chép ra chạy được nguyên văn trên máy sạch.
- [ ] Gỡ cài đặt sạch (`winget uninstall`, `apt remove`, `brew uninstall`) không để lại dịch vụ chạy nền.
- [ ] Bản cũ mở lên thấy yêu cầu cập nhật (cổng phát hành `APP_INTEGRITY.md` mục 8.1); bản kê chỉ nâng `latest` của kênh + nền tảng
  SAU khi kênh này tải được bản mới.
