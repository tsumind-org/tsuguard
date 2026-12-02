//! Lịch sử `history.jsonl` (Phase PN): tệp có thể bị sửa trộm - dòng JSON lạ, phiên bản/thuật toán lạ, số lớn.
//! Phân tích + kiểm chuỗi băm + kiểm MAC/mốc neo không được panic.
#![no_main]

use libfuzzer_sys::fuzz_target;
use tsuguard_core::history::{self, Auth, ChainKey};

fuzz_target!(|data: &[u8]| {
    let Ok((entries, _)) = history::parse(data) else {
        return;
    };
    let key = ChainKey::from_bytes([7; 32]);
    let auth = Auth {
        key: &key,
        anchors: &[],
    };
    let _ = history::verify_auth(&entries, &auth);
    let _ = history::open_findings(&entries);
    let _ = history::active_rekey(&entries, &key);
});
