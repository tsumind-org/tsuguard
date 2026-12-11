//! Khoá công khai Ed25519 ghim lúc dựng (ADR-0013 mục 3).
//!
//! Không tải JWKS lúc chạy; không biến môi trường, đối số hay tệp cấu hình nào thêm được khoá hay đổi URL - mọi đường
//! như thế là đường vòng qua cổng. Xoay khoá = phát hành bản ghim `kid` mới TRƯỚC khi máy chủ bắt đầu ký bằng nó.

/// Một khoá ghim: `kid` + 32 byte khoá thô (trường `x` của JWK).
pub type PinnedKey = (&'static str, [u8; 32]);

/// Khoá ký bản kê phiên bản chung của hệ (`APP_INTEGRITY.md` 2.1). Là `x` của
/// `https://tsumind.com/.well-known/tsudev/versions-jwks.json` (đọc 03/12/2026, trùng tsucwico ghim từ 27/11);
/// `data/versions/jwks.json` là bản sao tệp đó, test đỏ khi hai nơi lệch nhau.
///
/// Xoay khoá (phiếu HD-0029, XK-0001 của tsumind): `tsu-versions-2026` nằm trên máy trước 29/11/2026 nên coi như đã lộ - GỠ khỏi bảng này ở bản
/// phát hành đầu tiên sau khi tsumind.com báo đã chuyển sang ký bằng `tsu-versions-2026b` (đọc 11/12/2026, khớp phiếu).
pub const VERSIONS: &[PinnedKey] = &[
    (
        "tsu-versions-2026",
        [
            0x95, 0xdd, 0x5f, 0x16, 0x80, 0x5d, 0x5a, 0x66, 0x14, 0xfe, 0x24, 0xca, 0x12, 0xaf,
            0x3f, 0xd3, 0x1f, 0xb4, 0x28, 0x15, 0x8e, 0xa3, 0x65, 0x36, 0x28, 0x92, 0x15, 0x2c,
            0xbf, 0x13, 0x54, 0x12,
        ],
    ),
    (
        "tsu-versions-2026b",
        [
            0xe9, 0x62, 0xfe, 0xc2, 0x87, 0x26, 0x84, 0x92, 0xbf, 0x50, 0xb2, 0x30, 0xcb, 0xd5,
            0x14, 0x71, 0xe7, 0x40, 0x29, 0x3e, 0x63, 0x25, 0x9d, 0xed, 0x10, 0x89, 0x62, 0xca,
            0xd5, 0x64, 0xe2, 0xad,
        ],
    ),
];

/// Khoá ký gói phát hành của Tsu Guard (`release.json.sig`, ADR-0013 mục 5). RỖNG tới khi khoá được sinh trên máy
/// sạch (P7, sau phiếu XK3 - ADR-0010 cấm sinh khoá ký trên máy hiện tại). Rỗng ⇒ `update install` từ chối tải gói.
pub const RELEASE: &[PinnedKey] = &[];

/// Khoá ứng với `kid`, nếu được ghim.
pub fn find<'a>(keys: &'a [PinnedKey], kid: &str) -> Option<&'a [u8; 32]> {
    keys.iter().find(|(k, _)| *k == kid).map(|(_, key)| key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine as _;
    use base64::engine::general_purpose::URL_SAFE_NO_PAD;

    const JWKS: &str = include_str!("../../../../data/versions/jwks.json");

    #[test]
    fn khoa_ghim_trung_jwks_da_cong_bo() -> Result<(), String> {
        let jwks: serde_json::Value = serde_json::from_str(JWKS).map_err(|e| e.to_string())?;
        let keys = jwks["keys"].as_array().ok_or("thiếu keys")?;
        assert_eq!(
            keys.len(),
            VERSIONS.len(),
            "mọi khoá đã công bố đều được ghim"
        );
        for jwk in keys {
            assert_eq!(jwk["kty"], "OKP");
            assert_eq!(jwk["crv"], "Ed25519");
            assert_eq!(jwk["alg"], "EdDSA");
            let kid = jwk["kid"].as_str().ok_or("thiếu kid")?;
            let x = URL_SAFE_NO_PAD
                .decode(jwk["x"].as_str().ok_or("thiếu x")?)
                .map_err(|e| e.to_string())?;
            assert_eq!(
                find(VERSIONS, kid).map(|k| k.as_slice()),
                Some(x.as_slice()),
                "khoá `{kid}` lệch JWKS"
            );
        }
        Ok(())
    }

    #[test]
    fn ghim_ca_hai_kid_xoay_khoa() {
        assert!(find(VERSIONS, "tsu-versions-2026").is_some());
        assert!(find(VERSIONS, "tsu-versions-2026b").is_some());
        assert_ne!(
            find(VERSIONS, "tsu-versions-2026"),
            find(VERSIONS, "tsu-versions-2026b")
        );
    }

    #[test]
    fn chua_co_khoa_phat_hanh_truoc_p7() {
        // Đổi test này cùng lúc ghim khoá phát hành thật (P7, máy sạch) - không bao giờ ghim khoá test.
        assert!(RELEASE.is_empty());
        assert!(find(VERSIONS, "tsu-versions-2025").is_none());
        assert!(find(VERSIONS, "").is_none());
    }
}
