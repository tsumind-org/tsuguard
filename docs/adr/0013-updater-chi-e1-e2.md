# ADR-0013: Cổng phiên bản + updater - đường mạng duy nhất, chỉ E1/E2

- **Trạng thái**: ĐÃ CHẤP NHẬN (mục 4 chờ chủ dự án xác nhận - xem mục 8)
- **Ngày**: 03/12/2026
- **Người quyết định**: phiên `tsuguard` theo ủy quyền toàn phần của chủ dự án, bám `APP_INTEGRITY.md` (bộ quy ước
  v12.1.0) mục 1-2 và ADR-0008 bộ quy ước (dữ liệu tuyệt đối ở thiết bị, đường E1-E5)
- **Liên quan**: Phase PE (`docs/PLAN.md`), Phase P7 (đóng gói, ký), ADR-0010 (cấm sinh khoá ký trên máy hiện tại),
  ADR-0011 (bản WSL đi kèm gói Windows), `network-egress.json`, THREAT_MODEL T-U1..T-U4

## 1. Bối cảnh

Tsu Guard tới nay không có client mạng nào. Trước bản phát hành đầu, bộ quy ước bắt buộc: kiểm bản kê phiên bản có
chữ ký (E1) và chỉ cập nhật bằng gói đã ký (E2, `APP_INTEGRITY` I4), không gửi gì ngoài `X-Tsu-App` (I5). Đây sẽ là
đường mạng DUY NHẤT của sản phẩm, nên phải hẹp, có test, và không bao giờ làm yếu lớp bảo vệ.

## 2. Quyết định

1. **Lõi thuần trong `tsuguard-core::update`** (không mạng, có test): `version` (khuôn `YY.M.DDNN`, `-beta/-rc` cũ hơn
   bản chính), `jws` (JWS payload rời, chỉ `EdDSA`, cấm `crit`, `kid` phải được ghim), `manifest` (giới hạn 256 KiB ⇒ chữ
   ký ⇒ mới parse ⇒ `v == 1`, khung hạn ≤ 7 ngày, chưa hết hạn, không cũ hơn bản đệm), `release` (gói E2), `decide`
   (chốt chặn theo kênh + nền tảng mục 2.1.1, `paused`, URL lọc).
2. **Mạng chỉ trong CLI `tsuguard update`** (`crates/tsuguard-cli/src/update_cmd.rs`), `ureq` 3 + rustls/`ring`,
   chứng chỉ theo kho của hệ điều hành (`rustls-platform-verifier`), proxy theo biến môi trường/cấu hình Windows. Chỉ
   https; không User-Agent/Accept/Accept-Encoding tự động, không cookie; mọi GET và MỌI bước chuyển hướng phải trúng
   `UPDATE_HOSTS` (= `update_hosts` của `network-egress.json`, test giữ trùng). E1 không theo chuyển hướng.
3. **E1**: `GET https://tsumind.com/.well-known/tsudev/versions.json` + `.sig`, header duy nhất
   `X-Tsu-App: tsuguard/<phiên bản>/<kênh>/windows`, hạn 5 giây. Kiểm xong mới ghi đệm (quyền riêng tư, chữ ký trước bản
   kê) ở `<dữ liệu>/update/`. Lỗi mạng/bản kê hỏng ⇒ dùng bản đệm còn hạn, không khoá.
