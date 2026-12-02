//! Tiêu đề tệp khoá (Phase PN): `fingerprint.key`, `history.key(.dpapi)` - không panic với byte bất kỳ.
#![no_main]

use libfuzzer_sys::fuzz_target;
use tsuguard_core::keyfile::{self, Header};

fuzz_target!(|data: &[u8]| {
    if let Ok(parsed) = keyfile::parse(data)
        && let Some(header) = parsed.header
    {
        let encoded = keyfile::encode(&header, parsed.payload);
        assert_eq!(keyfile::parse(&encoded).ok().and_then(|p| p.header), Some(header));
    }
    let _ = keyfile::expect(data, &Header::new("history", "hmac-sha256", "none"));
});
