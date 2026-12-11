# CHUẨN KIỂM THỬ VÀ CHẤT LƯỢNG MÃ (v2.6.0)

> **v2.6.0** (09/12/2026, bộ quy ước v13.68.0, phiếu KN-0043 từ tsuscan): mục 6.1 cache Gradle cho job build Android/Flutter (tránh 429
> Maven Central), không cache ở job ký phát hành, dọn cache PR đã đóng.

> **v2.5.0** (08/12/2026, bộ quy ước v13.56.0, phiếu KN-0035 từ tsufiles): mục 7 công cụ sửa hàng loạt mặc định chỉ kiểm, cờ lạ thoát khác 0.

> **v2.4.0** (04/12/2026, bộ quy ước v13.31.0, phiếu KN-0021 từ tsulink): mục 5 bẫy `panic = "abort"` ở biên FFI của Rust.

> **v2.3.1** (04/12/2026, bộ quy ước v13.24.0, phiếu KN-0006 từ tsuscan): mục 5 hai bẫy test widget Flutter (`pump()` sau `enterText`,
> SnackBar che nút ở đáy).

> **v2.3.0** (04/12/2026, bộ quy ước v13.22.0, gợi ý từ tsuguard - AKB ISS-20261204-0113-78c3): mục 5 bẫy `ETXTBSY` khi test ghi
> tệp thực thi giả rồi chạy ngay trong tiến trình nhiều luồng.

> **v2.1.0** (03/12/2026, bộ quy ước v13.10.0, phiếu `KN5` từ tsufiles): mục 9 vòng lập trình Debug x64 theo từng stack, mục 10 độ chính
> xác chuyển đổi đặt trên thời gian build, mục 11 nguyên tắc tinh gọn. Nền: ADR-0009 mục 2.2.1 (một target Windows `x64`).

## 1. Nguyên tắc

1. **Test tồn tại để bạn dám sửa mã.** Không phải để đạt chỉ tiêu phần trăm.
   Một bộ test không cho bạn tự tin refactor là bộ test hỏng.
2. **Mỗi lỗi sửa xong phải kèm một test tái hiện nó.** Không có test thì lỗi sẽ
   quay lại - chỉ là chưa biết lúc nào.
3. **Test phải chạy nhanh và ổn định.** Test lúc xanh lúc đỏ tệ hơn không có
   test: nó dạy cả nhóm bỏ qua màu đỏ.

## 2. Tháp kiểm thử

| Tầng | Tỉ trọng | Đối tượng | Bắt buộc |
| --- | --- | --- | --- |
| Unit | ~70% | Hàm thuần, logic nghiệp vụ, hàm chuẩn hóa dữ liệu | `MUST` |
| Integration | ~20% | API, truy cập database, luồng nhiều thành phần | `MUST` |
| E2E | ~10% | Kịch bản người dùng quan trọng nhất | `SHOULD` |

Đặt unit test **cạnh mã nguồn** trong `features/`; test tích hợp và E2E đặt ở
`tests/` theo `PROJECT_STRUCTURE.md`.

## 3. Bắt buộc phải có test

Không phụ thuộc tỉ lệ bao phủ, những chỗ sau `MUST` có test:

- Mọi hàm xử lý xác thực, phân quyền, kiểm tra quyền sở hữu đối tượng.
- Mọi hàm sanitize và validate đầu vào.
- Mọi hàm chuẩn hóa tiếng Việt (`viNormalizeText`, `viRemoveDiacritics`,
  `viWordCount`) - xem `SEARCH_AND_FILTER.md`.
- Mọi phép tính tiền, thuế, ngày giờ.
- Mọi lỗi từng xảy ra ở production.

## 4. Bao phủ

- Ngưỡng tối thiểu cho mã mới trong PR: **80%** dòng.
- Ngưỡng cho toàn repo: `SHOULD` không giảm so với lần trước (cổng "không tụt").
- `MUST NOT` đuổi theo 100%. Test viết chỉ để nâng phần trăm là nợ kỹ thuật đội
  lốt chất lượng.

## 5. Chất lượng test

- Tên test mô tả **hành vi**, không mô tả hàm:
  `"trả về kết quả có dấu khi người dùng gõ không dấu"`, không phải `"test
  search()"`.
- Cấu trúc **Sắp xếp - Thực thi - Khẳng định** (Arrange - Act - Assert), tách
  rõ ba khối.
