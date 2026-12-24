# ADR-0015: Khay kiểm bản kê, huy hiệu bản cũ, modal khoá và xuất dữ liệu `.tsubak`

- **Trạng thái**: ĐÃ CHẤP NHẬN
- **Ngày**: 03/12/2026
- **Người quyết định**: chủ dự án (mục 2.2: "chỉ báo ở khay" + huy hiệu chấm than vàng/đỏ, phiếu `20261203-HD9` bộ quy ước);
  phần còn lại phiên `tsuguard` theo ủy quyền chọn phương án của chủ dự án (03/12/2026)
- **Liên quan**: ADR-0013 mục 2.4 (khoá giao diện, bảo vệ vẫn chạy), ADR-0014 (khay không giữ WebView nền), `APP_INTEGRITY.md`
  2.2 + I6, `LOCAL_SYNC.md` mục 9, tsulink ADR-0002/ADR-0006 (khuôn `.tsubak` bản 1), Phase PK trong `docs/PLAN.md`

## 1. Bối cảnh

Mục P7 "Khay: kiểm bản kê khi mở + 6 giờ/lần, modal khoá vi/en" còn ba điểm chưa chốt: (a) khay chạy nền với cửa sổ đóng
phát hiện bản mới thì làm gì; (b) nút **Xuất dữ liệu** bắt buộc trong modal (I6) cần khuôn `.tsubak` (zip, mã hoá Argon2id +
secretstream XChaCha20-Poly1305 mặc định bật) mà Tsu Guard chưa có; (c) kiểm bản kê chạy từ khay làm pha nền của
`scripts/do-mang.sh khay` không còn 0 yêu cầu.

## 2. Quyết định

1. **Kiểm**: phần Rust của khay gọi `tsuguard(.exe) update check --json` (tiến trình con, client mạng DUY NHẤT vẫn là CLI -
   ADR-0013) lúc khay khởi động, khi người dùng mở cửa sổ mà lần kiểm cuối ≥ 30 phút, và mỗi 6 giờ. Hạn 5 giây nằm trong CLI;
   lỗi mạng ⇒ CLI dùng bản đệm, khay không khoá vì lỗi. Đường dẫn CLI cố định, KHÔNG tra `PATH`: cạnh tệp khay (gói Windows);
   bản dev Linux thêm `~/.local/bin/tsuguard`, `~/.cargo/bin/tsuguard`. Không thấy CLI ⇒ trạng thái "không rõ", không khoá.
   Khay chỉ đọc JSON (`gate`, `latest`, `url`, `version`), không tự quyết luật cổng.
2. **Chỉ báo ở khay (chủ dự án chọn)**: cửa sổ đóng ⇒ KHÔNG tự bật cửa sổ. Biểu tượng khay đổi sang bản có **huy hiệu chấm than
   góc dưới phải**: **vàng** = chậm 1 bản, **đỏ** = chậm ≥ 2 bản (cách đếm theo phiếu HD9; trong lúc bộ quy ước chưa chốt: đỏ khi
   khác số hiệu `major.minor` hoặc khoá dính đã quá 30 ngày, vàng các trường hợp còn lại). Tooltip + mục menu đầu: "Có phiên bản
   mới - cần cập nhật" / "Đã cũ nhiều phiên bản - cần cập nhật ngay". Huy hiệu tự dựng theo tiêu chí HD9 (bóng kính 3D, gradient,
   bản 16-32 px đơn giản hoá), sinh tái lập bằng script; thay bằng bộ chung khi bộ quy ước phát hành.
3. **Modal khoá** khi người dùng mở cửa sổ và cổng là `update_required`: toàn màn, `role="alertdialog"` + `aria-modal`, bẫy focus,
   Esc/bấm nền vô hiệu, không nút đóng; nội dung + hai nút nguyên văn vi/en (`APP_INTEGRITY` 2.2) theo ngôn ngữ hệ thống, test so
   nguyên văn với `tsuguard_core::update::lock_text`. **Cập nhật ngay** ⇒ `tsuguard update install` (E2, mở bộ cài đã kiểm);
   khi updater chưa có khoá phát hành (`keys::RELEASE` rỗng, chỉ trước 24/12/2026) hoặc lỗi ⇒ mở `url` của bản kê CHỈ khi `is_update_url`.
