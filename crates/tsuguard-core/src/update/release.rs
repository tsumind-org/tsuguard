//! Mô tả gói cập nhật có chữ ký `tsuguard_<V>_update-windows-x64.json` + `.sig` (đường E2, ADR-0013 mục 5;
//! `APP_INTEGRITY.md` 2.7.1).
//!
//! Gói chỉ được cài khi: chữ ký Ed25519 của khoá phát hành ghim lúc dựng đúng ⇒ đúng sản phẩm, nền tảng, kiến trúc ⇒ phiên
//! bản TRÙNG `latest` của bản kê chung VÀ lớn hơn bản đang chạy (chống hạ cấp) ⇒ `asset` đúng khuôn tên ⇒ tệp tải về đúng cỡ
//! và SHA-256 đã khai. Phiên bản nằm TRONG phần được ký, nên kẻ kiểm soát đường tải không thể đưa một gói cũ (có chữ ký thật)
//! để hạ cấp. Tên tệp mô tả và tên gói dựng từ hằng số + `latest`, không lấy từ dữ liệu tải về.
//!
//! ```json
//! {"v":1,"product":"tsuguard","platform":"windows","arch":"x64","version":"26.12.0101",
//!  "asset":"tsuguard_26.12.0101_windows-x64-setup.exe","size":123,"sha256":"<64 hex thường>"}
//! ```

use super::jws::{self, SigError};
use super::keys::PinnedKey;
use super::version::AppVersion;
use serde::Deserialize;
use sha2::{Digest, Sha256};

pub const MAX_RELEASE_JSON_BYTES: usize = 64 * 1024;
/// Bộ cài lớn nhất chấp nhận tải.
pub const MAX_INSTALLER_BYTES: u64 = 256 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReleaseRejected {
    TooLarge,
    Signature(SigError),
    InvalidJson,
    UnsupportedFormat,
    WrongProduct,
    WrongPlatform,
    WrongArch,
    /// Phiên bản trong gói khác `latest` của bản kê chung.
    VersionMismatch,
    /// Không mới hơn bản đang chạy (hạ cấp/cài lại).
    NotNewer,
    /// `asset` khác tên bộ cài dựng từ `latest`.
    WrongAsset,
    BadFileEntry,
}

impl std::fmt::Display for ReleaseRejected {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooLarge => f.write_str("mô tả gói lớn hơn cho phép"),
            Self::Signature(e) => write!(f, "chữ ký mô tả gói: {e}"),
            Self::InvalidJson => f.write_str("mô tả gói không phải JSON hợp lệ"),
            Self::UnsupportedFormat => f.write_str("mô tả gói có phiên bản định dạng chưa hỗ trợ"),
            Self::WrongProduct => f.write_str("mô tả gói không phải của Tsu Guard"),
            Self::WrongPlatform => f.write_str("mô tả gói không dành cho Windows"),
            Self::WrongArch => f.write_str("mô tả gói không dành cho máy x64"),
            Self::VersionMismatch => f.write_str("phiên bản trong mô tả gói khác bản kê phiên bản"),
            Self::NotNewer => f.write_str("gói không mới hơn bản đang chạy (chống hạ cấp)"),
            Self::WrongAsset => f.write_str("tên bộ cài trong mô tả gói sai khuôn"),
            Self::BadFileEntry => f.write_str("cỡ hoặc SHA-256 trong mô tả gói sai dạng"),
        }
    }
}

/// Bộ cài đã ký: tên, cỡ, SHA-256.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseFile {
    pub name: String,
    pub sha256: String,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    v: u32,
    product: String,
    platform: String,
    arch: String,
    version: String,
    asset: String,
    size: u64,
    sha256: String,
}

/// Gói đã kiểm: chỉ còn bộ cài cần tải.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedRelease {
    pub version: AppVersion,
    pub installer: ReleaseFile,
}

/// Tên bộ cài theo `VERSIONING.md` 2.2.
pub fn installer_name(version: AppVersion) -> String {
    format!("tsuguard_{version}_windows-x64-setup.exe")
}

/// Tên tệp mô tả gói (`APP_INTEGRITY.md` 2.7.1); chữ ký là tên này + `.sig`.
pub fn descriptor_name(version: AppVersion) -> String {
    format!("tsuguard_{version}_update-windows-x64.json")
}

