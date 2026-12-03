//! Bản kê gói phát hành `release.json` + `release.json.sig` (đường E2, ADR-0013 mục 5; `APP_INTEGRITY.md` I4).
//!
//! Gói chỉ được cài khi: chữ ký Ed25519 của khoá phát hành ghim lúc dựng đúng ⇒ đúng sản phẩm + nền tảng ⇒ phiên bản
//! TRÙNG `latest` của bản kê chung VÀ lớn hơn bản đang chạy (chống hạ cấp) ⇒ tệp tải về đúng cỡ + SHA-256 đã khai.
//! Phiên bản nằm TRONG phần được ký, nên kẻ kiểm soát đường tải không thể đưa một gói cũ (có chữ ký thật) để hạ cấp.
//!
//! ```json
//! {"v":1,"product":"tsuguard","version":"26.12.0101","platform":"windows",
//!  "files":[{"name":"tsuguard_26.12.0101_windows-x64-setup.exe","sha256":"<64 hex thường>","size":123}]}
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
    /// Phiên bản trong gói khác `latest` của bản kê chung.
    VersionMismatch,
    /// Không mới hơn bản đang chạy (hạ cấp/cài lại).
    NotNewer,
    NoInstaller,
    BadFileEntry,
}

impl std::fmt::Display for ReleaseRejected {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooLarge => f.write_str("release.json lớn hơn cho phép"),
            Self::Signature(e) => write!(f, "release.json.sig: {e}"),
            Self::InvalidJson => f.write_str("release.json không phải JSON hợp lệ"),
            Self::UnsupportedFormat => {
                f.write_str("release.json có phiên bản định dạng chưa hỗ trợ")
            }
            Self::WrongProduct => f.write_str("release.json không phải của Tsu Guard"),
            Self::WrongPlatform => f.write_str("release.json không dành cho Windows"),
            Self::VersionMismatch => {
                f.write_str("phiên bản trong release.json khác bản kê phiên bản")
            }
            Self::NotNewer => f.write_str("gói không mới hơn bản đang chạy (chống hạ cấp)"),
            Self::NoInstaller => f.write_str("release.json không có bộ cài Windows x64"),
            Self::BadFileEntry => f.write_str("mục tệp trong release.json sai dạng"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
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
    version: String,
    platform: String,
    files: Vec<ReleaseFile>,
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

/// Kiểm `release.json` (xem đầu tệp). `expected` = `latest` của bản kê chung đã kiểm; `current` = bản đang chạy.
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
    let version =
        AppVersion::from_manifest(&raw.version).ok_or(ReleaseRejected::VersionMismatch)?;
    if version != expected {
        return Err(ReleaseRejected::VersionMismatch);
    }
    if version <= current {
        return Err(ReleaseRejected::NotNewer);
    }
    let name = installer_name(version);
    let installer = raw
        .files
        .into_iter()
        .find(|f| f.name == name)
        .ok_or(ReleaseRejected::NoInstaller)?;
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

    fn body(version: &str, files: &str) -> Vec<u8> {
        format!(r#"{{"v":1,"product":"tsuguard","version":"{version}","platform":"windows","files":{files}}}"#)
            .into_bytes()
    }

    const DATA: &[u8] = b"bo-cai-gia-NOT-REAL";

    fn sha(data: &[u8]) -> String {
        Sha256::digest(data)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    fn files(version: &str) -> String {
        format!(
            r#"[{{"name":"tsuguard_{version}_windows-x64-setup.exe","sha256":"{}","size":{}}}]"#,
            sha(DATA),
            DATA.len()
        )
    }

    #[test]
    fn goi_hop_le_roi_kiem_tep_dung_co_dung_bam() -> Result<(), String> {
        let k = keys(7)?;
        let b = body("26.12.0201", &files("26.12.0201"));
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
        let old = body("26.12.0101", &files("26.12.0101"));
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
        // Tên tệp lạ / đường dẫn ⇒ không có bộ cài.
        let odd = body(
            "26.12.0201",
            &files("26.12.0201").replace("tsuguard_", "..\\\\tsuguard_"),
        );
        assert_eq!(
            check(&odd, "26.12.0201", "26.12.0101")?,
            Err(ReleaseRejected::NoInstaller)
        );
        let other = String::from_utf8_lossy(&body("26.12.0201", "[]"))
            .replace("\"tsuguard\"", "\"khac\"")
            .into_bytes();
        assert_eq!(
            check(&other, "26.12.0201", "26.12.0101")?,
            Err(ReleaseRejected::WrongProduct)
        );
        let linux = String::from_utf8_lossy(&body("26.12.0201", "[]"))
            .replace("windows", "linux")
            .into_bytes();
        assert_eq!(
            check(&linux, "26.12.0201", "26.12.0101")?,
            Err(ReleaseRejected::WrongPlatform)
        );
        let upper = body(
            "26.12.0201",
            &format!(
                r#"[{{"name":"tsuguard_26.12.0201_windows-x64-setup.exe","sha256":"{}","size":{}}}]"#,
                sha(DATA).to_uppercase(),
                DATA.len()
            ),
        );
        assert_eq!(
            check(&upper, "26.12.0201", "26.12.0101")?,
            Err(ReleaseRejected::BadFileEntry)
        );
        // Trường lạ (vd. URL tải tuỳ ý) ⇒ từ chối cả tệp.
        let extra = br#"{"v":1,"url":"https://evil.example/","product":"tsuguard","version":"26.12.0201","platform":"windows","files":[]}"#;
        assert_eq!(
            check(extra, "26.12.0201", "26.12.0101")?,
            Err(ReleaseRejected::InvalidJson)
        );
        // Chữ ký khoá khác; bản dựng chưa ghim khoá phát hành (trước P7).
        let b = body("26.12.0201", &files("26.12.0201"));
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
