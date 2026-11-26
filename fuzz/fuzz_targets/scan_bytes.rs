//! Engine + lớp kiểm hình thức + che/vân tay trên nội dung và đường dẫn tuỳ ý.
#![no_main]

use std::sync::OnceLock;

use libfuzzer_sys::fuzz_target;
use tsuguard_core::config::Config;
use tsuguard_core::rules::Engine;
use tsuguard_core::scan::Scanner;
use tsuguard_core::secret::FingerprintKey;

fn scanner() -> Option<&'static Scanner> {
    static S: OnceLock<Option<Scanner>> = OnceLock::new();
    S.get_or_init(|| {
        let (engine, _) = Engine::builtin().ok()?;
        Some(Scanner::new(
            engine,
            FingerprintKey::from_bytes([3; 32]),
            Config::default(),
        ))
    })
    .as_ref()
}

fuzz_target!(|data: &[u8]| {
    let Some(s) = scanner() else { return };
    // Byte đầu chọn độ dài đường dẫn, phần còn lại là nội dung.
    let split = data
        .first()
        .map_or(0, |&b| usize::from(b % 64))
        .min(data.len());
    let (path, body) = data.split_at(split);
    let path = String::from_utf8_lossy(path);
    for f in s.scan_bytes(&path, body) {
        // Bản che phải định dạng được; vân tay luôn 32 hex.
        let _ = f.masked.map(|m| m.to_string());
        assert_eq!(f.fingerprint.as_str().len(), 32);
    }
});
