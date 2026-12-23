# ADR-0009: Thứ tự nền tảng tuyệt đối - Website → Windows → Android; Linux/macOS/iOS dừng, chờ chủ dự án ấn định

- **Trạng thái**: ĐÃ CHẤP NHẬN - 02/12/2026, chủ dự án yêu cầu trực tiếp (phiên "tiếp NB1", phiếu `20261202-UT1`). Bộ quy ước `v12.0.0`; bổ sung `v12.1.0` (mục 2.4.1 WSL, mục 4 TsuFiles macOS), `v13.10.0` (mục 2.2.1 một target x64, phiếu `KN5`), `v13.79.0` (mục 2.4 điểm 2a - giao diện không hiện nền tảng đã dừng, phiếu `HD-0151`, chủ dự án yêu cầu trực tiếp 10/12/2026), `v13.93.0` (mục 2.1 + 4: TsuScan chỉ Android, bỏ Windows; lối ra "sản phẩm chỉ điện thoại" - phiếu `XD-0064`, chủ dự án quyết 14/12/2026)
- **Ngày**: 02/12/2026
- **Thay thế**: `LANGUAGE_SELECTION.md` v3.0.0 mục 5.3 (GĐ1 Web/Windows/Android → GĐ2 Linux → GĐ3 macOS/iOS) và điểm 3-4 của mục đó
  ("giữ job CI đã có", "sản phẩm đã có bản GĐ sau giữ nguyên"); `PRODUCT_POLICY.md` v4.0.0 mục 2, 2.1
- **Liên quan**: `PRODUCT_POLICY.md` 5.1 (website riêng), `PACKAGING.md`, `DISTRIBUTION_TRUST.md`, `APP_INTEGRITY.md` 2.1.1 (`paused`),
  `FREE_TIER_STACK.md` (phút CI macOS ×10), ADR-0008

## 1. Bối cảnh

v11.0.0 đặt ba giai đoạn nhưng cho giữ job CI và bản phát hành iOS/macOS/Linux đã có. Thực tế nhiều repo vẫn tốn thời gian dựng/ký/kiểm
cho macOS, iOS, Linux trong khi bản Windows và Android chưa hoàn thiện. Chủ dự án yêu cầu (02/12/2026, nguyên ý): mọi lập trình viên và
agent tuân thủ **tuyệt đối** thứ tự website → Windows → Android; iOS/macOS/Linux tạm dừng và hỏi lại chủ dự án để ấn định thời gian;
mọi dự án đang có định hướng macOS/iOS **dừng ngay** để tiết kiệm thời gian và tốc độ build; riêng **Lotus Share** làm song song Linux.

## 2. Quyết định

### 2.1. Thứ tự (`MUST`, không tự đảo)

| Định hướng sản phẩm | Làm theo thứ tự | Ghi chú |
| --- | --- | --- |
| Mọi dự án phát hành cho người dùng | **Website giới thiệu riêng** - luôn có, làm đầu tiên hoặc cùng bản đầu | Bố cục chuyên nghiệp, hiện đại, ưu tiên gọn gàng/tối giản, không trùng giao diện/khối tính năng với sản phẩm khác (`PRODUCT_POLICY.md` 5.1) |
| Chỉ Windows | Website → **phần mềm Windows hoàn thiện** | Đủ mục 2.2 |
| Windows + Android | Website → Windows (hoàn thiện, đạt cổng mục 2.3) → Android | Android bắt đầu dựng/phát hành sau cổng Windows |
| Windows + Android + iOS/macOS/Linux | Website → Windows → Android → **DỪNG, hỏi chủ dự án** | iOS/macOS/Linux chỉ làm khi chủ dự án ấn định thời gian (mục 2.4) |
| Chỉ Android (app điện thoại thuần) | Website → Android | Bản máy tính (nếu có) đi Windows trước |
| Web app / trò chơi trình duyệt | Website + bản web (PWA) | Bản cài (nếu có) theo các dòng trên: Windows trước Android |
| Công cụ dòng lệnh | Website (hoặc trang trong website hệ) → Windows | Bản Linux theo mục 2.4 |
| Thư viện nội bộ, hạ tầng, kho gói | Không áp dụng | - |