/// Kiểm mô tả gói (xem đầu tệp). `expected` = `latest` của bản kê chung đã kiểm; `current` = bản đang chạy.
pub fn verify(
    bytes: &[u8],
    signature: &[u8],
    keys: &[PinnedKey],
    expected: AppVersion,
    current: AppVersion,
) -> Result<VerifiedRelease, ReleaseRejected> {
    if bytes.len() > MAX_RELEASE_JSON_BYTES {
        return Err(ReleaseRejected::TooLarge);
    }
    jws::verify_detached(bytes, signature, keys).map_err(ReleaseRejected::Signature)?;
    let raw: Raw = serde_json::from_slice(bytes).map_err(|_| ReleaseRejected::InvalidJson)?;
    if raw.v != 1 {
        return Err(ReleaseRejected::UnsupportedFormat);
    }
    if raw.product != super::PRODUCT {
        return Err(ReleaseRejected::WrongProduct);
    }
    if raw.platform != "windows" {
        return Err(ReleaseRejected::WrongPlatform);
    }
    if raw.arch != "x64" {
        return Err(ReleaseRejected::WrongArch);
    }
    let version =
        AppVersion::from_manifest(&raw.version).ok_or(ReleaseRejected::VersionMismatch)?;
    if version != expected {
        return Err(ReleaseRejected::VersionMismatch);
    }
    if version <= current {
        return Err(ReleaseRejected::NotNewer);
    }
    if raw.asset != installer_name(version) {
        return Err(ReleaseRejected::WrongAsset);
    }
    let installer = ReleaseFile {
        name: raw.asset,
        sha256: raw.sha256,
        size: raw.size,
    };
    let hex_ok = installer.sha256.len() == 64
        && installer
            .sha256
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    if !hex_ok || installer.size == 0 || installer.size > MAX_INSTALLER_BYTES {
        return Err(ReleaseRejected::BadFileEntry);
    }
    Ok(VerifiedRelease { version, installer })
}

/// Bộ đếm SHA-256 + cỡ khi tải từng khúc; vượt cỡ đã khai ⇒ dừng ngay.
pub struct FileCheck<'a> {
    expected: &'a ReleaseFile,
    hasher: Sha256,
    seen: u64,
}

impl<'a> FileCheck<'a> {
    pub fn new(expected: &'a ReleaseFile) -> Self {
        Self {
            expected,
            hasher: Sha256::new(),
            seen: 0,
        }
    }

    /// Thêm một khúc. `Err` khi đã vượt cỡ khai báo.
    pub fn update(&mut self, chunk: &[u8]) -> Result<(), String> {
        self.seen = self.seen.saturating_add(chunk.len() as u64);
        if self.seen > self.expected.size {
            return Err(format!(
                "tệp tải về lớn hơn cỡ đã ký ({} byte)",
                self.expected.size
            ));
        }
        self.hasher.update(chunk);
        Ok(())
    }

