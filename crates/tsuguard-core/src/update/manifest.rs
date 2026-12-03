//! Bản kê phiên bản chung có chữ ký (`APP_INTEGRITY.md` 2.1, 2.1.1) - đường E1 của ADR-0008 bộ quy ước.
//!
//! Thứ tự, mỗi bước sai là BỎ bản kê (không bao giờ là lý do khoá người dùng): giới hạn cỡ ⇒ chữ ký (`jws`) ⇒ chỉ
//! khi đó mới parse JSON ⇒ `v == 1`, `issued_at < expires_at <= issued_at + 7 ngày`, `now < expires_at`,
//! `issued_at >=` bản đã đệm (chống phát lại bản kê cũ). Mục của sản phẩm KHÁC sai kiểu không làm hỏng cả bản kê:
//! chỉ mục `tsuguard` được đọc chặt.

use super::jws::{self, SigError};
use super::keys::PinnedKey;
use serde::Deserialize;
use std::collections::BTreeMap;

/// Bản kê lớn nhất nhận.
pub const MAX_MANIFEST_BYTES: usize = 256 * 1024;
/// `expires_at - issued_at` không vượt quá (APP_INTEGRITY 2.1).
pub const MAX_WINDOW_SECS: i64 = 7 * 24 * 60 * 60;

/// Vì sao bản kê bị bỏ.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rejected {
    TooLarge,
    Signature(SigError),
    InvalidJson,
    UnsupportedFormat,
    BadWindow,
    Expired,
    Replayed,
}

impl std::fmt::Display for Rejected {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooLarge => f.write_str("bản kê lớn hơn cho phép"),
            Self::Signature(e) => write!(f, "{e}"),
            Self::InvalidJson => f.write_str("bản kê không phải JSON hợp lệ"),
            Self::UnsupportedFormat => f.write_str("bản kê có phiên bản định dạng chưa hỗ trợ"),
            Self::BadWindow => f.write_str("thời hạn bản kê rỗng hoặc dài hơn 7 ngày"),
            Self::Expired => f.write_str("bản kê đã hết hạn"),
            Self::Replayed => f.write_str("bản kê cũ hơn bản đã đệm (phát lại)"),
        }
    }
}

/// Mục của một nền tảng trong một kênh (2.1.1).
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
pub struct PlatformEntry {
    #[serde(default)]
    pub latest: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub paused: bool,
    /// Các bản đã tải được thật, giảm dần (`APP_INTEGRITY.md` 2.6) - để đếm số bản đang chậm.
    #[serde(default, deserialize_with = "lenient_versions")]
    pub recent: Option<Vec<String>>,
}

/// Một kênh của sản phẩm.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
pub struct ChannelEntry {
    #[serde(default)]
    pub latest: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub platforms: BTreeMap<String, PlatformEntry>,
    #[serde(default, deserialize_with = "lenient_versions")]
    pub recent: Option<Vec<String>>,
}

/// Giới hạn `recent` (2.6: tối đa 10 mục) - đọc dư một chút, cắt phần thừa.
const MAX_RECENT: usize = 16;

/// `recent` sai kiểu KHÔNG được làm hỏng cả mục sản phẩm (hỏng ⇒ không còn cổng): không phải mảng ⇒ coi như thiếu;
/// phần tử không phải chuỗi ⇒ bỏ phần tử đó.
fn lenient_versions<'de, D>(d: D) -> Result<Option<Vec<String>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(d)?;
    Ok(value.as_array().map(|items| {
        items
            .iter()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .take(MAX_RECENT)
            .collect()
    }))
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
struct ProductEntry {
    #[serde(default)]
    channels: BTreeMap<String, ChannelEntry>,
}

#[derive(Deserialize)]
struct Raw {
    v: u32,
    issued_at: i64,
    expires_at: i64,
    #[serde(default)]
    products: BTreeMap<String, serde_json::Value>,
}

