//! `.tsubak` do người dùng chọn (tệp không tin cậy): zip ngoài + `tsubak.json` + các mục, nhánh không mật khẩu.
//! Không được hoảng, không cấp phát vượt trần `MAX_TOTAL_BYTES`.
#![no_main]

use libfuzzer_sys::fuzz_target;
use tsuguard_tsubak as tsubak;

fuzz_target!(|data: &[u8]| {
    let _ = tsubak::inspect(data);
    // Mật khẩu `None`: tệp mã hoá dừng ở WrongPassword TRƯỚC Argon2id (64 MiB) - fuzz không bị KDF làm chậm.
    let _ = tsubak::import(data, "vn.tsumind.fuzz", None);
});