4. **Khoá chặt nhưng không bao giờ tắt bảo vệ** (siết 03/12/2026 theo yêu cầu chủ dự án). Khi bản kê có chữ ký nói có
   bản mới hơn cho kênh + nền tảng của bản đang chạy:
   1. **Khoá dính** (`update::decide_sticky`): bản kê còn hạn quyết trước; khi không có (ngoại tuyến, đệm quá
      `expires_at`), bản đệm đã qua chữ ký (bỏ qua hạn) từng báo bản mới ⇒ VẪN khoá. Chỉ bản kê có chữ ký mới hơn
      (`issued_at` không lùi) hoặc cài bản mới mới gỡ khoá. Bản hết hạn chỉ GIỮ được khoá, không bao giờ mở cổng hay
      khẳng định "đang mới nhất". Chặt hơn `APP_INTEGRITY` 2.2 (bản đệm hết hạn ⇒ bỏ) mà không trái: chữ ký vẫn bắt buộc.
   2. **Từ chối mọi lệnh tương tác** (`scan`, `posture`, `audit`, `hygiene`, `policy`, `install`, `wsl`, `shell`, `agent`
      trừ `ipc-relay`...) với mã thoát **4** + nội dung nguyên văn `APP_INTEGRITY` 2.2, kiểm ở `main` TRƯỚC khi phân lệnh,
      không mạng (chỉ đọc bản đệm + kiểm chữ ký). Danh sách được phép là danh sách trắng `update::allowed_when_locked`:
      `update` (cập nhật), `uninstall` (người dùng luôn gỡ được), `history` (xem/xuất dữ liệu - I6, không giam dữ liệu),
      `--version`/`help`, và lớp bảo vệ tự động `hook *`, `daemon`, `agent ipc-relay`.
   3. **Lớp bảo vệ vẫn chạy và tự nhắc**: cổng Git in một dòng "Tsu Guard đã cũ - cần cập nhật" mỗi lần commit/push, không
      đổi quyết định chặn/cho qua. Hook Claude/shell/publish (đầu ra là giao thức) và daemon không đọc cổng. Lý do: một công
      cụ bảo vệ tự tắt khi chưa cập nhật làm máy KÉM an toàn hơn (`SECURITY_BASELINE` 12.4) - kẻ tấn công chỉ cần chặn
      đường cập nhật là tắt được Tsu Guard.
   4. **Khay** (P7): modal toàn màn không đóng được (Esc/nút đóng/bấm nền vô hiệu, bẫy focus, đọc được bằng trình đọc màn
      hình), hai nút nguyên văn "Cập nhật ngay"/"Xuất dữ liệu"; kiểm khi mở, khi quay lại sau ≥ 30 phút, mỗi 6 giờ - gọi
      `tsuguard.exe update check --json` (một client mạng duy nhất).
   5. Không có cơ chế chống người dùng: xoá `<dữ liệu>/update/` gỡ được khoá dính trên máy của chính họ - đó là quyền của
      người dùng; Tsu Guard không ẩn tệp, không chống gỡ lỗi, không tự bảo vệ kiểu mã độc (`APP_INTEGRITY` I7).
5. **E2**: `GET <DOWNLOAD_BASE>/v<latest>/tsuguard_<latest>_update-windows-x64.json` + `.sig` (khuôn `APP_INTEGRITY` 2.7.1, đổi 24/12/2026
   từ `release.json`; `arch` và `asset` cũng nằm trong phần ký) (JWS EdDSA bằng **khoá phát hành Tsu Guard**, ghim ở
   `keys::RELEASE`), phiên bản nằm TRONG phần ký và phải bằng `latest` của bản kê + lớn hơn bản đang chạy; bộ cài tải từng
   khúc, dừng khi vượt cỡ đã ký, đúng SHA-256 mới đổi tên từ `.part`; rồi chạy bộ cài ngầm (`/S`) sau khi người dùng bấm cập nhật. `keys::RELEASE` ghim
   `tsuguard-updater-2026` từ 24/12/2026 (danh sách rỗng ⇒ `update install` từ chối và chỉ đưa trang tải). Không bao giờ ghim khoá test.
   Ngoại lệ so với yêu cầu "máy sạch" trước đây của ADR này và PLAN: chủ dự án chọn tự tạo khoá trên máy làm việc (Windows cài lại 22/12/2026, posture 0 IOC),
   khoá chỉ ở RAM lúc tạo, nạp thẳng vào Environment `release`, bản sao có mật khẩu để ngoại tuyến. Rủi ro còn lại: mã độc hay agent chạy cùng
   tài khoản đúng lúc đó có thể đọc được; nghi lộ thì phát hành bản ghim khoá mới và GỠ khoá cũ; bản đã cài chỉ tin khoá
   cũ nên bản chuyển tiếp phải ký bằng khoá cũ, hoặc người dùng tải và cài tay.
