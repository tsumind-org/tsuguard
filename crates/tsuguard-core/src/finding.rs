//! Mô hình phát hiện đã che (an toàn để in/ghi/serialize) và chấm điểm mức nghiêm trọng theo ngữ cảnh.

use serde::{Deserialize, Serialize};

use crate::rules::{Confidence, Kind};
use crate::secret::{Fingerprint, Masked};

/// Mức nghiêm trọng (dùng cho chính sách chặn/cảnh báo ở P2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Info,
    Low,
    Medium,
    High,
    Critical,
}

impl Severity {
    pub fn parse(text: &str) -> Option<Self> {
        Some(match text.to_ascii_lowercase().as_str() {
            "info" => Self::Info,
            "low" => Self::Low,
            "medium" => Self::Medium,
            "high" => Self::High,
            "critical" => Self::Critical,
            _ => return None,
        })
    }

    pub fn label_vi(self) -> &'static str {
        match self {
            Self::Info => "thông tin",
            Self::Low => "thấp",
            Self::Medium => "trung bình",
            Self::High => "cao",
            Self::Critical => "nghiêm trọng",
        }
    }
}

/// Ngữ cảnh của tệp chứa phát hiện. `None` = không biết (không phải repo git, hoặc git không chạy được).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct FileContext {
    pub in_repo: bool,
    pub tracked: Option<bool>,
    pub ignored: Option<bool>,
}

/// Nguồn của phát hiện.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    /// Tệp trên đĩa.
    File,
    /// Dòng thêm mới trong vùng staged.
    Staged,
    /// Dòng thêm mới trong một commit.
    History,
}

/// Một phát hiện đã che. Không có trường nào chứa giá trị secret.
#[derive(Debug, Clone, Serialize)]
pub struct Finding {
    pub rule: String,
    pub description: String,
    pub kind: Kind,
    pub confidence: Confidence,
    pub severity: Severity,
    pub source: Source,
    /// Đường dẫn dùng `/`, tương đối với gốc quét hoặc gốc repo.
    pub path: String,
    /// Dòng đếm từ 1; 0 = cả tệp (luật theo tên tệp).
    pub line: usize,
    pub column: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub masked: Option<Masked>,
    pub fingerprint: Fingerprint,
    pub context: FileContext,
}

/// Mức nghiêm trọng = độ tin cậy × loại × ngữ cảnh.
///
/// - Khoá riêng, khoá ký, kho khoá có độ tin cậy cao ⇒ nghiêm trọng (lộ là mất quyền kiểm soát chuỗi cung ứng).
/// - Đường dẫn cá nhân chỉ là thông tin.
/// - Tệp đã gitignore và chưa tracked (chỉ nằm trên máy) ⇒ tối đa *thấp* (R4: cái nguy hiểm là tệp KHÔNG bị ignore).
/// - Phát hiện trong lịch sử/staged luôn coi như đã tracked.
pub fn severity(kind: Kind, confidence: Confidence, ctx: &FileContext, source: Source) -> Severity {
    if kind == Kind::PersonalPath {
        return Severity::Info;
    }
    let mut s = match confidence {
        Confidence::High => match kind {
            Kind::PrivateKey | Kind::SigningKey | Kind::Keystore => Severity::Critical,
            _ => Severity::High,
        },
        Confidence::Medium => Severity::Medium,
        Confidence::Low => Severity::Low,
    };
    if source == Source::File && ctx.ignored == Some(true) && ctx.tracked != Some(true) {
        s = s.min(Severity::Low);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn severity_matrix() {
        let plain = FileContext::default();
        let ignored = FileContext {
            in_repo: true,
            tracked: Some(false),
            ignored: Some(true),
        };
        let s = |k, c, ctx: &FileContext, src| severity(k, c, ctx, src);
        assert_eq!(
            s(Kind::PrivateKey, Confidence::High, &plain, Source::File),
            Severity::Critical
        );
        assert_eq!(
            s(Kind::Credential, Confidence::High, &plain, Source::File),
            Severity::High
        );
        assert_eq!(
            s(Kind::Credential, Confidence::High, &ignored, Source::File),
            Severity::Low
        );
        assert_eq!(
            s(Kind::Credential, Confidence::High, &ignored, Source::Staged),
            Severity::High
        );
        assert_eq!(
            s(Kind::PersonalPath, Confidence::High, &plain, Source::File),
            Severity::Info
        );
        assert_eq!(Severity::parse("HIGH"), Some(Severity::High));
    }
}
