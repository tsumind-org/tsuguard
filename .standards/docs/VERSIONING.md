# QUY ƯỚC PHIÊN BẢN (v3.4.0)

Hệ sinh thái TsuMIND dùng **ba** khuôn phiên bản cho ba thứ khác nhau. Nhầm lẫn
giữa chúng là nguồn gốc của phần lớn tranh cãi khi phát hành.

| Đối tượng | Khuôn | Ví dụ | Nơi quy định |
| --- | --- | --- | --- |
| Bộ quy ước `tsumind-standards`, thư viện/package npm | SemVer `MAJOR.MINOR.PATCH` | `3.7.0` | Mục 1 |
| Sản phẩm phát hành thành tệp cài (app, tool, game, bản fork) | `YY.M.DDNN` | `26.11.1704` | Mục 2 |
| Website | Không có phiên bản sản phẩm; thẻ deploy `deploy-YYYY.MM.DD.N` | `deploy-2026.11.17.9` | Mục 2.6 |

Từ v3.0.0 (bộ quy ước v3.7.0, 17/11/2026) mục 2 chuẩn hoá cả thẻ git, tiêu đề
Release, tên tệp đa nền tảng, mã nội bộ tăng dần, bản fork và thẻ deploy website -
trước đó tám kiểu thẻ cùng tồn tại (phiếu toàn hệ `20261117-V1`).

---

## 1. Phiên bản của bộ quy ước

Dùng **Semantic Versioning 2.0.0**, ghi ở file `VERSION` tại gốc repo trung tâm.

| Tăng số | Khi nào | Repo con phải làm gì |
| --- | --- | --- |
| **MAJOR** (`2.0.0` -> `3.0.0`) | Thay đổi phá vỡ: bỏ hoặc đổi tên token, siết một quy tắc từ `SHOULD` lên `MUST`, đổi cấu trúc thư mục bắt buộc | Đọc "Hướng dẫn nâng cấp" trong CHANGELOG, sửa code, rồi mới đồng bộ |
| **MINOR** (`2.0.0` -> `2.1.0`) | Bổ sung thuần: thêm token mới, thêm tài liệu mới, thêm quy tắc mức `SHOULD` | Đồng bộ được ngay, không cần sửa code |
| **PATCH** (`2.0.0` -> `2.0.1`) | Sửa lỗi diễn đạt, sửa liên kết hỏng, làm rõ câu chữ mà không đổi nghĩa | Đồng bộ được ngay |

**Quy tắc cứng:** thay đổi giá trị một token màu đang có là **MAJOR**, kể cả khi
chỉ để sửa lỗi. Lý do: mọi ảnh chụp giao diện, mọi test tương phản, mọi bản in
của mọi repo con đều đổi theo. Đó là định nghĩa của phá vỡ.

### 1.1. Quy trình phát hành bộ quy ước

1. Sửa nội dung trên nhánh riêng.
2. Cập nhật `VERSION`.
3. Ghi vào `CHANGELOG.md`. Nếu là MAJOR, `MUST` có mục **Hướng dẫn nâng cấp** với
   các bước cụ thể, không phải mô tả chung chung.
4. Chạy `node scripts/build-tokens.mjs` nếu có đụng token.
5. Chạy `./scripts/make-manifest.sh`.
6. Chạy `./scripts/check-standards.sh` - phải đạt.
7. Mở PR, được duyệt, merge vào `main`.
8. Tạo nhãn: `git tag -a v3.7.0 -m "..."` rồi `git push --tags`.
9. Tạo GitHub Release, dán phần CHANGELOG tương ứng.

### 1.2. Nhãn git

`MUST` đặt nhãn dạng `vMAJOR.MINOR.PATCH` (có chữ `v`), nhãn có chú thích
(`-a`), trỏ vào commit trên `main`. Repo con ghim bằng chính nhãn này.

---

## 2. Phiên bản của sản phẩm phát hành thành tệp cài

### 2.1. Chuỗi phiên bản

`YY.M.DDNN`:

- `YY` = 2 số cuối của năm.
- `M` = tháng, **không** có số 0 ở đầu.
- `DD` = ngày, 2 chữ số.
- `NN` = số thứ tự phát hành **trong ngày**, 2 chữ số, bắt đầu từ `01`.

Ví dụ bản đầu tiên ngày 17/11/2026: `26.11.1701`. Chuỗi này là SemVer hợp lệ
(`MAJOR.MINOR.PATCH` toàn số) nên mọi trình so sánh SemVer xếp đúng thứ tự thời gian.

**Vì sao không dùng SemVer ngữ nghĩa cho app:** người dùng cuối không quan tâm số
nào là phá vỡ. Họ cần biết bản mình đang chạy có mới không, và mới bao lâu rồi.
Khuôn theo ngày trả lời được câu đó ngay từ tên tệp.

