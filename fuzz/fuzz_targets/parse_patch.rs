//! Bộ phân tích patch `git diff/log -p` (đầu vào do repo lạ kiểm soát: tên tệp, nội dung).
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = tsuguard_core::scan::fuzz_parse_patch(data);
});
