//! Bộ đọc mục lục ZIP/tar (Phase PD a): tệp trên ổ rời là dữ liệu không tin cậy - không panic, không cấp phát theo số
//! đọc từ tệp vượt trần.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = tsuguard_core::archive::fuzz_list(data);
});