- Một test khẳng định **một hành vi**.
- `MUST NOT` có test phụ thuộc thứ tự chạy, phụ thuộc thời gian thật, hay phụ
  thuộc mạng. Cố định đồng hồ, giả lập mạng.
- `MUST NOT` có `sleep` cố định trong E2E. Chờ theo điều kiện.
- **Bẫy `ETXTBSY` ("Text file busy")**: test ghi một tệp thực thi giả (script giả lập lệnh) bằng `fs::write`/`open` trong chính tiến trình
  test rồi `exec` ngay sẽ chập chờn khi bộ chạy test đa luồng: luồng test khác đang `fork` thừa hưởng fd ghi còn mở ⇒ Linux từ chối chạy
  tệp. `MUST` ghi tệp thực thi giả qua **tiến trình con** (vd. `sh -c 'cat > f; chmod +x f'`) hoặc mở với `O_CLOEXEC` + đóng trước khi chạy
  và một helper chung cho cả bộ test (mẫu tsuguard `ghi_thuc_thi` ở `tsuguard-agent/src/test_support.rs`). Không "sửa" bằng thử lại/`sleep`.
- **Bẫy test widget Flutter** (phiếu KN-0006, tsuscan): (1) `tester.enterText(...)` rồi `tap` ngay nút chỉ bật khi biểu mẫu "dirty" sẽ
  trượt IM LẶNG (nút còn tắt ở khung hình cũ) ⇒ `await tester.pump()` giữa hai bước; (2) SnackBar/toast che nút ở đáy màn hình ⇒ chờ
  toast tắt (`pumpAndSettle` qua thời lượng toast) hoặc đóng nó trước khi bấm, và khẳng định kết quả của lượt bấm, không chỉ "không lỗi".
- **Bẫy `panic = "abort"` ở biên FFI** (phiếu KN-0021, tsulink): thư viện Rust chặn panic bằng `catch_unwind` (C ABI, cầu Dart) mà bản
  phát hành đặt `panic = "abort"` thì lớp chặn không chạy, một lỗi nội bộ làm sập cả app. Cargo bỏ qua thiết lập `panic` khi dựng test nên
  `cargo test --release` vẫn xanh. `MUST`: (1) profile phát hành dùng `panic = "unwind"`, đặt ở gốc workspace (Cargo không cho đặt riêng
  từng gói); (2) crate có `#[cfg(panic = "abort")] compile_error!("...");`; (3) CI chạy một example gây panic qua biên FFI bằng
  `cargo run --release --example <tên>`.
- Dữ liệu test `MUST` là dữ liệu giả. Không bao giờ dùng dữ liệu người dùng thật.

## 6. Cổng kiểm tự động

Mọi repo `MUST` có các cổng sau chạy trên PR và chặn merge:

| Cổng | Công cụ gợi ý theo ngôn ngữ |
| --- | --- |
| Định dạng mã | Prettier / `black` / `dotnet format` / `clang-format` |
| Lint | ESLint / Ruff / Roslyn Analyzers / clang-tidy |
| Kiểu tĩnh | `tsc --noEmit` / mypy / bật `TreatWarningsAsErrors` |
| Test + bao phủ | Vitest / pytest / xUnit / GoogleTest |
| Bảo mật | `SECURITY_BASELINE.md` mục 4.3 |
| Quy ước | `./scripts/check-standards.sh` |

TypeScript `MUST` bật `strict: true`. `MUST NOT` dùng `any` để cho qua lỗi kiểu -
dùng `unknown` rồi thu hẹp.

**Cổng kiểm tự viết phải được thử ÂM** (v2.2.0, phiếu KN-0003): bơm dữ liệu vi phạm rồi đọc **mã thoát**, không chỉ đọc chữ "ĐẠT". Bẫy
bash hay gặp: `{ kiem_a; kiem_b; } | tee bao-cao.md` hoặc `... | while read` - vế trước/sau `|` chạy trong subshell nên cờ lỗi đặt bên
trong không về shell cha ⇒ màn hình báo trượt mà cổng thoát 0. Ghi ra tệp rồi `cat`, hoặc dùng `< <(...)`. Tiêu chí đo "phải có" (vd.
≥ 1 yêu cầu E1) cần ngưỡng DƯỚI, không chỉ ngưỡng trên.

### 6.1. Cache phụ thuộc trong CI: build Android/Flutter (v2.6.0, phiếu KN-0043 từ tsuscan)