Ngoại lệ đã duyệt: **Lotus Share** (`tsumind-org/lotus-share`) làm **Linux song song** với Windows/Android; **TsuScan** là sản phẩm **chỉ Android**,
bỏ hẳn Windows (mục 4). Ngoại lệ khác ⇒ chủ dự án quyết, ghi vào mục 4 của ADR này (sửa ADR, không ghi riêng ở repo).

**Sản phẩm chỉ điện thoại** (từ `v13.93.0`, phiếu `XD-0064`): sản phẩm có luồng cốt lõi chỉ làm được trên điện thoại (camera, cảm biến,
NFC, vị trí khi di chuyển) được bỏ Windows và đi thẳng Website → Android, khi đủ ba điều kiện: (1) chủ dự án duyệt và dòng của sản phẩm có
trong bảng mục 4; (2) ADR của repo nêu luồng cốt lõi và vì sao bản máy tính không phục vụ nó; (3) `app-integrity.json` khai
`platforms: ["android"]`, website và `tsumind.com/apps` chỉ ghi Android. Không có dòng ở mục 4 ⇒ vẫn theo thứ tự Windows → Android. Bản
Windows đã phát hành (nếu có) giữ, bản kê `paused: true`; mã Windows trong repo được giữ nhưng không dựng, không phát hành.

### 2.2. "Phần mềm Windows hoàn thiện" nghĩa là

1. **Tệp cài đặt `.exe`** (theo người dùng, không UAC, không Program Files - `INSTALL_LOCATIONS.md`/Phase CN2) ký Authenticode khi có chứng
   thư (`DISTRIBUTION_TRUST.md`), kèm SHA-256 + chữ ký Sigstore ở Release; gỡ cài đặt sạch (Apps & features).
2. **Lệnh cài qua terminal**: `winget install --id <id> -e` và `scoop install tsumind/<app>` (`PACKAGING.md`); nút sao chép lệnh trên website.
   `MUST NOT` hướng dẫn `irm ... | iex` hay tải-rồi-chạy script không kiểm chữ ký.
3. Cập nhật một chạm + khoá bản cũ (`APP_INTEGRITY.md`), dữ liệu chỉ ở thiết bị (ADR-0008), chạy được trên Windows 10 22H2 và 11.
4. Đủ quy ước hệ: định danh/tên (`NAMING_CONVENTION.md`), giao diện riêng (`DESIGN_SYSTEM.md`), tiếp cận, tiếng Việt (ADR-0021 thay vi/en), `/privacy`, `/terms`.

### 2.2.1. Một target Windows `x64`; kiến trúc phụ chỉ chạy tay (bổ sung 03/12/2026, bộ quy ước `v13.10.0`, phiếu `KN5`)

Chủ dự án chốt 03/12/2026 cho tsufiles (ADR-0010 repo đó) và yêu cầu áp cho mọi dự án: ưu tiên thời gian xây dựng nhưng không hạ độ chính
xác. Số đo: job `build (win-arm64)` tốn 33,9 phút mỗi lần gộp `main` mà chưa từng ra gói phát hành. Windows 11 ARM chạy bản x64 qua lớp
giả lập Prism.

1. **`MUST`: một target phát hành cho máy tính Windows là `x64`.** Bản ARM64 phát hành **chỉ** khi rơi vào một ngoại lệ dưới đây. Repo
   phải có ADR riêng nêu số đo/bằng chứng và được chủ dự án duyệt, rồi khai một dòng trong `docs/ARCHITECTURE.md`:
   `Ngoại lệ ARM64: (a|b|c) <mô tả> - docs/adr/NNNN-<tên>.md`.
   - (a) driver chế độ nhân (kernel-mode) hoặc driver máy in: lớp giả lập không chạy driver x64 trên máy ARM;
   - (b) thành phần nạp vào tiến trình ARM64 gốc của hệ thống: shell extension Explorer (menu chuột phải), IME, plugin của ứng dụng ARM64.
     DLL x64 không nạp được vào tiến trình ARM64. Lối khác: dựng riêng thành phần đó dạng ARM64EC thay vì cả app ARM64;
   - (c) tải nặng liên tục (xử lý nền dài, video thời gian thực) có số đo hiệu năng **và** pin của x64 giả lập so với ARM64 gốc.

   Chọn x64 mà sản phẩm có thành phần kiểu (b) ⇒ ghi đánh đổi vào ADR repo (vd. tsufiles: bản x64 mất menu chuột phải Explorer trên máy ARM).
