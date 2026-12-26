//! Chữ ký tách rời dạng JWS payload rời (RFC 7515 phụ lục F): `<b64url(header)>..<b64url(chữ ký)>`, header
//! `{"alg":"EdDSA","kid":"..."}`. Chữ ký phủ `b64url(header) + "." + b64url(đúng các byte đã tải)` - không parse,
//! không chuẩn hoá gì trước khi chữ ký đứng vững (ADR-0013 mục 3). Cùng định dạng với bản kê chung của hệ.

use super::keys::PinnedKey;
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::Deserialize;

/// Thuật toán duy nhất nhận (định dạng mang tên thuật toán - `LANGUAGE_SELECTION.md` 5.2).
pub const ALG: &str = "EdDSA";
/// `.sig` lớn nhất nhận.
pub const MAX_SIGNATURE_BYTES: usize = 1024;

/// Vì sao chữ ký bị từ chối.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SigError {
    TooLarge,
    Malformed,
    WrongAlgorithm,
    CriticalHeader,
    UnknownKey,
    BadSignature,
}

impl std::fmt::Display for SigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::TooLarge => "chữ ký lớn hơn cho phép",
            Self::Malformed => "chữ ký không đúng dạng JWS tách rời",
            Self::WrongAlgorithm => "chữ ký dùng thuật toán khác EdDSA",
            Self::CriticalHeader => "header chữ ký có phần mở rộng `crit`",
            Self::UnknownKey => "khoá ký (kid) không được ghim trong bản dựng này",
            Self::BadSignature => "chữ ký không khớp",
        })
    }
}

#[derive(Deserialize)]
struct Header {
    alg: Option<String>,
    kid: Option<String>,
    crit: Option<serde_json::Value>,
}

/// Kiểm `signature` trên `payload` bằng một trong `keys`. Thành công ⇒ trả `kid` đã dùng.
pub fn verify_detached(
    payload: &[u8],
    signature: &[u8],
    keys: &[PinnedKey],
) -> Result<&'static str, SigError> {
    if signature.len() > MAX_SIGNATURE_BYTES {
        return Err(SigError::TooLarge);
    }
    let text = std::str::from_utf8(signature).map_err(|_| SigError::Malformed)?;
    // Chỉ nới một dấu xuống dòng cuối (tệp lưu tay).
    let text = text.strip_suffix('\n').unwrap_or(text);
    let text = text.strip_suffix('\r').unwrap_or(text);
    let mut parts = text.split('.');
    let (Some(header_b64), Some(""), Some(sig_b64), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(SigError::Malformed);
    };

    let header_json = URL_SAFE_NO_PAD
        .decode(header_b64)
        .map_err(|_| SigError::Malformed)?;
    // RFC 7515 mục 5.2: header phải là UTF-8. Kiểm riêng vì `serde_json::from_slice` không kiểm chuỗi trong trường bỏ qua.
    let header_json = std::str::from_utf8(&header_json).map_err(|_| SigError::Malformed)?;
    let header: Header = serde_json::from_str(header_json).map_err(|_| SigError::Malformed)?;
    if header.alg.as_deref() != Some(ALG) {
        return Err(SigError::WrongAlgorithm);
    }
    if header.crit.is_some() {
        return Err(SigError::CriticalHeader);
    }
    let kid = header.kid.as_deref().ok_or(SigError::UnknownKey)?;
    let (pinned_kid, key) = keys
        .iter()
        .find(|(k, _)| *k == kid)
        .map(|(k, key)| (*k, key))
        .ok_or(SigError::UnknownKey)?;

    let sig = URL_SAFE_NO_PAD
        .decode(sig_b64)
        .map_err(|_| SigError::Malformed)?;
    if sig.len() != 64 {
        return Err(SigError::Malformed);
    }
    // Header đúng như đã nhận, không mã hoá lại.
    let mut input = String::with_capacity(header_b64.len() + 1 + payload.len().div_ceil(3) * 4);
    input.push_str(header_b64);
    input.push('.');
    URL_SAFE_NO_PAD.encode_string(payload, &mut input);

    ring::signature::UnparsedPublicKey::new(&ring::signature::ED25519, key)
        .verify(input.as_bytes(), &sig)
        .map_err(|_| SigError::BadSignature)?;
    Ok(pinned_kid)
}

#[cfg(test)]
pub(crate) mod test_support {
    //! Khoá CHỈ cho test, sinh từ hạt giống cố định trong lúc chạy test - không bao giờ là khoá thật, không ghim vào
    //! `keys.rs`.
    use super::*;
    use ring::signature::{Ed25519KeyPair, KeyPair};

    pub(crate) const TEST_KID: &str = "test-only-NOT-REAL";

    pub(crate) fn pair(seed: u8) -> Result<Ed25519KeyPair, String> {
        Ed25519KeyPair::from_seed_unchecked(&[seed; 32]).map_err(|e| e.to_string())
    }

