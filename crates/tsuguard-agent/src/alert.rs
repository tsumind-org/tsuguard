//! Cảnh báo đã che - đơn vị duy nhất đi qua hàng đợi, SQLite, IPC và thông báo. Không có trường nào chứa giá trị
//! secret: chỉ mô tả luật, bản che (`tiền tố…[độ dài]`), đường dẫn + dòng.

use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Alert {
    /// Khoá khử trùng lặp: vân tay HMAC (S4) hoặc mã phát hiện tư thế (S8).
    pub key: String,
    /// Cảm biến: `S4` (theo dõi tệp), `S6` (clipboard, khi đã đồng ý), `S8` (tư thế máy).
    pub sensor: String,
    pub severity: String,
    pub title: String,
    pub body: String,
    /// Nơi phát hiện (đường dẫn + dòng, hoặc đối tượng tư thế máy).
    pub location: String,
    /// S4: đường dẫn tuyệt đối của tệp (để daemon tự xử lý "thêm .gitignore"/"dương tính giả"; khay không bao giờ gửi
    /// đường dẫn). `None` với S8.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// S4: mã luật phát hiện (vd. `github-pat`) - để khay chỉ đúng trang thu hồi của nhà cung cấp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule: Option<String>,
}

impl Alert {
    /// S4: secret trong tệp chưa bị gitignore (R4). `file` = đường dẫn tuyệt đối của tệp đã quét.
    pub fn from_secret(finding: &tsuguard_core::finding::Finding, file: &Path) -> Self {
        let masked = finding
            .masked
            .as_ref()
            .map(|m| format!(" {m}"))
            .unwrap_or_default();
        let line = if finding.line > 0 {
            format!(" dòng {}", finding.line)
        } else {
            String::new()
        };
        Self {
            key: finding.fingerprint.as_str().to_owned(),
            sensor: "S4".into(),
            severity: finding.severity.label_vi().into(),
            title: "Tsu Guard: secret trong tệp CHƯA bị gitignore".into(),
            body: format!(
                "{}{masked} - mức {}. Thêm tệp vào .gitignore hoặc chuyển secret ra .env.",
                finding.description,
                finding.severity.label_vi()
            ),
            location: format!("{}{line}", file.display()),
            path: Some(file.display().to_string()),
            rule: Some(finding.rule.clone()),
        }
    }

    /// S6: secret trong clipboard (chỉ khi đã đồng ý). Không có đường dẫn; bản che như S4.
    pub fn from_clipboard(finding: &tsuguard_core::finding::Finding) -> Self {
        let masked = finding
            .masked
            .as_ref()
            .map(|m| format!(" {m}"))
            .unwrap_or_default();
        Self {
            key: finding.fingerprint.as_str().to_owned(),
            sensor: "S6".into(),
            severity: finding.severity.label_vi().into(),
            title: "Tsu Guard: clipboard đang chứa secret".into(),
            body: format!(
                "{}{masked}. Đừng dán vào chat, AI, issue. Dán xong vào đúng chỗ: xoá clipboard và mục trong lịch sử Win+V.",
                finding.description
            ),
            location: "clipboard".into(),
            path: None,
            rule: Some(finding.rule.clone()),
        }
    }

    /// S8: dấu hiệu mã độc/tư thế máy.
    pub fn from_posture(finding: &tsuguard_core::posture::Finding) -> Self {
        Self {
            key: finding.id.clone(),
            sensor: "S8".into(),
            severity: format!("{:?}", finding.severity).to_lowercase(),
            title: format!("Tsu Guard: {}", finding.ioc_name),
            body: format!("{}: {}", finding.kind.label_vi(), finding.subject),
            location: finding.subject.clone(),
            path: None,
            rule: None,
        }
    }

    /// S4/S7 (Phase PD): bí mật chép không mã hoá ra ổ ngoài hoặc vào bản nén. Không có nội dung tệp, chỉ đường dẫn.
    pub fn from_exposure(item: &crate::audit::AuditItem) -> Self {
        Self {
            key: format!("pd-copy:{}", item.subject),
            sensor: "S4".into(),
            severity: format!("{:?}", item.severity).to_lowercase(),
            title: "Tsu Guard: bí mật chép không mã hoá".into(),
            body: item.detail.clone(),
            location: item.subject.clone(),
            path: None,
            rule: Some("tsuguard-unencrypted-copy".into()),
        }
    }

    /// Cảnh báo tự sinh của daemon (trạng thái task đổi, công cụ hệ thống hỏng...).
    pub fn system(key: &str, title: &str, body: &str) -> Self {
        Self {
            key: key.into(),
            sensor: "S8".into(),
            severity: "high".into(),
            title: title.into(),
            body: body.into(),
            location: key.into(),
            path: None,
            rule: None,
        }
    }
}