2. **Bỏ ARM64 đã phát hành**: bản kê phiên bản (`APP_INTEGRITY.md`) `MUST` trỏ bản cài ARM64 đang có sang gói x64 (hoặc giữ mục `arm64`
   với URL gói x64) để updater của người dùng ARM64 không gãy im lặng. Giữ Release cũ, không xoá asset `arm64`.
3. **Kiến trúc/nền tảng phụ trong CI chỉ chạy tay**: job ARM64 (runner `windows-11-arm`, `*-arm`; đích `win-arm64`,
   `aarch64-pc-windows-msvc`, `/p:Platform=ARM64`) chạy bằng `workflow_dispatch` có ô chọn, mặc định tắt - không chạy trên PR, lần gộp
   `main` hay tag khi không ra gói phát hành. Cách làm gọn: thêm `inputs.arm64` (boolean, mặc định `false`) vào chính `ci.yml` và đặt
   `if: ${{ inputs.arm64 }}` cho job ARM64 - giữ được cache dùng chung (Zig, NuGet, cargo) mà không nhân đôi workflow. `MUST NOT` dùng
   `if:` đúng cả lúc push (vd. `inputs.arch != 'x64'`: khi push `inputs` rỗng nên vế này đúng). Tinh thần chung (mở rộng 2.4 điểm 1):
   **không job dài chạy mỗi lần gộp mà không ra sản phẩm.**
4. **Workflow của nền tảng đã dừng (2.4): XOÁ**, không giữ dạng "chỉ chạy tay" (vẫn phải bảo trì: Dependabot nâng action, va cổng 5g).
   Tệp đã dựng nằm trên Release bất biến, ghim SHA-256. Ghi lệnh khôi phục `git show <commit>:<đường dẫn>` vào ADR repo. Mã nền tảng
   (`ios/`, `macos/`, `Platform.*`, nhánh script) giữ theo 2.4 điểm 3.
5. **Vòng lập trình hằng ngày: cấu hình Debug, tiến trình x64**, kể cả trên máy Windows ARM - cách làm từng stack ở `TESTING_QUALITY.md`
   mục 9; mỗi repo có bản Windows có `docs/vi/PHAT-TRIEN.md` (mẫu `docs/templates/PHAT-TRIEN.md`).

Thi hành: `check-standards.sh` mục 5j (`scripts/check-kien-truc-phu.sh`, 24 ca test) - job Windows ARM64 tự chạy mà không có dòng
`Ngoại lệ ARM64:` trỏ ADR có thật ⇒ TRƯỢT; runner ARM không phải Windows (sản phẩm Linux được phép như Lotus Share) ⇒ LƯU Ý. Mục 5g: workflow
macOS/iOS chỉ còn `workflow_dispatch` ⇒ LƯU Ý "xoá".

### 2.3. Cổng Windows → Android

Bản Windows đã phát hành ổn định trên kênh chính (winget hoặc Microsoft Store + Release GitHub), 0 lỗi mức cao đang mở, đạt cổng
`APP_INTEGRITY.md` 8.1 + cổng egress (ADR-0008), website có khối tải Windows. Ghi ngày đạt cổng vào `docs/ARCHITECTURE.md` mục "Nền tảng".
Sản phẩm **đã** có bản Android phát hành trước ngày ADR này: giữ bảo trì + vá lỗi Android; việc tính năng mới làm Windows trước tới khi đạt
cổng (trừ khi chủ dự án ấn định khác ở mục 4).

### 2.4. Linux, macOS, iOS: dừng ngay, chủ dự án ấn định thời gian

