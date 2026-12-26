//! Chữ ký tách rời của bản kê và mô tả gói (`update/jws.rs`): tệp `.sig` tải từ mạng, đọc trước mọi bước khác.
#![no_main]

mod chung;

use libfuzzer_sys::fuzz_target;
use tsuguard_core::update::{jws, keys};

const BODY: &[u8] = br#"{"v":1}"#;

fuzz_target!(|data: &[u8]| {
    // Nguyên tệp `.sig` do kẻ tấn công đặt: khoá thật không bao giờ được chấp nhận chữ ký fuzzer nghĩ ra.
    assert!(jws::verify_detached(BODY, data, keys::VERSIONS).is_err());
    assert!(jws::verify_detached(BODY, data, keys::RELEASE).is_err());
    let _ = jws::verify_detached(BODY, data, &*chung::KEYS);

    // Header tuỳ ý nhưng chữ ký đúng: chỉ nhận khi header khai đúng thuật toán và `kid`, không có `crit`.
    let sig = chung::sign(data, BODY);
    if jws::verify_detached(BODY, &sig, &*chung::KEYS).is_ok() {
        assert!(std::str::from_utf8(data).is_ok());
        // `Value` chặt hơn bộ đọc ở trường lạ (số tràn, lồng quá sâu) nên có thể không đọc được: khi đó bỏ qua phép so.
        if let Ok(header) = serde_json::from_slice::<serde_json::Value>(data) {
            // serde nhận cả dạng mảng theo thứ tự trường.
            let field =
                |name: &str, at: usize| header.get(name).or_else(|| header.get(at)).cloned();
            assert_eq!(field("alg", 0), Some(jws::ALG.into()));
            assert_eq!(field("kid", 1), Some(chung::KID.into()));
            assert!(field("crit", 2).is_none_or(|v| v.is_null()));
        }
        // Cùng chữ ký, thân khác: không bao giờ qua.
        assert!(jws::verify_detached(br#"{"v":2}"#, &sig, &*chung::KEYS).is_err());
    }
});
