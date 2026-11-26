//! Parser bộ luật (TOML + regex cú pháp Go do người dùng cung cấp): không panic, không nổ bộ nhớ.
#![no_main]

use libfuzzer_sys::fuzz_target;
use tsuguard_core::rules::{Engine, go_to_rust};

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let _ = go_to_rust(text);
    if let Ok((engine, _)) = Engine::from_sources(&[text]) {
        let _ = engine.check_all();
        let _ = engine.scan("a/b.txt", data);
        let _ = engine.scan_path(text);
    }
});