Runner GitHub dùng chung IP; job tải lại toàn bộ plugin Gradle mỗi lượt dễ bị Maven Central trả `429 Too Many Requests`, lộ ra thành lỗi
khó hiểu `Error resolving plugin [id: 'dev.flutter.flutter-plugin-loader']`. Gặp lỗi này chỉ ở CI ⇒ đọc `Caused by` tìm `429`/`Could not GET`,
KHÔNG sửa mã.

- Job build/test Android (kể cả `flutter build apk` kiểm thử) `SHOULD` bật cache Gradle có sẵn của `actions/setup-java` (giữ SHA ghim, không
  thêm action mới):
  ```yaml
  - uses: actions/setup-java@<SHA> # vX
    with:
      distribution: temurin
      java-version: '17'
      cache: gradle
      cache-dependency-path: |
        android/**/*.gradle*
        android/gradle.properties
        android/gradle/wrapper/gradle-wrapper.properties
        pubspec.lock
  ```
  Cache do lượt chạy PR ghi chỉ PR đó đọc được; chỉ lượt chạy trên nhánh mặc định ghi cache dùng chung.
- Job dựng bản **KÝ PHÁT HÀNH** `SHOULD NOT` dùng cache Gradle (tải sạch, tránh cache bị đầu độc đi vào bản ký); cân nhắc
  `gradle/verification-metadata.xml` để ghim checksum phụ thuộc.
- Repo gần hạn mức cache 10 GB: dọn cache `refs/pull/<n>/merge` của PR đã đóng (`gh cache list` rồi `gh cache delete <id>`, hoặc API
  `DELETE /repos/<o>/<r>/actions/caches/<id>`) để cache của nhánh mặc định không bị đẩy ra.

## 7. Chất lượng mã

- Một file **một trách nhiệm**. File vượt **400 dòng** `MUST` được cân nhắc tách.
- Một hàm `SHOULD` dưới 50 dòng và có **một** lý do để tồn tại.
- Hàm dùng chung ở **từ 2 nơi trở lên** `MUST` chuyển vào `src/utils/` hoặc
  `src/services/` (hoặc package dùng chung ở monorepo). Không copy-paste.
- Đặt tên nói rõ việc: `formatDateVN()`, `loadTokens()`. `MUST NOT` viết tắt mơ
  hồ (`d`, `tmp2`, `handleIt`).
- Comment giải thích **vì sao**, không giải thích **cái gì**. Mã đã nói cái gì rồi.
- `MUST NOT` để lại mã chết, mã bị comment, hay `console.log` gỡ lỗi trong PR.
- `MUST NOT` nuốt lỗi: `catch {}` rỗng bị cấm. Hoặc xử lý, hoặc ném lại kèm ngữ cảnh.
- **Công cụ sửa hàng loạt** (đổi tên, thay chuỗi, `git mv`, sửa nhiều tệp một lượt; phiếu KN-0035, tsufiles) `MUST`: (1) mặc định chỉ kiểm
  (dry-run, in việc sẽ làm), sửa thật chỉ khi có cờ rõ (`--ghi`); (2) cờ hoặc đối số không biết (kể cả `--help` khi công cụ không cài) ⇒ in
  cách dùng ra stderr và thoát khác 0, không bao giờ rơi vào chế độ sửa; Python dùng `argparse` (tự làm việc này), shell có nhánh `*)` thoát 2;
  (3) có test cho ca cờ lạ. Người chạy: đọc docstring (`sed -n 1,30p`) trước khi gọi công cụ chưa quen, và xem `git diff` trước commit.

## 8. Hiệu năng

Ngưỡng tối thiểu cho ứng dụng web công khai (đo bằng Lighthouse trên máy tầm
trung, mạng 4G mô phỏng):

| Chỉ số | Ngưỡng |
| --- | --- |
| Largest Contentful Paint | < 2.5s |
| Interaction to Next Paint | < 200ms |
| Cumulative Layout Shift | < 0.1 |
| Kích thước JS ban đầu | < 200KB đã nén |

- `MUST` đặt kích thước cố định cho ảnh và khung nhúng để không xô lệch bố cục.
- `MUST NOT` gây lỗi truy vấn N+1. Có test tích hợp đếm số truy vấn cho endpoint
  danh sách.

## 9. Vòng lập trình hằng ngày: Debug, tiến trình x64 (v2.1.0, ADR-0009 mục 2.2.1)

