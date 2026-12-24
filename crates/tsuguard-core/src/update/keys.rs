//! Khoá công khai Ed25519 ghim lúc dựng (ADR-0013 mục 3).
//!
//! Không tải JWKS lúc chạy; không biến môi trường, đối số hay tệp cấu hình nào thêm được khoá hay đổi URL - mọi đường
//! như thế là đường vòng qua cổng. Xoay khoá = phát hành bản ghim `kid` mới TRƯỚC khi máy chủ bắt đầu ký bằng nó.

/// Một khoá ghim: `kid` + 32 byte khoá thô (trường `x` của JWK).
pub type PinnedKey = (&'static str, [u8; 32]);

/// Khoá ký bản kê phiên bản chung của hệ (`APP_INTEGRITY.md` 2.1). Là `x` của
/// `versions-jwks.json` cạnh bản kê (`MANIFEST_URL`; đọc 03/12/2026, trùng tsucwico ghim từ 27/11);
/// `data/versions/jwks.json` là bản sao tệp đó, test đỏ khi hai nơi lệch nhau.
///
/// Xoay khoá (phiếu HD-0029 + HD-0200, XK-0001 của tsumind): `tsu-versions-2026` nằm trên máy trước 29/11/2026 nên coi như đã lộ; tsumind.com
/// đã chuyển ký sang `tsu-versions-2026b` và gỡ khoá cũ khỏi JWKS (11/12/2026) ⇒ đã GỠ khỏi bảng này, kid cũ bị từ chối.
pub const VERSIONS: &[PinnedKey] = &[(
    "tsu-versions-2026b",
    [
        0xe9, 0x62, 0xfe, 0xc2, 0x87, 0x26, 0x84, 0x92, 0xbf, 0x50, 0xb2, 0x30, 0xcb, 0xd5, 0x14,
        0x71, 0xe7, 0x40, 0x29, 0x3e, 0x63, 0x25, 0x9d, 0xed, 0x10, 0x89, 0x62, 0xca, 0xd5, 0x64,
        0xe2, 0xad,
    ],
)];

/// Khoá ký gói phát hành của Tsu Guard (`tsuguard_<V>_update-windows-x64.json.sig`, ADR-0013 mục 5). Chủ dự án tạo
/// 24/12/2026, khoá riêng chỉ ở Environment `release` và bản sao ngoại tuyến có mật khẩu. `data/updater/jwks.json` là bản công khai,
/// test đỏ khi hai nơi lệch nhau. Danh sách rỗng ⇒ `update install` từ chối tải gói.
pub const RELEASE: &[PinnedKey] = &[(
    "tsuguard-updater-2026",
    [
        0x7e, 0xc3, 0xf2, 0x7c, 0x2a, 0xb3, 0x01, 0xc6, 0xdc, 0x06, 0x07, 0x8b, 0x7e, 0xe2, 0x5c,
        0xbe, 0x8f, 0x58, 0x4a, 0x48, 0x31, 0xfc, 0x5f, 0x5a, 0xa1, 0x0f, 0x68, 0x64, 0x7f, 0xd7,
        0xd9, 0x94,
    ],
)];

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

    /// Khoá phát hành công khai (`packaging/mo_ta_goi.py` từ chối ký khi khoá riêng không ứng với tệp này).
    const UPDATER_JWKS: &str = include_str!("../../../../data/updater/jwks.json");

    #[test]
    fn khoa_ghim_trung_jwks_da_cong_bo() -> Result<(), String> {
        same_keys(JWKS, VERSIONS)?;
        same_keys(UPDATER_JWKS, RELEASE)
    }

    fn same_keys(jwks: &str, pinned: &[PinnedKey]) -> Result<(), String> {
        let jwks: serde_json::Value = serde_json::from_str(jwks).map_err(|e| e.to_string())?;
        let keys = jwks["keys"].as_array().ok_or("thiếu keys")?;
        assert_eq!(
            keys.len(),
            pinned.len(),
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
                find(pinned, kid).map(|k| k.as_slice()),
                Some(x.as_slice()),
                "khoá `{kid}` lệch JWKS"
            );
        }
        Ok(())
    }

    #[test]
    fn chi_ghim_kid_moi_sau_xoay_khoa() {
        assert_eq!(VERSIONS.len(), 1);
        assert!(find(VERSIONS, "tsu-versions-2026b").is_some());
        assert!(
            find(VERSIONS, "tsu-versions-2026").is_none(),
            "kid cũ đã gỡ"
        );
    }

    #[test]
    fn khoa_phat_hanh_tach_khoi_khoa_ban_ke() {
        assert_eq!(RELEASE.len(), 1);
        let khoa = find(RELEASE, "tsuguard-updater-2026");
        assert!(khoa.is_some());
        // Khoá bản kê không ký được gói và ngược lại (ADR-0013 mục 5).
        assert!(
            VERSIONS
                .iter()
                .all(|(kid, k)| *kid != "tsuguard-updater-2026" && Some(k) != khoa)
        );
        assert!(find(VERSIONS, "tsu-versions-2025").is_none());
        assert!(find(VERSIONS, "").is_none());
    }
}