    /// Kết thúc: đúng cỡ và đúng SHA-256 đã ký.
    pub fn finish(self) -> Result<(), String> {
        if self.seen != self.expected.size {
            return Err(format!(
                "tệp tải về {} byte, đã ký {} byte",
                self.seen, self.expected.size
            ));
        }
        let digest = self.hasher.finalize();
        let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
        if hex != self.expected.sha256 {
            return Err("SHA-256 của tệp tải về khác bản đã ký".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::update::jws::test_support::{keys, sign, sign_ok};

    fn ver(s: &str) -> Result<AppVersion, String> {
        AppVersion::from_manifest(s).ok_or_else(|| s.to_string())
    }

    fn body(version: &str) -> Vec<u8> {
        format!(
            r#"{{"v":1,"product":"tsuguard","platform":"windows","arch":"x64","version":"{version}","asset":"tsuguard_{version}_windows-x64-setup.exe","size":{},"sha256":"{}"}}"#,
            DATA.len(),
            sha(DATA)
        )
        .into_bytes()
    }

    /// Mô tả gói hợp lệ của 26.12.0201 với một chỗ bị đổi.
    fn changed(from: &str, to: &str) -> Vec<u8> {
        let text = String::from_utf8_lossy(&body("26.12.0201")).into_owned();
        assert!(text.contains(from), "{from}");
        text.replacen(from, to, 1).into_bytes()
    }

    const DATA: &[u8] = b"bo-cai-gia-NOT-REAL";

    fn sha(data: &[u8]) -> String {
        Sha256::digest(data)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    /// Mẫu do `packaging/mo_ta_goi.py` ký (khoá dùng một lần, đã bỏ): giữ hai phía cùng khuôn chữ ký và tên trường.
    #[test]
    fn mau_do_cong_cu_phat_hanh_ky_duoc_chap_nhan() -> Result<(), String> {
        const PUB: &[u8; 32] = include_bytes!("../../../../testdata/mo-ta-goi/khoa-cong-khai.bin");
        const JSON: &[u8] = include_bytes!(
            "../../../../testdata/mo-ta-goi/tsuguard_26.12.2401_update-windows-x64.json"
        );
        const SIG: &[u8] = include_bytes!(
            "../../../../testdata/mo-ta-goi/tsuguard_26.12.2401_update-windows-x64.json.sig"
        );
        let keys = [("thu-NOT-REAL", *PUB)];
        let (moi, cu) = (ver("26.12.2401")?, ver("26.12.2301")?);
        let r = verify(JSON, SIG, &keys, moi, cu).map_err(|e| e.to_string())?;
        assert_eq!(r.installer.name, installer_name(moi));
        assert_eq!(r.installer.sha256, sha(DATA));
        let mut doi = JSON.to_vec();
        doi[0] ^= 1;
        assert!(verify(&doi, SIG, &keys, moi, cu).is_err());
        Ok(())
    }

    #[test]
    fn goi_hop_le_roi_kiem_tep_dung_co_dung_bam() -> Result<(), String> {
        let k = keys(7)?;
        let b = body("26.12.0201");
        let r = verify(
            &b,
            &sign_ok(&b)?,
            &k,
            ver("26.12.0201")?,
            ver("26.12.0101")?,
        )
        .map_err(|e| e.to_string())?;
        assert_eq!(
            r.installer.name,
            "tsuguard_26.12.0201_windows-x64-setup.exe"
        );

        let mut ok = FileCheck::new(&r.installer);
        ok.update(&DATA[..5])?;
        ok.update(&DATA[5..])?;
        ok.finish()?;

        let mut short = FileCheck::new(&r.installer);
        short.update(&DATA[..5])?;
        assert!(short.finish().is_err());
        let mut long = FileCheck::new(&r.installer);
        assert!(long.update(&[DATA, b"x"].concat()).is_err());
        let mut tampered = FileCheck::new(&r.installer);
        let mut bad = DATA.to_vec();
        bad[0] ^= 1;
        tampered.update(&bad)?;
        assert!(tampered.finish().is_err());
        Ok(())
    }

    #[test]
    fn ha_cap_lech_phien_ban_sai_san_pham_va_khoa_rong_bi_tu_choi() -> Result<(), String> {
        let k = keys(7)?;
        let check = |b: &[u8],
                     expected: &str,
                     current: &str|
         -> Result<Result<VerifiedRelease, ReleaseRejected>, String> {
            Ok(verify(b, &sign_ok(b)?, &k, ver(expected)?, ver(current)?))
        };
        // Gói cũ có chữ ký thật đưa vào khi bản kê nói bản mới ⇒ lệch.
        let old = body("26.12.0101");
        assert_eq!(
            check(&old, "26.12.0201", "26.11.0101")?,
            Err(ReleaseRejected::VersionMismatch)
        );
        // Bằng hoặc cũ hơn bản đang chạy.
        assert_eq!(
            check(&old, "26.12.0101", "26.12.0101")?,
            Err(ReleaseRejected::NotNewer)
        );
        assert_eq!(
            check(&old, "26.12.0101", "26.12.0201")?,
            Err(ReleaseRejected::NotNewer)
        );
        // Mỗi trường sai ⇒ từ chối với đúng lý do; tên gói lạ/đường dẫn không bao giờ được dùng.
        let upper = sha(DATA).to_uppercase();
        for (from, to, want) in [
            (
                "asset\":\"",
                "asset\":\"..\\\\",
                ReleaseRejected::WrongAsset,
            ),
            (
                "asset\":\"tsuguard_26.12.0201",
                "asset\":\"tsuguard_26.12.0101",
                ReleaseRejected::WrongAsset,
            ),
            ("\"tsuguard\"", "\"khac\"", ReleaseRejected::WrongProduct),
            ("\"windows\"", "\"linux\"", ReleaseRejected::WrongPlatform),
            ("\"x64\"", "\"arm64\"", ReleaseRejected::WrongArch),
            ("\"v\":1", "\"v\":2", ReleaseRejected::UnsupportedFormat),
            (
                sha(DATA).as_str(),
                upper.as_str(),
                ReleaseRejected::BadFileEntry,
            ),
            // Trường lạ (vd. URL tải tuỳ ý) hoặc thiếu trường ⇒ từ chối cả tệp.
            (
                "{",
                "{\"url\":\"https://evil.example/\",",
                ReleaseRejected::InvalidJson,
            ),
            ("\"arch\":\"x64\",", "", ReleaseRejected::InvalidJson),
        ] {
            assert_eq!(
                check(&changed(from, to), "26.12.0201", "26.12.0101")?,
                Err(want),
                "{from} -> {to}"
            );
        }
        // Chữ ký khoá khác; bản dựng chưa ghim khoá phát hành (trước P7).
        let b = body("26.12.0201");
        let forged = sign(9, r#"{"alg":"EdDSA","kid":"test-only-NOT-REAL"}"#, &b)?;
        assert_eq!(
            verify(&b, &forged, &k, ver("26.12.0201")?, ver("26.12.0101")?),
            Err(ReleaseRejected::Signature(SigError::BadSignature))
        );
        assert_eq!(
            verify(
                &b,
                &sign_ok(&b)?,
                crate::update::keys::RELEASE,
                ver("26.12.0201")?,
                ver("26.12.0101")?
            ),
            Err(ReleaseRejected::Signature(SigError::UnknownKey))
        );
        Ok(())
    }
}