### 2.2. Bảng khuôn (MUST cho mọi bản phát hành kể từ v3.7.0)

| Đối tượng | Khuôn | Ví dụ |
| --- | --- | --- |
| Thẻ git phát hành | `v` THƯỜNG + đúng phiên bản; không tiền tố tên, không hậu tố | `v26.11.1704` |
| Bản thử | thêm `-beta.N` / `-rc.N`; Release đánh dấu Pre-release | `v26.11.1801-beta.1` |
| Tiêu đề GitHub Release | `{Tên sản phẩm} {phiên bản}` | `TsuContact 26.11.1601` |
| Tệp phát hành | `{tên-gói}_{phiên bản}_{os}-{arch}[-{loại}].{ext}`; `os` ∈ `windows`, `macos`, `linux`, `android`, `ios`; `arch` ∈ `x64`, `x86`, `arm64`, `universal` | `tsucwico_26.11.1801_windows-x64-setup.exe` |
| Tệp kiểm | `SHA256SUMS.txt` (+ `SHA256SUMS.txt.sigstore.json`) - đúng tên này | |
| Phiên bản trong mã/manifest | = phiên bản sản phẩm (không `v`) | `26.11.1704` |
| Android `versionCode` | số nguyên `YYMMDDNN` - tháng LUÔN hai chữ số (mục 2.2.1) | `26111704`; `27.1.0101` ⇒ `27010101` |
| iOS `CFBundleVersion` | `YY.M.DDNN` (`CFBundleShortVersionString` cũng vậy) | `26.11.1704` |
| iOS bản TestFlight liên tục (đẩy `main`, v3.1.0) | `CFBundleShortVersionString` = `YY.M.DD99` (`NN = 99` dành riêng, nhãn phát hành `MUST NOT` dùng), `CFBundleVersion` = `run_number + APPLE_BUILD_OFFSET`; chỉ thử nội bộ - [`APPLE_CICD.md`](APPLE_CICD.md) mục 8.4 | `26.11.2599` (build `57`) |
| Windows FileVersion / MSIX `Version` (4 phần) | `YY.M.DDNN.0` | `26.11.1704.0` |
| Gói Linux (deb/rpm) | `{phiên bản}-{revision}` do kho đặt | `26.11.1704-1` |

**Ngày 01-09 ở bốn phần của Windows** (KN-0026): mỗi phần là SỐ nên Windows bỏ số 0 đầu: `26.12.0501` ⇒ FileVersion `26.12.501.0`. Bước kiểm của CI `MUST` so
dạng số, không so chuỗi: `win=$(awk -F. '{ printf "%d.%d.%d", $1, $2, $3 }' <<<"$BASE")` rồi so `$win.0`. So chuỗi thì chỉ hỏng ở chín ngày đầu tháng.

`{loại}` khi một nền tảng có nhiều tệp: `setup` (bộ cài), `portable`, `msi`,
`msix`, `appimage`; Android `.apk`/`.aab`, macOS `.dmg`/`.pkg`.

Regex nghiệm thu thẻ: `^v[0-9]{2}\.[1-9][0-9]?\.[0-3][0-9][0-9]{2}(-(beta|rc)\.[0-9]+)?$`
(`check-standards.sh` mục 5b cảnh báo khi thẻ mới nhất của repo có
`packaging/package.json` lệch khuôn).

### 2.2.1. Android `versionCode` (MUST, v3.2.0, phiếu KN-0034)

Công thức: `versionCode = YY × 10⁶ + M × 10⁴ + DDNN`, tức chuỗi `YYMMDDNN` với tháng **luôn hai chữ số**
(độ rộng cố định 8 chữ số). Phiên bản `YY.M.DDNN` giữ tháng một chữ số; chỉ mã số nội bộ mới đệm `0`.

| Phiên bản | `versionCode` đúng | Viết sai (nghĩa đen `YYMDDNN`) |
| --- | --- | --- |
| `26.12.0401` | `26120401` | `26120401` (trùng, vì tháng 12 có hai chữ số) |
| `27.1.0101` | `27010101` | `2710101` - 7 chữ số, NHỎ hơn `26120401` ⇒ Android/Play coi là **hạ cấp**, từ chối cài/tải lên |

1. Mọi trường ghép thành mã số tăng dần `MUST` có độ rộng cố định; ví dụ và test `MUST` có ca biên (tháng 1, ngày 01), không chỉ ca
   "đẹp" (tháng 11).
