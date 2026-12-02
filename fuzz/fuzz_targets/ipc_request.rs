//! Yêu cầu IPC (Phase PN): một dòng JSON từ socket - mọi tiến trình cùng người dùng đều gửi được. Phân tích (kể cả
//! trường `proto`) và kiểm trả lời không được panic.
#![no_main]

use libfuzzer_sys::fuzz_target;
use tsuguard_agent::ipc;

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let _ = ipc::parse_request(text);
    if let Ok(value) = serde_json::from_str::<serde_json::Value>(text) {
        let _ = ipc::check_reply(value);
    }
});
