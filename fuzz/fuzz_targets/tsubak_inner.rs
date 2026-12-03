//! Bộ đọc zip TUẦN TỰ của `.tsubak` mã hoá (zip trong sau khi giải mã `payload.ts01`, ADR-0006): tiêu đề cục bộ, tên,
//! trùng, trần, bản kê. Đường thật nằm sau AEAD nên `tsubak_open` không chạm tới - đích này gọi thẳng.
#![no_main]

use libfuzzer_sys::fuzz_target;
use tsuguard_tsubak as tsubak;

fuzz_target!(|data: &[u8]| {
    let _ = tsubak::fuzzing::read_inner(data, "fuzz");
});
