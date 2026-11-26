//! Lớp kiểm hình thức (ADR-0004 mục 5.3): nâng/hạ độ tin cậy của một phát hiện bằng cấu trúc của chính giá trị,
//! không gọi mạng. Mỗi hàm chỉ đọc `Secret::expose()`, không sao chép giá trị ra ngoài.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use regex::bytes::Regex;
use std::sync::OnceLock;

use crate::rules::Confidence;
use crate::secret::Secret;

/// Kết luận của lớp kiểm hình thức.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Cấu trúc đúng (checksum khớp, giải mã được...) ⇒ độ tin cậy cao.
    Confirm,
    /// Không kết luận được ⇒ giữ độ tin cậy gốc.
    Keep,
    /// Sai cấu trúc (checksum lệch, mẫu ví dụ) ⇒ hạ xuống thấp.
    Weaken,
    /// Chắc chắn không phải secret (chỗ giữ chỗ) ⇒ bỏ.
    Reject,
}

impl Verdict {
    pub fn apply(self, base: Confidence) -> Option<Confidence> {
        match self {
            Self::Confirm => Some(Confidence::High),
            Self::Keep => Some(base),
            Self::Weaken => Some(Confidence::Low),
            Self::Reject => None,
        }
    }
}

/// `data` là cả đoạn đang quét (để kiểm luật đi cặp, vd. AWS key id + secret).
pub fn validate(rule_id: &str, secret: &Secret, data: &[u8]) -> Verdict {
    let v = secret.expose();
    match rule_id {
        "github-pat" | "github-oauth" | "github-app-token" | "github-refresh-token" => github(v),
        "private-key" => pem(v, data),
        "tsuguard-aws-secret-key" => aws_pair(data),
        "tsuguard-azure-storage-key" => azure_key(v),
        "tsuguard-db-uri-password" | "tsuguard-generic-password" | "tsuguard-env-password" => {
            if placeholder(v) {
                Verdict::Reject
            } else {
                Verdict::Keep
            }
        }
        _ => Verdict::Keep,
    }
}

const B62: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

/// Token GitHub định dạng 2021: `<tiền tố>_` + 30 ký tự + 6 ký tự base62 của CRC32(30 ký tự đó).
fn github(v: &[u8]) -> Verdict {
    let Some(pos) = v.iter().position(|&b| b == b'_') else {
        return Verdict::Keep;
    };
    let body = &v[pos + 1..];
    if body.len() != 36 {
        return Verdict::Keep;
    }
    let (payload, check) = body.split_at(30);
    let mut n = crc32fast::hash(payload);
    let mut expect = [b'0'; 6];
    for slot in expect.iter_mut().rev() {
        *slot = B62[(n % 62) as usize];
        n /= 62;
    }
    if expect == check {
        Verdict::Confirm
    } else {
        Verdict::Weaken
    }
}

/// Khối PEM: thân base64 giải mã được và mở đầu bằng DER SEQUENCE (0x30) hoặc `openssh-key-v1\0` ⇒ khoá thật.
/// Khoá đã mã hoá giữ nguyên độ tin cậy gốc (vẫn nhạy cảm nhưng cần mật khẩu). Thân có `...`/`<...>` ⇒ mẫu tài liệu.
fn pem(v: &[u8], _data: &[u8]) -> Verdict {
    let text = String::from_utf8_lossy(v);
    let body: String = text
        .lines()
        .filter(|l| !l.starts_with("-----") && !l.contains(':'))
        .flat_map(|l| l.trim().chars())
        .collect();
    if body.contains("...") || body.contains('<') || body.len() < 64 {
        return Verdict::Weaken;
    }
    if text.contains("ENCRYPTED") {
        return Verdict::Keep;
    }
    if text.contains("PGP PRIVATE KEY BLOCK") {
        // Armor PGP có dòng checksum `=xxxx`; không giải DER.
        return Verdict::Confirm;
    }
    let cleaned: String = body.chars().take_while(|&c| c != '=').collect();
    let padded = format!("{cleaned}{}", "=".repeat((4 - cleaned.len() % 4) % 4));
    match STANDARD.decode(padded.as_bytes()) {
        Ok(der) if der.first() == Some(&0x30) || der.starts_with(b"openssh-key-v1\0") => {
            Verdict::Confirm
        }
        Ok(_) => Verdict::Keep,
        Err(_) => Verdict::Weaken,
    }
}

fn aws_key_id() -> Option<&'static Regex> {
    static RE: OnceLock<Option<Regex>> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\b(?:A3T[A-Z0-9]|AKIA|ASIA|ABIA|ACCA)[A-Z2-7]{16}\b").ok())
        .as_ref()
}

