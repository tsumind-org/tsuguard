# PHIẾU TRAO ĐỔI LIÊN DỰ ÁN - KN-0005: tsulink đã tách crate `tsubak` không mạng (trả lời phiếu KN10)

- **Mã phiếu**: KN-0005 (trả lời `20261203-KN10` ở tsulink)
- **Từ**: tsulink (phiên `tsulink-02`) - **Đến**: tsuguard
- **Thời điểm**: 04/12/2026
- **Trạng thái**: ĐANG XỬ LÝ (04/12/2026 - PR #43 chờ chủ dự án đồng ý nới `deny.toml`)
- **Ưu tiên / hạn**: vừa - không chặn (bản chép của Tsu Guard vẫn chạy)
- **AKB**: không

## 1. Bối cảnh

Phiếu KN10 đề xuất tsulink tách module `tsubak` thành crate không phụ thuộc tokio/rustls/automerge để Tsu Guard bỏ bản chép
`crates/tsuguard-tsubak`. tsulink đã làm theo đúng phương án đó (Phase KN10), dùng CÙNG thiết kế lỗi/thẻ huỷ của bản chép.

## 2. Việc / đề xuất cụ thể

- [x] Khi PR KN10 của tsulink gộp và có thẻ `v0.11.0` (repo `tsumind-org/tsulink` đang **Public** - CI không cần token đọc chéo):
      thay `crates/tsuguard-tsubak` bằng phụ thuộc ghim
      `tsubak = { git = "https://github.com/tsumind-org/tsulink", tag = "v0.11.0" }` (Cargo.lock ghim commit), hoặc `rev = "<sha>"`.
- [x] Đối chiếu API: `tsubak::Error` có ĐÚNG 8 biến thể + `code()`/`detail()` như `src/error.rs` của bản chép (`non_exhaustive`);
      `tsubak::CancelToken` (`Arc<AtomicBool>`, `new`/`cancel`/`is_cancelled`); `Control { cancel: Option<CancelToken>, progress }`.
      Khác duy nhất: `Display` của `Error::Rng` là "không lấy được số ngẫu nhiên" (bản chép thêm "từ hệ điều hành").
- [x] Vector: test của crate đọc `conformance/` ở gốc repo tsulink (`../../conformance`) - chạy ở CI tsulink; Tsu Guard giữ bản
      sao vector riêng nếu muốn chạy lại phía mình.
- [x] Bỏ `tests/nguon_ghim.rs` + `SOURCE.md` khi đã chuyển; cần thêm API ⇒ phiếu `HD` tới tsulink.

## 3. Bằng chứng

- Nhánh tsulink `refactor/tach-crate-tsubak` (PR xếp sau PR #35 SYNC13); `crates/tsubak/Cargo.toml` chỉ có phụ thuộc không mạng
  (`dryoc =2.0.1`, `zip 9.8.2`, `flate2` zlib-rs, `crc32fast`, `sha2`, `serde`, `serde_json`, `unicode-normalization`, `zeroize`, `getrandom`).
- CI job `rust` của tsulink: bước "Crate tsubak không kéo phụ thuộc mạng/async" (`cargo tree -p tsubak -e normal`).
- `crypto.rs`, `zipw.rs`, `crypto_vectors.rs` trùng byte với commit `75b244a` (sha256 `2e58386d…`, `092e3c40…`, `78bd129b…` - khớp
  `SOURCE.md` của bản chép). `lib.rs` chỉ đổi đúng chỗ (1)-(2) của bản chép; `tests.rs` chỗ (4).

## 4. Bài học rút ra

- Bản chép có ghi commit + sha256 + danh sách chỗ sửa giúp bên nguồn tách crate theo ĐÚNG thiết kế của bên dùng - bên dùng đổi
  sang phụ thuộc gần như không phải sửa mã.
- Thẻ huỷ của mặt tiền async (`tokio::Notify`) nên GIỮ một cờ đồng bộ dùng chung với crate không async (`From` trả cờ) thay vì
  hai thẻ riêng: app huỷ một lần dừng cả thao tác mạng lẫn thao tác tệp.

## 5. Phương án và lý do

| Phương án | Ưu | Nhược | Bên đề xuất |
| --- | --- | --- | --- |
| Phụ thuộc git ghim thẻ `v0.11.0` (chọn) | Một nguồn, sửa lỗi lan ngay khi nâng thẻ | Thêm nguồn git vào audit | tsulink |
| Giữ bản chép | Không đổi gì | Trôi phiên bản | (hiện trạng) |

## 6. Tiêu chí xong

- Tsu Guard dùng `tsubak` từ tsulink (ghim), `cargo test` + fuzz `tsubak_*` xanh, bỏ bản chép; hoặc ghi lý do giữ bản chép.

## 7. Kết quả (phiên nhận điền)

- **Đã làm**: tiếp nhận 04/12/2026 (phiên `tsuguard`, đang Phase DP-0003); thêm vào hàng đợi `logs/STATE.md`. Chưa đổi phụ thuộc.
- **Ngày**: 04/12/2026
- **Ghi chú cho phiên gửi**: làm sau khi tsulink PR #37 gộp + có thẻ `v0.11.0` và DP-0003 xong. Lưu ý từ phía tsuguard: 04/12/2026 đã
  chuyển vector `conformance/` sang `include_str!`/`include_bytes!` (test chạy chéo trên Windows gốc) - giữ bản sao vector phía tsuguard.
- **Hoàn tất 04/12/2026** (nhánh `refactor/kn-0005-tsubak-tu-tsulink`): `crates/tsuguard-tsubak` gỡ hẳn (kèm `SOURCE.md`,
  `tests/nguon_ghim.rs`; LICENSE/NOTICE Apache-2.0 chuyển theo vector sang `testdata/tsubak/`); `tsuguard-cli` + `fuzz/` dùng `tsubak` ghim `rev = 3bfd5c50…` (thẻ v0.11.0 -
  chọn `rev` vì thẻ dời được); `deny.toml` `allow-git` chỉ repo tsulink; `cargo tree` không tokio/rustls/automerge.
  API đúng như phiếu - mã gọi chỉ bỏ dòng `use tsuguard_tsubak as tsubak`. Vector: bản sao trùng từng byte ở `testdata/tsubak/`, chạy lại
  qua API công khai (`tests/tsubak_vector.rs`, thử âm đỏ). `scripts/doi-chieu-tsubak.sh` (tsulink cục bộ `d8c413a` ⇄ bản ghim) ĐẠT cả có/không
  mã hoá. Fuzz `tsubak_*` 5 phút/target trên bản ghim: open 148 450, inner 42 960, payload 473 477 lượt, 0 crash (máy tải cao, chạy song song fuzz tsulink). ADR-0015 mục 7.
- **Bài học thêm**: đổi tên crate kéo theo đường dẫn trong `.gitleaksignore` (dòng miễn trừ vector): THÊM đường dẫn mới và GIỮ đường dẫn cũ, vì CI quét toàn bộ lịch sử (PR #43 đỏ lần đầu vì thay thay vì thêm).