4. **Xuất dữ liệu = `.tsubak` bản 1 đúng khuôn tsulink**: chép NGUYÊN module `tsubak` của tsulink (mật mã `TS 01` qua dryoc
   thuần Rust `=2.0.1`, zip, bản kê SHA-256, chống zip bom/đường dẫn thoát) vào crate mới `crates/tsuguard-tsubak`, ghi commit
   nguồn + sha256 từng tệp trong `SOURCE.md`, giữ 36 vector đối chiếu chéo làm test. KHÔNG phụ thuộc crate `tsulink` (kéo
   tokio/rustls/automerge - mã mạng vào công cụ bảo mật; repo Private ⇒ CI cần token đọc chéo). Đề xuất tsulink tách crate
   `tsubak` không mạng (phiếu gửi tsulink); khi có ⇒ thay bản chép bằng phụ thuộc ghim.
   - CLI `tsuguard export --out <tệp.tsubak> [--no-encrypt]`: mật khẩu đọc từ stdin (không qua đối số/biến môi trường), ≥ 10 ký tự
     NFKC; mặc định MÃ HOÁ (dữ liệu D2: lịch sử phát hiện đã che, cấu hình, chính sách). Gồm: `history.jsonl` (+ bản lưu
     `*.pre-rekey-*`), `config.toml`, tệp đồng ý/allowlist; KHÔNG gồm khoá HMAC/DPAPI, mốc neo, bộ đệm cập nhật, tệp khoá.
     `update::allowed_when_locked` thêm `export`.
   - Khay: hộp chọn nơi lưu của hệ thống (plugin dialog Tauri) + nhập mật khẩu hai lần trong modal ⇒ chuyển cho CLI qua stdin.
     Dữ liệu cảnh báo phía WSL (daemon) xuất bằng `tsuguard export` trong WSL; khay Windows xuất phần Windows và ghi rõ điều đó.
5. **Mạng**: pha nền của khay nay có E1 của tiến trình con `tsuguard.exe` (CONNECT `tsumind.com:443`). `do-mang.sh khay` đổi tiêu
   chí pha nền: chỉ chấp nhận yêu cầu tới `UPDATE_HOSTS` từ tiến trình CLI, 0 yêu cầu của WebView2/khay; `network-egress.json`
   ghi khay gọi E1 qua CLI.

## 3. Phương án đã bác

| Phương án | Lý do bác |
| --- | --- |
| Tự bật cửa sổ + modal khi phát hiện bản mới | Chủ dự án chọn chỉ báo ở khay; bật WebView nền ngược ADR-0014 |
| Nút Xuất dữ liệu tạm mở thư mục dữ liệu | Không đúng `LOCAL_SYNC` 9 (một tệp, mã hoá mặc định) |
| Phụ thuộc crate `tsulink` | Kéo mã mạng + bất đồng bộ vào Tsu Guard; repo Private cần token đọc chéo trong CI |
| Tự viết lại mật mã `.tsubak` | Mất vector chéo; rủi ro mật mã tự chế |
| Plugin updater của Tauri | Đã bác ở ADR-0013 |

## 4. Hệ quả

- Thêm phụ thuộc: `dryoc =2.0.1`, `zip`, `flate2` (zlib-rs), `unicode-normalization`, `zeroize`, `sha2` (qua `cargo deny` +
  `cargo audit`); khay thêm `tauri-plugin-dialog`. THREAT_MODEL thêm mục xuất dữ liệu (mật khẩu, tệp tạm, quyền tệp).
- `PRIVACY.md` thêm câu về xuất dữ liệu (chỉ ghi tệp người dùng chọn, không gửi đi) ⇒ lên v6, đồng ý S6 cũ hết hiệu lực (chưa ai bật).
- Bản chép `.tsubak` phải đồng bộ khi tsulink sửa lỗi khuôn bản 1 (theo dõi qua phiếu tới tsulink).