2. Phát hành APK ngoài Play cho cập nhật một chạm ([`APP_INTEGRITY.md`](APP_INTEGRITY.md)) `MUST NOT` dùng
   `flutter build apk --split-per-abi`: Flutter cộng `1000 × mã ABI` (armeabi-v7a 1, arm64-v8a 2, x86_64 4) vào `versionCode`, nên tệp tách
   theo ABI lệch mã với bản universal/bản dựng riêng (cài chéo thành hạ cấp), và phần cộng rơi đúng vào vùng `DDNN`
   (`27010101 + 2000 = 27012101` trùng mã bản `27.1.2101`). Dựng riêng từng tệp (`--target-platform`) với **cùng** `versionCode`. Gói `.aab`
   lên Play không bị ảnh hưởng. Repo fork giữ cơ chế mã theo ABI của upstream (vd. `versionCode × 10 + ABI`) chỉ khi nó vẫn tăng đơn điệu
   và không chồng vùng `DDNN`, ghi lý do trong ADR của repo.
3. Cổng: `check-standards.sh` mục 5l TRƯỢT khi `pubspec.yaml` (`version: YY.M.DDNN+<mã>`) hoặc Gradle khai hằng `versionName`/`versionCode`
   lệch công thức (Gradle: chỉ dòng hằng trọn vẹn, ghép trong cùng khối `{...}`; biểu thức/biến và mã tính lúc dựng không kiểm được).
   Workflow phát hành `SHOULD` kiểm lại khi tính mã từ thẻ.

### 2.3. Bản fork của dự án khác

Phiên bản sản phẩm theo đúng mục 2.2. Phiên bản gốc ghi ở Release notes và màn hình
Giới thiệu ("Dựa trên LocalSend 1.18.2"), **KHÔNG** nhét vào chuỗi phiên bản
(`2.4.1-vn.1`, `2.0.0-lotus.7` là khuôn cũ).

### 2.4. Chuyển khuôn an toàn (MUST)

1. **Thẻ đã phát hành KHÔNG đổi tên, KHÔNG xoá** - updater, winget, Scoop, kho gói
   trỏ vào chúng. Khuôn mới chỉ áp cho bản phát hành KẾ TIẾP.
2. **Trước khi đổi khuôn ở app có trình cập nhật:** đọc mã so sánh phiên bản của
   updater ĐÃ CÀI ngoài máy người dùng và chứng minh bằng test rằng bản mới được coi là
   MỚI HƠN bản cũ (vd `26.11.2001` > `2.4.1` theo SemVer; regex nhãn của updater nhận
   `v26.11.2001`). Không chứng minh được ⇒ phát hành bản cầu nối hoặc giữ khuôn cũ,
   ghi lý do trong ADR.
3. **Mã nội bộ chỉ tăng:** Android `versionCode` mới PHẢI lớn hơn mã đã lên Google
   Play / đã cài; Windows FileVersion và MSIX `Version` cũng vậy.
4. **Đồng bộ CÙNG lúc** mọi nơi đọc nhãn/tên tệp: `packaging/package.json`
   (`release.tagRegex`, `assets.*.file`), manifest Scoop (`checkver`, `autoupdate`),
   cask Homebrew (`livecheck`, `url`), `linux-packages/products.json`, winget, Microsoft
   Store, Google Play, khối "Cài bằng lệnh", trang tải về. Thiếu một nơi ⇒ kênh đó
   đứng ở bản cũ im lặng.

### 2.5. Màn hình Giới thiệu và `--version`

Phiên bản hiện cho người dùng (màn hình Giới thiệu, `--version`, tsumind.com/apps,
tiêu đề Release, tên tệp) `MUST` trùng nhau từng ký tự.

### 2.6. Website

Website không có phiên bản sản phẩm. Mỗi lần phát hành production `SHOULD` gắn thẻ
deploy `deploy-YYYY.MM.DD.N` (N đếm trong ngày, bắt đầu 1) - tiền tố `deploy-` để
không lẫn với thẻ `v` của app. CHANGELOG ghi mỗi thẻ một dòng.

### 2.7. Trần trễ phát hành (MUST, HD-0252)

Bản vá đã gộp mà chưa phát hành thì người dùng vẫn chưa được bảo vệ. Repo phát hành thành tệp cài:

1. Thay đổi người dùng thấy (`feat`, `fix`, `perf`, `security`, `revert`, `deps`) `MUST` tới Release trong **7 ngày** kể từ lúc gộp; bản vá bảo mật trong **24 giờ**.
2. Đo bằng `scripts/check-do-tre-phat-hanh.py [owner/repo]` (chỉ đọc), tính từ lúc gộp vào `main`; chưa có bản chính thức thì so với Pre-release mới nhất.
   Release không có tệp cài (thư viện, bộ quy ước) thì không áp dụng. Repo phát hành qua một repo khác (`tsumind-luyen-go-phim`) chưa đo được: tự theo dõi. `gh-ra-quet.sh --cong` gọi sẵn và tính là vi phạm. Cổng không chặn gộp PR.