/// AWS secret key chỉ dùng được khi có key id: có key id trong cùng đoạn ⇒ xác nhận.
fn aws_pair(data: &[u8]) -> Verdict {
    if aws_key_id().is_some_and(|re| re.is_match(data)) {
        Verdict::Confirm
    } else {
        Verdict::Keep
    }
}

/// AccountKey Azure Storage là 64 byte ngẫu nhiên mã hoá base64.
fn azure_key(v: &[u8]) -> Verdict {
    match STANDARD.decode(v) {
        Ok(raw) if raw.len() == 64 => Verdict::Confirm,
        _ => Verdict::Weaken,
    }
}

/// Giá trị giữ chỗ hay gặp trong tài liệu/mẫu cấu hình.
fn placeholder(v: &[u8]) -> bool {
    let lower = v.to_ascii_lowercase();
    let starts = |p: &[u8]| lower.starts_with(p);
    if starts(b"$") || starts(b"{{") || starts(b"<") || starts(b"%") || starts(b"#{") {
        return true;
    }
    if lower.iter().all(|&b| b == b'*' || b == b'x' || b == b'.') {
        return true;
    }
    const WORDS: &[&[u8]] = &[
        b"password",
        b"passwd",
        b"secret",
        b"changeme",
        b"example",
        b"placeholder",
        b"redacted",
        b"your_password",
        b"yourpassword",
        b"your-password",
        b"mypassword",
        b"pass",
        b"pwd",
        b"root",
        b"admin",
        b"test",
        b"user",
    ];
    WORDS.contains(&lower.as_slice())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn github_token(prefix: &str, body30: &str) -> String {
        let mut n = crc32fast::hash(body30.as_bytes());
        let mut check = [b'0'; 6];
        for slot in check.iter_mut().rev() {
            *slot = B62[(n % 62) as usize];
            n /= 62;
        }
        [prefix, "_", body30, &String::from_utf8_lossy(&check)].concat()
    }

    #[test]
    fn github_checksum() {
        let good = github_token("ghp", "NOTREALnotrealNOTREALnotreal00");
        assert_eq!(
            validate("github-pat", &Secret::new(good.as_bytes()), b""),
            Verdict::Confirm
        );
        let bad = ["ghp_", &"NOTREAL0".repeat(4), "1234"].concat();
        assert_eq!(
            validate("github-pat", &Secret::new(bad.as_bytes()), b""),
            Verdict::Weaken
        );
    }

    #[test]
    fn pem_structure() {
        // DER SEQUENCE giả: 0x30 + byte rác, mã hoá base64 lúc chạy.
        let mut der = vec![0x30u8, 0x82, 0x01, 0x00];
        der.extend((0..120u8).map(|i| i.wrapping_mul(37)));
        let body = STANDARD.encode(&der);
        let header = ["-----BEGIN ", "RSA PRIVATE KEY-----"].concat();
        let footer = ["-----END ", "RSA PRIVATE KEY-----"].concat();
        let key = format!("{header}\n{body}\n{footer}");
        assert_eq!(
            validate("private-key", &Secret::new(key.as_bytes()), b""),
            Verdict::Confirm
        );
        let doc = format!("{header}\nMIIE...\n{footer}");
        assert_eq!(
            validate("private-key", &Secret::new(doc.as_bytes()), b""),
            Verdict::Weaken
        );
    }

    #[test]
    fn aws_pair_and_azure() {
        let s = Secret::new(&[b'a'; 40]);
        let id = ["AKIA", "NOTREAL234567ABC"].concat();
        assert_eq!(
            validate("tsuguard-aws-secret-key", &s, id.as_bytes()),
            Verdict::Confirm
        );
        assert_eq!(
            validate("tsuguard-aws-secret-key", &s, b"nothing"),
            Verdict::Keep
        );
        let key = STANDARD.encode([7u8; 64]);
        assert_eq!(
            validate(
                "tsuguard-azure-storage-key",
                &Secret::new(key.as_bytes()),
                b""
            ),
            Verdict::Confirm
        );
    }

    #[test]
    fn placeholders_rejected() {
        for p in ["${PASS}", "<password>", "********", "changeme", "Password"] {
            assert_eq!(
                validate("tsuguard-db-uri-password", &Secret::new(p.as_bytes()), b""),
                Verdict::Reject,
                "{p}"
            );
        }
        assert_eq!(
            validate(
                "tsuguard-db-uri-password",
                &Secret::new(b"q8Zr2LmN0tReAl"),
                b""
            ),
            Verdict::Keep
        );
    }
}