6. **Phạm vi cổng**: chỉ bản Windows có phiên bản đúng khuôn. Bản tự dựng (`0.1.0`, `cargo install`) và bản trong WSL
   (cập nhật bằng `tsuguard.exe wsl sync`, ADR-0011) ⇒ `NotApplicable`. Kênh `scoop` nhận diện qua đường dẫn
   `\scoop\apps\tsuguard\`; winget dùng chung bộ cài GitHub nên là kênh `github`.
7. **Test cổng phát hành** "bản cũ thấy yêu cầu cập nhật" (`APP_INTEGRITY` 6, 8.1): phiên bản giả lập đặt LÚC DỰNG qua
   `TSUGUARD_GATE_TEST_VERSION` (không có biến lúc chạy nào đổi được URL, khoá hay phiên bản). Workflow phát hành (P7) dựng
   bản đó, chạy trên bản kê thật đã có mục `tsuguard`, và `app-integrity.json` trỏ tới test đó.

## 3. Phương án đã loại

| Phương án | Vì sao loại |
| --- | --- |
| Plugin updater của Tauri cho khay | Chỉ cập nhật khay, không cập nhật CLI/daemon/bản WSL; minisign khác định dạng bản kê chung; kéo thêm client mạng vào cây GUI |
| `reqwest` | Kéo `tokio`/`hyper` vào CLI đồng bộ chỉ cho 2-4 GET |
| `webpki-roots` (chứng chỉ gói sẵn) | Không theo chứng chỉ doanh nghiệp/proxy kiểm TLS của máy; giấy phép CDLA ngoài danh sách `deny.toml` |
| Chỉ `SHA256SUMS.txt` ký rời | Không gắn phiên bản vào phần ký ⇒ đưa gói cũ có chữ ký thật để hạ cấp được |
| Daemon tự kiểm định kỳ | Daemon chạy trong WSL (bản WSL không áp cổng); việc kiểm 6 giờ/lần + khi mở thuộc khay Windows (P7) |
| Khoá cả lớp bảo vệ khi có bản mới (cổng Git từ chối mọi commit) | Chặn đường cập nhật = tắt được Tsu Guard; người dùng gỡ cổng để làm việc ⇒ mất bảo vệ hẳn (mục 2.4.3) |
| Bỏ khoá khi bản kê hết hạn (đúng tối thiểu của chuẩn) | Ngoại tuyến hoặc chặn tsumind.com là thoát khoá - thay bằng khoá dính (mục 2.4.1) |

## 4. Hệ quả

- Thêm `ureq`, `rustls`, `ring`, `rustls-platform-verifier`, `winreg` (Windows) vào CLI; `ring` vào core. `deny.toml`:
  thêm `BSD-3-Clause` (`subtle`) và giới hạn `targets` về đích sản phẩm.
- **4.1 (14/12/2026) Giữ `ring` sau khi rustls 0.23.48 đánh dấu `ring::default_provider` lỗi thời** (lý do: thiếu trao đổi khoá
  hậu lượng tử X25519MLKEM768). E1/E2 chỉ tải bản kê và gói CÔNG KHAI; tính xác thực nằm ở chữ ký Ed25519 của bản kê + sha256 của
  gói, không ở TLS, nên kẻ "thu trước, giải mã sau" không thu được gì bí mật. `aws-lc-rs` (feature `prefer-post-quantum`) kéo thêm
  dựng C (cmake/NASM trên MSVC) - lợi ích bằng 0, thêm bề mặt chuỗi cung ứng. Mã dùng `#[expect(deprecated)]` có lý do; xem lại
  khi rustls gỡ hẳn provider `ring` hoặc khi updater phải gửi dữ liệu bí mật (không được phép theo ADR-0008 bộ quy ước).
- `network-egress.json` thêm `release-assets.githubusercontent.com` (GitHub chuyển hướng tải Release tới đó, đo 03/12/2026).
- Bản kê chung chưa có mục `tsuguard`: pipeline P7 chỉ thêm SAU KHI bộ cài tải được thật (`APP_INTEGRITY` 2.1).
- `PRIVACY.md` nói rõ đường mạng duy nhất và thời điểm.

## 5. Kiểm chứng (03/12/2026)

- Test lõi `update::*` (18), CLI `update_cmd` (3); clippy `-D warnings` Linux + `x86_64-pc-windows-msvc`; test Windows gốc
  (`scripts/test-windows.sh tsuguard_core tsuguard`).
- Chạy thật: Linux và Windows gốc `update check` tải bản kê thật từ tsumind.com, chữ ký `tsu-versions-2026` qua (khoá này đã gỡ ở HD-0200, 11/12/2026); Windows
  dùng kho chứng chỉ hệ điều hành. Sửa một byte bản đệm ⇒ bỏ bản kê.

## 6. Còn lại (PLAN)

- Khay: kiểm khi mở + 6 giờ/lần + modal khoá vi/en nguyên văn (P7).
- (Xong 24/12/2026) Khoá phát hành, ghim `keys::RELEASE`, pipeline ký mô tả gói (P7; `.github/workflows/release.yml`, `packaging/mo_ta_goi.py`).
- Đo bằng proxy + chế độ máy bay trên Windows (mục PE kế tiếp).

## 7. Chủ dự án

03/12/2026: chủ dự án yêu cầu siết mục 2.4 "khoá chặt hơn" ⇒ thêm khoá dính, từ chối lệnh tương tác (mã 4), nhắc ở cổng
Git; giữ nguyên nguyên tắc không tắt lớp bảo vệ (mục 2.4.3 nêu lý do bảo mật).