/// Bản kê đã qua chữ ký và hạn, chỉ giữ mục của một sản phẩm.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    pub issued_at: i64,
    pub expires_at: i64,
    /// Kênh của sản phẩm đã yêu cầu. Mục sản phẩm sai kiểu ⇒ rỗng (coi như chưa liệt kê, không khoá).
    pub channels: BTreeMap<String, ChannelEntry>,
}

impl Manifest {
    pub fn channel(&self, channel: &str) -> Option<&ChannelEntry> {
        self.channels.get(channel)
    }
}

/// Kiểm chữ ký rồi đọc bản kê. `now`: giây Unix. `floor_issued_at`: `issued_at` của bản đã đệm (nếu có).
pub fn verify(
    bytes: &[u8],
    signature: &[u8],
    product: &str,
    now: i64,
    floor_issued_at: Option<i64>,
    keys: &[PinnedKey],
) -> Result<Manifest, Rejected> {
    let parsed = verify_signature_only(bytes, signature, product, keys)?;
    if now >= parsed.expires_at {
        return Err(Rejected::Expired);
    }
    if floor_issued_at.is_some_and(|floor| parsed.issued_at < floor) {
        return Err(Rejected::Replayed);
    }
    Ok(parsed)
}

/// Chữ ký + định dạng + khung hạn, KHÔNG xét `now` - để lấy mốc `issued_at` của bản đệm đã hết hạn làm sàn chống
/// phát lại. Không dùng kết quả này để quyết định khoá.
pub fn verify_signature_only(
    bytes: &[u8],
    signature: &[u8],
    product: &str,
    keys: &[PinnedKey],
) -> Result<Manifest, Rejected> {
    if bytes.len() > MAX_MANIFEST_BYTES {
        return Err(Rejected::TooLarge);
    }
    jws::verify_detached(bytes, signature, keys).map_err(Rejected::Signature)?;
    let raw: Raw = serde_json::from_slice(bytes).map_err(|_| Rejected::InvalidJson)?;
    if raw.v != 1 {
        return Err(Rejected::UnsupportedFormat);
    }
    let window = raw.expires_at.saturating_sub(raw.issued_at);
    if window <= 0 || window > MAX_WINDOW_SECS {
        return Err(Rejected::BadWindow);
    }
    let channels = raw
        .products
        .get(product)
        .and_then(|v| serde_json::from_value::<ProductEntry>(v.clone()).ok())
        .unwrap_or_default()
        .channels;
    Ok(Manifest {
        issued_at: raw.issued_at,
        expires_at: raw.expires_at,
        channels,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::update::jws::test_support::{keys, sign, sign_ok};

    const NOW: i64 = 1_796_300_000;

    fn body(issued: i64, expires: i64, products: &str) -> Vec<u8> {
        format!(r#"{{"v":1,"issued_at":{issued},"expires_at":{expires},"products":{products}}}"#)
            .into_bytes()
    }

    #[test]
    fn ban_ke_hop_le_doc_dung_muc_cua_minh_bo_qua_muc_khac_sai_kieu() -> Result<(), String> {
        let k = keys(7)?;
        let b = body(
            NOW - 10,
            NOW + 3600,
            r#"{"khac":{"channels":7},"tsuguard":{"channels":{"github":{"latest":"26.12.0101","url":"https://github.com/tsumind-org/tsuguard/releases/latest","platforms":{"windows":{"latest":"26.12.0102"},"macos":{"latest":"26.11.0101","paused":true}}}}}}"#,
        );
        let m = verify(&b, &sign_ok(&b)?, "tsuguard", NOW, None, &k).map_err(|e| e.to_string())?;
        let gh = m.channel("github").ok_or("thiếu github")?;
        assert_eq!(gh.latest.as_deref(), Some("26.12.0101"));
        assert_eq!(
            gh.platforms["windows"].latest.as_deref(),
            Some("26.12.0102")
        );
        assert!(gh.platforms["macos"].paused);
        assert_eq!(gh.recent, None);
        // Sản phẩm khác: mục sai kiểu ⇒ rỗng, không lỗi.
        let khac = verify(&b, &sign_ok(&b)?, "khac", NOW, None, &k).map_err(|e| e.to_string())?;
        assert!(khac.channels.is_empty());
        Ok(())
    }

    #[test]
    fn recent_sai_kieu_khong_lam_hong_muc_san_pham() -> Result<(), String> {
        let k = keys(7)?;
        let b = body(
            NOW - 10,
            NOW + 3600,
            r#"{"tsuguard":{"channels":{"github":{"latest":"26.12.0301","recent":"26.12.0301","platforms":{"windows":{"latest":"26.12.0301","recent":["26.12.0301",7,"26.12.0101"]}}}}}}"#,
        );
        let m = verify(&b, &sign_ok(&b)?, "tsuguard", NOW, None, &k).map_err(|e| e.to_string())?;
        let gh = m.channel("github").ok_or("thiếu github")?;
        assert_eq!(gh.latest.as_deref(), Some("26.12.0301"));
        assert_eq!(gh.recent, None);
        assert_eq!(
            gh.platforms["windows"].recent.as_deref(),
            Some(&["26.12.0301".to_owned(), "26.12.0101".to_owned()][..])
        );
        Ok(())
    }

    #[test]
    fn het_han_khung_qua_dai_phat_lai_dinh_dang_la_deu_bi_bo() -> Result<(), String> {
        let k = keys(7)?;
        let check = |b: &[u8], floor| -> Result<Result<Manifest, Rejected>, String> {
            Ok(verify(b, &sign_ok(b)?, "tsuguard", NOW, floor, &k))
        };
        assert_eq!(
            check(&body(NOW - 100, NOW, "{}"), None)?,
            Err(Rejected::Expired)
        );
        assert_eq!(
            check(&body(NOW, NOW + MAX_WINDOW_SECS + 1, "{}"), None)?,
            Err(Rejected::BadWindow)
        );
        assert_eq!(
            check(&body(NOW, NOW, "{}"), None)?,
            Err(Rejected::BadWindow)
        );
        assert_eq!(
            check(&body(NOW - 5, NOW + 60, "{}"), Some(NOW - 4))?,
            Err(Rejected::Replayed)
        );
        assert!(check(&body(NOW - 5, NOW + 60, "{}"), Some(NOW - 5))?.is_ok());
        let v2 = format!(r#"{{"v":2,"issued_at":{},"expires_at":{}}}"#, NOW, NOW + 60).into_bytes();
        assert_eq!(check(&v2, None)?, Err(Rejected::UnsupportedFormat));
        assert_eq!(check(b"not json", None)?, Err(Rejected::InvalidJson));
        let big = vec![b' '; MAX_MANIFEST_BYTES + 1];
        assert_eq!(check(&big, None)?, Err(Rejected::TooLarge));
        // Đã hết hạn vẫn lấy được mốc issued_at để làm sàn.
        let old = body(NOW - 100, NOW - 50, "{}");
        let m = verify_signature_only(&old, &sign_ok(&old)?, "tsuguard", &k)
            .map_err(|e| e.to_string())?;
        assert_eq!(m.issued_at, NOW - 100);
        Ok(())
    }

    #[test]
    fn chu_ky_sai_bo_truoc_khi_parse() -> Result<(), String> {
        let k = keys(7)?;
        let b = body(NOW, NOW + 60, "{}");
        let forged = sign(9, r#"{"alg":"EdDSA","kid":"test-only-NOT-REAL"}"#, &b)?;
        assert_eq!(
            verify(&b, &forged, "tsuguard", NOW, None, &k),
            Err(Rejected::Signature(SigError::BadSignature))
        );
        // Thân không phải JSON nhưng chữ ký sai ⇒ lỗi chữ ký, không phải lỗi JSON (chưa parse).
        assert_eq!(
            verify(b"xx", &forged, "tsuguard", NOW, None, &k),
            Err(Rejected::Signature(SigError::BadSignature))
        );
        Ok(())
    }
}