    pub(crate) fn keys(seed: u8) -> Result<Vec<PinnedKey>, String> {
        let public: [u8; 32] = pair(seed)?
            .public_key()
            .as_ref()
            .try_into()
            .map_err(|_| "khoá công khai sai độ dài")?;
        Ok(vec![(TEST_KID, public)])
    }

    pub(crate) fn sign(seed: u8, header: impl AsRef<[u8]>, body: &[u8]) -> Result<Vec<u8>, String> {
        let h = URL_SAFE_NO_PAD.encode(header);
        let input = format!("{h}.{}", URL_SAFE_NO_PAD.encode(body));
        let sig = pair(seed)?.sign(input.as_bytes());
        Ok(format!("{h}..{}", URL_SAFE_NO_PAD.encode(sig.as_ref())).into_bytes())
    }

    pub(crate) fn sign_ok(body: &[u8]) -> Result<Vec<u8>, String> {
        sign(7, format!(r#"{{"alg":"EdDSA","kid":"{TEST_KID}"}}"#), body)
    }
}

#[cfg(test)]
mod tests {
    use super::test_support::*;
    use super::*;

    #[test]
    fn chu_ky_dung_qua_moi_bien_the_sai_bi_tu_choi() -> Result<(), String> {
        let keys = keys(7)?;
        let body = br#"{"v":1}"#;
        let good = sign_ok(body)?;
        assert_eq!(verify_detached(body, &good, &keys), Ok(TEST_KID));
        let mut nl = good.clone();
        nl.push(b'\n');
        assert_eq!(verify_detached(body, &nl, &keys), Ok(TEST_KID));

        // Một byte khác trong thân, khoá khác, kid lạ, thuật toán khác, crit, sai dạng.
        assert_eq!(
            verify_detached(br#"{"v":2}"#, &good, &keys),
            Err(SigError::BadSignature)
        );
        let other = sign(8, format!(r#"{{"alg":"EdDSA","kid":"{TEST_KID}"}}"#), body)?;
        assert_eq!(
            verify_detached(body, &other, &keys),
            Err(SigError::BadSignature)
        );
        let unknown = sign(7, r#"{"alg":"EdDSA","kid":"khac"}"#, body)?;
        assert_eq!(
            verify_detached(body, &unknown, &keys),
            Err(SigError::UnknownKey)
        );
        let none = sign(7, r#"{"alg":"none","kid":"test-only-NOT-REAL"}"#, body)?;
        assert_eq!(
            verify_detached(body, &none, &keys),
            Err(SigError::WrongAlgorithm)
        );
        let crit = sign(
            7,
            r#"{"alg":"EdDSA","kid":"test-only-NOT-REAL","crit":["b64"]}"#,
            body,
        )?;
        assert_eq!(
            verify_detached(body, &crit, &keys),
            Err(SigError::CriticalHeader)
        );
        for bad in [&b""[..], b"a.b.c", b"a..b..", b"\xff..\xff", &[b'a'; 2000]] {
            assert!(verify_detached(body, bad, &keys).is_err());
        }
        // Không khoá nào được ghim ⇒ không gì qua được.
        assert_eq!(verify_detached(body, &good, &[]), Err(SigError::UnknownKey));
        Ok(())
    }

    /// Fuzz `update_jws` tìm ra: byte không phải UTF-8 trong trường lạ của header từng được nhận.
    #[test]
    fn header_khong_phai_utf8_bi_tu_choi() -> Result<(), String> {
        let mut header = format!(r#"{{"alg":"EdDSA","kid":"{TEST_KID}","la":"x"}}"#).into_bytes();
        let verify = |h: &[u8]| -> Result<_, String> {
            Ok(verify_detached(b"{}", &sign(7, h, b"{}")?, &keys(7)?))
        };
        assert_eq!(verify(&header)?, Ok(TEST_KID));
        let at = header.len() - 3;
        header[at] = 0xff;
        assert_eq!(verify(&header)?, Err(SigError::Malformed));
        Ok(())
    }

    #[test]
    fn khoa_that_khong_nhan_chu_ky_cua_khoa_test() -> Result<(), String> {
        let keys = crate::update::keys::VERSIONS;
        // Kid mới: khoá thật được ghim nhưng chữ ký của khoá test không khớp.
        let forged = sign(7, r#"{"alg":"EdDSA","kid":"tsu-versions-2026b"}"#, b"{}")?;
        assert_eq!(
            verify_detached(b"{}", &forged, keys),
            Err(SigError::BadSignature)
        );
        // Kid cũ đã gỡ (HD-0200) và kid lạ: bị từ chối ngay vì không ghim.
        for kid in ["tsu-versions-2026", "tsu-versions-2099"] {
            let sig = sign(7, format!(r#"{{"alg":"EdDSA","kid":"{kid}"}}"#), b"{}")?;
            assert_eq!(
                verify_detached(b"{}", &sig, keys),
                Err(SigError::UnknownKey)
            );
        }
        Ok(())
    }
}