## 5. Phụ lục PK3 (03/12/2026) - điều chỉnh khi thực thi

Theo ủy quyền chọn phương án; không đổi quyết định của chủ dự án ở mục 2.2.

1. **Đếm `k` theo bộ quy ước 13.14.0** (`APP_INTEGRITY.md` 2.6, phiếu HD9R) thay cách tạm ở mục 2.2 (`major.minor`, khoá dính
   > 30 ngày): `k` = số phiên bản trong `recent` (ưu tiên `platforms.windows.recent`) lớn hơn bản đang chạy; thiếu `recent` ⇒ 1.
   Đếm trong `tsuguard_core::update::decide` (`Gate::UpdateRequired.behind`); `update check --json` thêm `behind`, `badge`.
   `recent` sai kiểu bị bỏ qua, KHÔNG làm hỏng mục sản phẩm (hỏng ⇒ mất cổng).
2. **Khoá dính mang huy hiệu**: 2.6 nói bản kê hết hạn ⇒ không huy hiệu, nhưng ADR-0013 2.4 giữ khoá khi bản kê đã ký (dù hết
   hạn) từng báo bản mới. Biểu tượng phải nói cùng điều với modal ⇒ huy hiệu có khi và chỉ khi cổng là `update_required`.
3. **URL "Cập nhật ngay"** lọc bằng `is_trusted_page` (đúng repo `tsumind-org/tsuguard` hoặc `tsumind.com`) thay `is_update_url`
   (mọi đường dẫn `github.com`) - chặt hơn.
4. **Biểu tượng**: dùng bộ chung - `scripts/ghep-huy-hieu-khay.sh` gọi `ghep-huy-hieu.mjs` (sharp `0.35.5` cài vào thư mục tạm,
   không thêm phụ thuộc vào repo), đầu ra PNG 16-64 px thường + `-hc` ở `apps/tray/src-tauri/badges/` (`--kiem` so từng byte).
   Không còn huy hiệu tự dựng. Cỡ theo hệ số phóng màn hình (16 px × scale). Tương phản cao đọc registry
   `HKCU\Control Panel\Accessibility\HighContrast` (`winreg`, không `unsafe`); ngôn ngữ đọc `Control Panel\International\LocaleName`.
5. **Overlay thanh tác vụ** qua `WebviewWindow::set_overlay_icon` của Tauri (chỉ khi cửa sổ mở - nút thanh tác vụ chỉ có lúc đó).
   Tauri không nhận chuỗi mô tả của `SetOverlayIcon` ⇒ nhãn trợ năng đặt ở tiêu đề cửa sổ + tooltip khay.
6. **Bản Windows dev** (không phải gói) dựng khay ở thư mục khác CLI ⇒ chỉ bản **debug** tìm thêm `%USERPROFILE%\.cargo\bin`.

## 6. Phụ lục PK4 (04/12/2026) - điều chỉnh khi thực thi

Theo ủy quyền chọn phương án; không đổi quyết định của chủ dự án.

1. **Hộp chọn nơi lưu mở từ phía Rust**, không cấp `dialog:*` cho WebView: lệnh `export_data(password)` không nhận đường dẫn
   (trước PK4 nhận `path` từ giao diện). WebView không chọn được nơi ghi; capability giữ nguyên 10 lệnh. Tên người dùng gõ thiếu
   đuôi ⇒ thêm `.tsubak`, khi đó không truyền `--overwrite` (hộp hệ thống chưa hỏi ghi đè cho tên đã thêm đuôi).
2. **Văn bản khoá vi/en ở lõi**: `tsuguard_core::update::lock_text_in(lang, cũ, mới)` trả tiêu đề, thân, hai nút; khay gửi trong
   trường `lock` của `update_gate`/`update-gate`, giao diện chỉ hiển thị. Test lõi đọc bảng `APP_INTEGRITY.md` 2.2 của `.standards/`
   và so từng ô ⇒ bộ quy ước đổi chữ thì test đỏ. `lock_text` (CLI, tiếng Việt) dùng chung nguồn.