1. Từ 02/12/2026 mọi repo (trừ Lotus Share với Linux) `MUST`: dừng dựng, ký, công chứng, kiểm thử, phát hành bản macOS/iOS/Linux; **gỡ
   hoặc tắt** job CI macOS/iOS/Linux-đóng-gói (runner `macos-*` tính phút ×10). Job Linux chỉ dùng để chạy test/lint (runner mặc định của
   CI) KHÔNG phải nền tảng - giữ.
2. **Không gỡ** bản đã phát hành, không xoá Release/gói trong kho APT/RPM/Homebrew; bản kê phiên bản đặt `paused: true` cho nền tảng đó
   (`APP_INTEGRITY.md` 2.1.1) để người dùng hiện có không bị khoá vì nền tảng khác ra bản. Bản đã phát hành chỉ còn ở trang Releases
   GitHub và kho gói - giao diện không dẫn tới (điểm 2a).
   Lỗi bảo mật mức cao ở bản đã phát hành của nền tảng đang dừng ⇒ báo chủ dự án quyết bản vá riêng (không tự dựng lại pipeline).
2a. **Giao diện không hiện nền tảng đã dừng** (bổ sung `v13.79.0`, phiếu `HD-0151`; thay câu cũ "Website ghi 'Tạm dừng phát triển' thay
   vì 'Sắp có'" và phương án A của phiếu `XD-0046`): website chính (danh bạ `tsumind.com`, `/apps`), website sản phẩm, giao diện app,
   README, hồ sơ cửa hàng `MUST` chỉ liệt kê nền tảng **đang phát triển hoặc đã có bản đang bảo trì**; `MUST NOT` hiển thị thẻ, bảng,
   biểu tượng, modal, ghi chú, câu hỏi thường gặp hay nút tải của Linux/macOS/iOS đã dừng - kể cả dòng "Tạm dừng phát triển", "Sắp có",
   "Coming soon". Lý do: giao diện gọn, sạch, không nhắc tới thứ người dùng không dùng được. Chi tiết và cổng `check-nen-tang-dung.py`:
   `PRODUCT_POLICY.md` mục 5.1 điểm 4a. Giữ nguyên: bản kê `paused: true` (dữ liệu máy đọc, không phải giao diện), Release/gói cũ,
   nhật ký phiên bản đã viết (lịch sử). Lotus Share làm Linux song song nên Linux của Lotus Share là nền tảng đang phát triển.
3. Giữ **khả năng chuyển**: lõi không phụ thuộc nền tảng, định danh (`com.tsumind.<x>`, bundle id) chốt sẵn; mã `ios/`, `macos/`, `linux/`
   đã có `MAY` giữ trong repo nhưng không dựng.
4. Khi tới lúc cần (Windows + Android đã đạt cổng, hoặc người dùng thật đề nghị) ⇒ agent **dừng và hỏi chủ dự án** (`AskUserQuestion`)
   thời gian bắt đầu cho từng nền tảng; nhận câu trả lời ⇒ ghi ngày vào `docs/PLAN.md` của repo thành Phase có dòng `⏰ <ngày>` + vào
   bảng mục 4 dưới đây (qua phiếu gửi bộ quy ước). Không tự chọn ngày.

### 2.4.1. Sản phẩm Windows có phần chạy trong WSL (bổ sung 02/12/2026, bộ quy ước `v12.1.0`, phiếu `KN1`)

Chủ dự án đồng ý đưa cách làm của tsuguard (ADR-0011 repo đó) thành mẫu chung. Phần chạy **bên trong WSL** của một sản phẩm Windows (cổng
Git, hook, daemon phục vụ mã nguồn người dùng Windows để trong WSL) là **một phần của bản Windows**, không phải nền tảng Linux, khi đủ:

1. CI (không phải máy dev) dựng tệp chạy Linux **liên kết tĩnh** (`x86_64-unknown-linux-musl` hoặc tương đương), không phụ thuộc glibc của
   từng bản WSL.
2. Tệp đó nằm **trong gói Windows đã ký** (`.exe`/winget/Scoop) cùng tệp `SHA256`; bản kê phiên bản (E1) chỉ có mục Windows.
3. Cài bằng lệnh của app Windows (vd. `<app>.exe wsl install [--distro]`): chép vào thư mục người dùng của WSL (`~/.local/bin`, không sudo,
   không `/usr`), kiểm SHA-256 sau khi chép rồi mới chạy bước cài trong WSL.
4. Updater Windows cài xong ⇒ đồng bộ lại mọi bản WSL đã đăng ký; phần trong WSL không tự cập nhật, không dùng mạng (ADR-0008).
5. Gỡ: gỡ trong từng bản WSL trước, rồi gỡ Windows.

Vẫn tính là **phát hành Linux** (đang dừng theo 2.4): asset `linux-*` riêng trong Release, `.deb`/`.rpm`, kho APT/RPM, AppImage, lệnh
`curl | sh`. Máy dev tự cài để dùng: `cargo install --locked` (hoặc tương đương) vào thư mục người dùng, KHÔNG trỏ hook vào `target/` của
repo (`cargo clean` là mất, agent sửa repo là sửa luôn mã đang canh nó).

### 2.5. Thi hành

- `scripts/check-standards.sh` (repo sản phẩm) mục 5f: workflow có `runs-on: macos-*` hoặc job tên/đích `ios`/`macos`/`apple` ⇒ TRƯỢT,
  trừ khi `docs/ARCHITECTURE.md` có dòng `Lịch nền tảng (ADR-0009): <nền tảng> từ <ngày>` và ngày đó đã tới. Linux đóng gói (`.deb`,
  `.rpm`, `AppImage`, Flatpak) cảnh báo, Lotus Share được miễn.
- `check-standards.sh` mục 5j: kiến trúc phụ chỉ chạy tay (mục 2.2.1).
- Phiếu con UT1 ở mọi repo trên máy; phiên điều phối theo dõi ở `logs/UT1_TRACKER.md`.

## 3. Hệ quả

- (+) Phút CI và thời gian dựng dồn vào Windows/Android; ít pipeline ký/công chứng phải bảo trì.
- (+) Người dùng hiện có trên macOS/Linux không mất bản đang chạy (`paused`).
- (-) Bản macOS/Linux đã phát hành đứng yên, có thể lạc hậu tính năng; vá bảo mật cần chủ dự án quyết từng lần.
- (-) Sản phẩm thiên về điện thoại (vd. quét tài liệu) phải làm Windows trước - chủ dự án `MAY` đảo cho từng sản phẩm, ghi ở mục 4.

## 4. Lịch nền tảng do chủ dự án ấn định

| Sản phẩm | Nền tảng | Từ ngày | Ghi chú |
| --- | --- | --- | --- |
| Lotus Share | Linux | 02/12/2026 (song song) | Ngoại lệ trong yêu cầu gốc |
| TsuScan | **Chỉ Android** (bỏ Windows) | 14/12/2026 (chủ dự án quyết, phiếu `XD-0064`; thay dòng "chỉ bản thử nghiệm" 09/12/2026, `XD-0043`) | Sản phẩm chỉ điện thoại: bản ổn định Android + Google Play không chờ Windows. Luồng cốt lõi là camera điện thoại. ADR repo `tsuscan` `docs/adr/0017-chi-android-dung-windows.md`, `app-integrity.json` `platforms: ["android"]` |
| TsuFiles | Linux | **DỪNG** (chủ dự án chốt 02/12/2026, thay MAC0 26/11) | Tắt dựng Linux trong `portable.yml`; giữ bản 2.4.x đã phát hành, bản kê `paused: true` |
| TsuFiles | macOS | **DỪNG - chưa ấn định** (chủ dự án chốt 02/12/2026, bỏ mốc "quý 1/2027" của ADR-0005 repo tsufiles) | Giữ bản 2.4.1 đã phát hành, bản kê `paused`; website ghi "tạm dừng phát triển" |
| (mọi sản phẩm khác) | Linux, macOS, iOS | chưa ấn định | Hỏi chủ dự án khi Windows + Android đạt cổng |
