//! Đồng ý cho cảm biến xâm phạm riêng tư (PLAN mục 5, ADR-0009). Hiện chỉ có S6 clipboard.
//!
//! - Lưu ở `$TSUGUARD_HOME/consent.json` (600). Không có tệp / tệp hỏng / phiên bản khác ⇒ coi như **chưa đồng ý**.
//! - Đồng ý gắn với `PRIVACY_VERSION`: đổi nội dung `PRIVACY.md` theo hướng đọc/giữ thêm dữ liệu ⇒ tăng số này ⇒ đồng ý cũ
//!   hết hiệu lực, người dùng phải đồng ý lại trên màn hình mới.
//! - Chỉ bật qua màn hình đồng ý của khay (IPC `set_consent` kèm phiên bản văn bản đã hiển thị). Tắt thì ở đâu cũng được.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Phiên bản văn bản quyền riêng tư (`PRIVACY.md` + màn hình đồng ý) mà đồng ý hiện hành phải khớp.
pub const PRIVACY_VERSION: u32 = 6;

pub const SENSORS: [&str; 1] = ["clipboard"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Grant {
    pub granted_at: i64,
    pub privacy_version: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Consents {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clipboard: Option<Grant>,
}

impl Consents {
    /// S6 được phép chạy: đã đồng ý đúng phiên bản văn bản hiện hành.
    pub fn clipboard_active(&self) -> bool {
        self.clipboard
            .is_some_and(|g| g.privacy_version == PRIVACY_VERSION)
    }

    /// Trạng thái gửi cho khay/CLI.
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "privacy_version": PRIVACY_VERSION,
            "clipboard": {
                "active": self.clipboard_active(),
                "granted_at": self.clipboard.map(|g| g.granted_at),
                "granted_version": self.clipboard.map(|g| g.privacy_version),
            }
        })
    }
}

pub fn default_path() -> PathBuf {
    crate::paths::data_dir().join("consent.json")
}

/// Đọc; lỗi đọc/phân tích ⇒ chưa đồng ý gì (an toàn mặc định).
pub fn load(path: &Path) -> Consents {
    std::fs::read(path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

/// Ghi nguyên tử, quyền 600.
pub fn save(path: &Path, consents: &Consents) -> std::io::Result<()> {
    use std::io::Write;
    let dir = path.parent().unwrap_or(Path::new("."));
    crate::paths::create_private_dir(dir)?;
    let tmp = dir.join(".consent.json.tmp");
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    let mut f = o.open(&tmp)?;
    f.write_all(&serde_json::to_vec_pretty(consents).map_err(std::io::Error::other)?)?;
    f.sync_all()?;
    drop(f);
    std::fs::rename(&tmp, path)
}

/// Áp một yêu cầu đổi đồng ý. Bật phải kèm đúng `PRIVACY_VERSION` (người dùng đã thấy văn bản hiện hành).
pub fn apply(
    consents: &mut Consents,
    sensor: &str,
    granted: bool,
    privacy_version: Option<u32>,
    now: i64,
) -> Result<(), String> {
    if sensor != "clipboard" {
        return Err(format!("cảm biến không cần/không hỗ trợ đồng ý: {sensor}"));
    }
    if !granted {
        consents.clipboard = None;
        return Ok(());
    }
    match privacy_version {
        Some(v) if v == PRIVACY_VERSION => {
            consents.clipboard = Some(Grant {
                granted_at: now,
                privacy_version: v,
            });
            Ok(())
        }
        Some(v) => Err(format!(
            "văn bản đồng ý đã cũ (phiên bản {v}, hiện hành {PRIVACY_VERSION}) - mở lại màn hình đồng ý"
        )),
        None => Err("bật cần phiên bản văn bản đồng ý đã hiển thị".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn privacy_document_version_matches_constant() {
        let doc = include_str!("../../../PRIVACY.md");
        let marker = format!("**Phiên bản văn bản: {PRIVACY_VERSION}**");
        assert!(doc.contains(&marker), "PRIVACY.md phải ghi {marker}");
    }

    #[test]
    fn default_is_off_and_version_bound() -> Result<(), String> {
        let dir = std::env::temp_dir().join(format!("tg-consent-{}", std::process::id()));
        let path = dir.join("consent.json");
        assert!(!load(&path).clipboard_active());
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        std::fs::write(&path, b"{rac").map_err(|e| e.to_string())?;
        assert!(!load(&path).clipboard_active());
        let mut c = Consents::default();
        assert!(apply(&mut c, "clipboard", true, None, 1).is_err());
        assert!(apply(&mut c, "clipboard", true, Some(PRIVACY_VERSION + 1), 1).is_err());
        assert!(apply(&mut c, "shell", true, Some(PRIVACY_VERSION), 1).is_err());
        apply(&mut c, "clipboard", true, Some(PRIVACY_VERSION), 7)?;
        save(&path, &c).map_err(|e| e.to_string())?;
        assert!(load(&path).clipboard_active());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path)
                .map_err(|e| e.to_string())?
                .permissions()
                .mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        // Đồng ý cho văn bản cũ không còn hiệu lực.
        let old = Consents {
            clipboard: Some(Grant {
                granted_at: 1,
                privacy_version: PRIVACY_VERSION - 1,
            }),
        };
        assert!(!old.clipboard_active());
        apply(&mut c, "clipboard", false, None, 8)?;
        assert!(!c.clipboard_active());
        let _ = std::fs::remove_dir_all(&dir);
        Ok(())
    }
}