3. **Không đóng được** trong WebView Chromium: ngoài chặn `cancel`, đặt `closedby="none"` và mở lại nếu hộp vẫn bị đóng (CloseWatcher
   cho Esc lần hai đóng hộp khi không có thao tác người dùng). Không thêm câu chữ nào ngoài bảng 2.2; dòng trạng thái chỉ báo kết quả
   "Cập nhật ngay".
4. **Xuất dữ liệu cũng ở cửa sổ chính** (mục "Dữ liệu"), không chỉ trong modal (`LOCAL_SYNC.md` mục 9). Hộp xuất: mặc định mã hoá, mật
   khẩu hai lần, ≥ 10 điểm mã sau NFKC (đếm như `tsubak`); bỏ mã hoá ⇒ cảnh báo rõ; khay Windows ghi rõ dữ liệu trong WSL xuất riêng.
5. **Sửa lỗi PK3**: `export --json` in JSON nhiều dòng, khay chỉ đọc dòng cuối ⇒ luôn báo "kết quả không đọc được"; nay đọc cả stdout.

## 7. Phụ lục KN-0005 (04/12/2026) - thay bản chép bằng crate `tsubak` của tsulink

Điều kiện ở mục 2 điểm 4 ("khi có ⇒ thay bản chép bằng phụ thuộc ghim") đã đạt: tsulink tách crate `tsubak` không mạng/không
async (phiếu KN10 ⇒ KN-0005, thẻ `v0.11.0`, commit `3bfd5c5`), repo tsulink Public ⇒ CI không cần token đọc chéo.

- `crates/tsuguard-tsubak` bị gỡ; `crates/tsuguard-cli` + `fuzz/` phụ thuộc `tsubak = { git = ".../tsulink", rev = "<40 hex>" }` -
  ghim **commit** (thẻ dời được, `rev` + `Cargo.lock` thì không); `deny.toml` chỉ mở `allow-git` cho đúng repo tsulink.
- API trùng bản chép (8 biến thể `Error`, `CancelToken`, `Control`) ⇒ mã gọi chỉ bỏ dòng `use tsuguard_tsubak as tsubak`.
- Vector: test nội bộ của crate chỉ chạy ở CI tsulink ⇒ Tsu Guard giữ bản sao trùng từng byte ở `testdata/tsubak/` và chạy lại
  qua API công khai (`crates/tsuguard-cli/tests/tsubak_vector.rs`: luồng `TS 01` + 16 đột biến phải hỏng, KDF/unlock, 3 tệp mẫu).
  `scripts/doi-chieu-tsubak.sh` đổi vai: đối chiếu tsulink ĐANG phát triển (thư mục cục bộ) với bản đang ghim - chạy trước khi nâng `rev`.
- Nâng `rev` = PR riêng: đổi `rev`, chạy `tsubak_vector` + `doi-chieu-tsubak.sh` + fuzz `tsubak_*`. Cần API mới ⇒ phiếu `HD` tới tsulink.

## Sửa đổi 14/12/2026 (HD-0205, APP_INTEGRITY 2.2 v2.8.0)

"Toàn màn" ở mục 3 nghĩa là modal phủ toàn bộ cửa sổ CỦA Tsu Guard, không phải toàn màn hình hệ điều hành. Cửa sổ chứa modal là
cửa sổ cỡ vừa (960x680), không phóng to, không luôn-trên-cùng, thu nhỏ/chuyển app khác được; X/Alt+F4 huỷ cửa sổ (khay vẫn chạy,
ADR-0014), "Thoát" ở khay đóng hẳn. Khoá giữ nguyên ở phạm vi sản phẩm. Test giữ bất biến: `cua_so_modal_khoa_khong_che_phan_mem_khac`
(`apps/tray/src-tauri/src/update_gate.rs`) + `Gate.test.tsx`.
