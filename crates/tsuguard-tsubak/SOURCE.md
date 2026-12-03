# Nguồn của `tsuguard-tsubak`

Bản chép NGUYÊN module `tsubak` của tsulink (ADR-0015 mục 2.4) - khuôn `.tsubak` bản 1 (`LOCAL_SYNC.md` mục 9, tsulink
ADR-0002/ADR-0006). Không phụ thuộc crate `tsulink` (kéo tokio/rustls/automerge vào công cụ bảo mật).

- **Repo nguồn**: `tsumind-org/tsulink` (Private)
- **Commit nguồn**: `75b244a594ae206f76252d7949dc11419c933994` (`main`, 03/12/2026); module `tsubak` đổi lần cuối ở
  `a54ede6` (02/12/2026, tsulink 0.9.0 "`.tsubak` theo luồng, tiến độ/huỷ")
- **Giấy phép**: Apache-2.0 như nguồn (`LICENSE`, `NOTICE` của crate này); phần còn lại của Tsu Guard là MIT
- **Phụ thuộc**: trùng phiên bản tsulink (`dryoc =2.0.1`, `zip 9.8.2`, `flate2` zlib-rs, ...) - xem `Cargo.toml`

## Tệp và mã băm

`sha256 nguồn` tính bằng `git show <commit>:<tệp> | sha256sum` trong repo tsulink. Cột "Bản chép" = `nguyên` nghĩa là
tệp trong crate này trùng từng byte với nguồn - test `tests/nguon_ghim.rs` đối chiếu mã băm hiện tại với cột này.

| Tệp trong crate | Tệp nguồn (tsulink) | sha256 nguồn | Bản chép |
| --- | --- | --- | --- |
| `src/lib.rs` | `crates/tsulink/src/tsubak/mod.rs` | `6d15fa55752ce20b481f72505ff34b11b0d958c7415d084e0055fe0a4c47e61c` | sửa (1), (2) |
| `src/crypto.rs` | `crates/tsulink/src/tsubak/crypto.rs` | `2e58386d2663a6e0cd82d20759b2e912fdda0bb727540949abd99b9a6e47655b` | nguyên |
| `src/crypto_vectors.rs` | `crates/tsulink/src/tsubak/crypto_vectors.rs` | `78bd129bedc176ffbf6c60578f5a142d58fbeecfd74f38c6e18e13c14b453043` | sửa (3) |
| `src/zipw.rs` | `crates/tsulink/src/tsubak/zipw.rs` | `092e3c402184dd4338716adbab9d77187e1fe2908d9ec15ae175872a13e69ea0` | nguyên |
| `src/tests.rs` | `crates/tsulink/src/tsubak/tests.rs` | `b34adb6676d9b1cb817ecd83557e88a673cdad7a3b6b71fdd76b358192f12f92` | sửa (3), (4) |
| `conformance/tsubak-vectors-v1.json` | `conformance/tsubak-vectors-v1.json` | `0a8ae3eeaac8f8327424c25051a3bbdfca9214d9964d3fab998e756eb6dbe645` | nguyên |
| `conformance/tsubak-v1-mau.json` | `conformance/tsubak-v1-mau.json` | `5a9a4ba017d775b504e9fc6a66815c5b4ca30c65c5b55b39bc2e8ae12e5abf20` | nguyên |
| `conformance/tsubak-v1-mau-plain.tsubak` | `conformance/tsubak-v1-mau-plain.tsubak` | `bf995fc8d339d58e34c7230e1b9075b804330390eaf6dd10601582d44290deb0` | nguyên |
| `conformance/tsubak-v1-mau-enc.tsubak` | `conformance/tsubak-v1-mau-enc.tsubak` | `6681b2e186d8366793361239bb69e0b1d19ef33503581be1e7ca05f773730dc6` | nguyên |
| `conformance/tsubak-v1-mau-enc-nhieu-khoi.tsubak` | `conformance/tsubak-v1-mau-enc-nhieu-khoi.tsubak` | `fb78c9917f47bed334bc2910644952287a498f4fcb6cdeea38a51329336a4f37` | nguyên |
| `conformance/verify_libsodium.py` | `conformance/verify_libsodium.py` | `915ff4f2fcea78e5ce32d8dc299150da7168405a9a734cb993308b443756dcb2` | nguyên |
| `LICENSE` | `LICENSE` | `38514afa30358fc21ef37551f3119b27d820427ece3c6f0ae014c7e47338c087` | nguyên |

Tệp do Tsu Guard viết (không có ở nguồn): `src/error.rs`, `tests/nguon_ghim.rs`, `Cargo.toml`, `clippy.toml`, `NOTICE`,
`SOURCE.md`.

## Mọi chỗ sửa so với nguồn

1. `src/lib.rs`: `use crate::Error;` ⇒ `mod error;` + `pub use error::{CancelToken, Error};` - kiểu lỗi riêng (chỉ các biến
   thể module dùng, mã số trùng `tsulink::Error::code`) thay `tsulink::Error`.
2. `src/lib.rs`: `Control::cancel` đổi kiểu `Option<crate::node::CancelToken>` ⇒ `Option<CancelToken>` (thẻ huỷ đồng bộ
   `Arc<AtomicBool>`, không cần tokio; cùng API `new`/`cancel`/`is_cancelled`).
3. `src/crypto_vectors.rs`, `src/tests.rs`: đường dẫn vector `"/../../conformance/..."` ⇒ `"/conformance/..."` (vector nằm
   trong crate).
4. `src/tests.rs`: `crate::node::CancelToken::new()` ⇒ `crate::CancelToken::new()`.

Không sửa dòng mật mã, zip, kiểm đường dẫn hay trần chống zip bom nào. Kiểm lại toàn bộ chỗ sửa:

```bash
cd ~/projects/tsulink && C=75b244a594ae206f76252d7949dc11419c933994
diff <(git show $C:crates/tsulink/src/tsubak/mod.rs) ~/projects/tsuguard/crates/tsuguard-tsubak/src/lib.rs
diff <(git show $C:crates/tsulink/src/tsubak/tests.rs) ~/projects/tsuguard/crates/tsuguard-tsubak/src/tests.rs
diff <(git show $C:crates/tsulink/src/tsubak/crypto_vectors.rs) ~/projects/tsuguard/crates/tsuguard-tsubak/src/crypto_vectors.rs
```

## Đồng bộ khi tsulink sửa khuôn bản 1

Theo dõi qua phiếu `logs/handover/20261203-KN10-tsulink_tach-crate-tsubak.md` ở repo tsulink. Khi tsulink sửa lỗi trong
module `tsubak`: chép lại tệp, áp lại 4 chỗ sửa trên, cập nhật commit + bảng mã băm, chạy `cargo test -p tsuguard-tsubak`.
Khi tsulink tách crate `tsubak` không mạng ⇒ bỏ bản chép, dùng phụ thuộc ghim.