3. Quá trần thì phiên của repo đó mở PR nâng phiên bản ngay, trước tính năng mới. Bước ký, attestation và Environment `release` có người duyệt giữ nguyên; agent không giữ khoá ký.
4. Phần chưa xong nằm sau cờ tắt mặc định để `main` luôn phát hành được, không lấy tính năng dở làm lý do hoãn.
5. Cần đóng băng (sự cố, pháp lý, chờ khoá updater) thì khai trong `app-integrity.json`:
   `"release_freeze": {"reason": "<lý do, từ 15 ký tự>", "until": "YYYY-MM-DD"}`, tối đa 90 ngày. Hết hạn thì cổng báo lại. Có bản vá bảo mật đang chờ thì `MUST` báo chủ dự án.
6. Sau khi Release công bố, website, bản kê phiên bản, Scoop và winget cập nhật theo ngay; kênh chưa tự động thì ghi lý do trong `AGENTS.md` của repo.
7. Phạm vi commit phải đúng: việc chỉ thuộc website, CI, công cụ ghi `feat(website)`, `fix(ci)`..., phụ thuộc phát triển ghi `deps-dev`; `web` và thiếu phạm vi được coi là
   người dùng thấy. Bản vá lỗ hổng `MUST` ghi mã CVE, GHSA hoặc RUSTSEC trong thông điệp, hoặc dùng loại `fix(security)`.

### 2.8. Nâng phiên bản bằng script (SHOULD, HD-0252)

`scripts/nang-phien-ban.py` tính bản kế từ thẻ và sửa số bản ở mọi tệp cùng lúc, thay cho sửa tay.

1. Khai một lần trong `app-integrity.json`: `"version_files": ["apps/x/pubspec.yaml", ...]`, gồm mọi tệp ghi số bản hiện tại. Không khai tệp ghi lịch sử (CHANGELOG, manifest bản cũ).
2. Trong worktree sạch tách từ `main` mới nhất: `--xem` để xem trước, `--ghi` để sửa. Mã thoát 3 là không có gì để phát hành.
3. Agent chạy cổng kiểm, mở PR `chore(release): nâng phiên bản <bản>`, duyệt và gộp như mọi PR. Script không commit, không gắn thẻ, không chạm khoá ký.
4. Mục `## [Chưa phát hành]` của `CHANGELOG.md` tự thành mục của bản kế; nên ghi vào đó ngay trong PR thay đổi.
5. Tệp `.toml`, `.json`, `.lock` đòi SemVer nên ngày 01-09 bỏ số 0 đầu (`27.1.501`); thẻ và nơi hiển thị vẫn đủ bốn chữ số (`27.1.0501`).

Không dùng workflow tự mở PR: GitHub không chạy CI cho PR do `GITHUB_TOKEN` mở, và `duyet-pr.py` không nhận tác giả đó. Việc nhớ do `gh-ra-quet.sh` lo (mục 2.7 điểm 2).

---

## 3. CHANGELOG

Mọi repo `MUST` có `CHANGELOG.md`, mới nhất trên cùng.

**App/tool** ghi mỗi bản một dòng:

```
26.8.2401 - 24/08/2026 - Sửa lỗi mất dấu tiếng Việt khi gõ nhanh trong ô tìm kiếm
```

**Website và thư viện** ghi theo đợt thay đổi:

```markdown
## 24/08/2026

- Thêm bộ lọc theo tác giả cho trang danh sách bài viết.
- Sửa lỗi trang tìm kiếm không giữ trạng thái khi bấm quay lại.
```

**Bộ quy ước** ghi theo phiên bản SemVer, xem `CHANGELOG.md` của repo này làm mẫu.

Quy tắc chung: viết cho **người đọc bản phát hành**, không phải cho người viết
code. "Sửa lỗi mất dấu tiếng Việt khi gõ nhanh" là dòng tốt; "refactor
useSearchInput hook" thì không.

---

## 4. Phiên bản của API

API công khai `MUST` gắn phiên bản vào đường dẫn: `/api/v1/...`.

- Thêm trường vào phản hồi, thêm tham số tùy chọn: **không** tăng phiên bản.
- Bỏ trường, đổi kiểu dữ liệu, đổi ngữ nghĩa, đổi mã lỗi: **phải** tăng phiên bản.
- Phiên bản cũ `MUST` còn sống tối thiểu **6 tháng** sau khi phiên bản mới ra,
  và `MUST` trả header `Deprecation` cùng `Sunset` trong thời gian đó.