Sản phẩm phát hành một target Windows `x64`, nên vòng sửa-chạy-thử hằng ngày `MUST` dùng cấu hình **Debug** và chạy **tiến trình x64**,
kể cả trên máy Windows ARM (Prism giả lập x64): lỗi thấy được lúc phát triển trùng với lỗi người dùng gặp. Dựng Release/kiến trúc phụ
chỉ khi cần (CI chạy tay, ADR-0009 2.2.1 điểm 3).

| Stack | Vòng lặp nhanh | Lưu ý |
| --- | --- | --- |
| .NET | `dotnet build -c Debug` **không RID** (IL trung lập), chạy bằng host x64: `& "C:\Program Files\dotnet\x64\dotnet.exe" <app>.dll` | `MUST NOT` thêm `-r`/`-a x64` tại chỗ: làm lệch `packages.lock.json` với CI `--locked-mode`. Máy ARM cần cài SDK/runtime x64 song song (thư mục `dotnet\x64`) |
| Rust / Tauri | `rustup target add x86_64-pc-windows-msvc` một lần; `cargo run --target x86_64-pc-windows-msvc` / `cargo tauri dev --target x86_64-pc-windows-msvc` | Trên máy x64 bỏ `--target` (mặc định đã đúng). `Cargo.lock` không đổi theo đích. Trên máy ARM cần bộ công cụ MSVC x64 (VS Build Tools "x64/x86") |
| Flutter | `flutter run -d windows` (Debug) | Flutter chưa có cờ ổn định dựng Windows khác kiến trúc máy (đối chiếu lại khi nâng Flutter). Máy ARM: vòng lặp chạy bản gốc của máy là chấp nhận được; trước khi phát hành `MUST` chạy thử gói x64 do CI (`windows-latest`) dựng |

Mỗi repo có bản Windows `MUST` có `docs/vi/PHAT-TRIEN.md` theo mẫu [`templates/PHAT-TRIEN.md`](templates/PHAT-TRIEN.md): vòng lặp nhanh, cách
chạy tay kiến trúc phụ (`gh workflow run ci.yml -f arm64=true`), ngoại lệ ARM64 nếu có.

## 10. Độ chính xác chuyển đổi đặt trên thời gian build (v2.1.0)

Áp cho sản phẩm có chuyển đổi/xuất/nhập định dạng (tài liệu, ảnh, âm thanh, dữ liệu):

1. Kết quả `MUST` giữ đúng chữ, đường kẻ, hình và bố cục như tệp gốc. Đây là chất lượng sản phẩm, không đánh đổi.
2. Repo `MUST` có **bộ so sánh trước/sau** trên tệp mẫu thật (thư mục mẫu trong repo hoặc kho tài sản ghim SHA-256): so văn bản trích
   ra, số trang/khung, ảnh dựng lại theo ngưỡng sai khác điểm ảnh ghi rõ. Chạy trong CI cho PR chạm mã chuyển đổi hoặc cấu hình build/gói.
3. Mọi tối ưu build/gói (trimming, AOT, bỏ engine, đổi/nâng thư viện, đổi cờ biên dịch) `MUST` chạy bộ so sánh; kết quả đổi ⇒ **không
   gộp** cho tới khi sửa hoặc chủ dự án chấp nhận bằng ADR.
4. `MUST NOT` tinh gọn bằng cách hạ độ chính xác để rút thời gian build/CI.

## 11. Nguyên tắc tinh gọn (v2.1.0, kinh nghiệm phiếu TG1 tsufiles)

1. Mỗi cặp định dạng chỉ **một** đường chuyển chính: hai engine cho cùng việc cho kết quả khác nhau theo máy, người dùng không biết
   đường nào đã chạy.
2. Bỏ tính năng ngoài đối tượng mục tiêu của sản phẩm (`PRODUCT_POLICY.md` mục 2.2).
3. Đo build, CI và kích thước gói **trước và sau** mỗi đợt tinh gọn; ghi số vào `docs/PLAN.md`.
4. Bỏ tính năng người dùng đang thấy ⇒ di trú cài đặt (không để cài đặt mồ côi làm lỗi), ghi CHANGELOG, cập nhật website (phiếu `WEB`).
5. Đo trước khi giữ một target/job: job chạy mỗi lần gộp mà không ra sản phẩm là thuần chi phí (ADR-0009 2.2.1 điểm 3).
