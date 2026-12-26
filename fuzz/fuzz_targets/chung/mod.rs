//! Khoá CHỈ cho fuzz, sinh từ hạt giống cố định lúc chạy (không bao giờ là khoá thật). Bộ đọc bản kê và mô tả gói chỉ
//! chạm JSON sau khi chữ ký đứng vững, nên phải ký đầu vào thì mới fuzz tới phần đó.
#![allow(dead_code)]

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ring::signature::{Ed25519KeyPair, KeyPair};
use std::sync::LazyLock;
use tsuguard_core::update::keys::PinnedKey;

pub const KID: &str = "fuzz-only-NOT-REAL";
pub const HEADER: &[u8] = br#"{"alg":"EdDSA","kid":"fuzz-only-NOT-REAL"}"#;

static PAIR: LazyLock<Ed25519KeyPair> =
    LazyLock::new(|| Ed25519KeyPair::from_seed_unchecked(&[7; 32]).expect("hạt giống 32 byte"));

pub static KEYS: LazyLock<[PinnedKey; 1]> = LazyLock::new(|| {
    let public = PAIR.public_key().as_ref().try_into().expect("32 byte");
    [(KID, public)]
});

/// JWS tách rời của `body` với `header` cho trước.
pub fn sign(header: &[u8], body: &[u8]) -> Vec<u8> {
    let h = URL_SAFE_NO_PAD.encode(header);
    let input = format!("{h}.{}", URL_SAFE_NO_PAD.encode(body));
    let sig = PAIR.sign(input.as_bytes());
    format!("{h}..{}", URL_SAFE_NO_PAD.encode(sig.as_ref())).into_bytes()
}
