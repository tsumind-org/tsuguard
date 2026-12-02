//! Giá trị bí mật trong bộ nhớ, bản che và vân tay HMAC-SHA256.
//!
//! Nguyên tắc (PLAN mục 2.2, THREAT_MODEL): giá trị gốc chỉ sống trong [`Secret`], bị xoá (`zeroize`) khi drop, không có
//! `Display`/`Serialize`, `Debug` chỉ in độ dài. Ra ngoài tiến trình chỉ có [`Masked`] (tiền tố công khai + độ dài)
//! và [`Fingerprint`] (HMAC với khoá cục bộ: không đảo ngược được kể cả với secret entropy thấp, khi khoá không lộ).

use std::fmt;
use std::io::{self, Read, Write};
use std::path::Path;

use hmac::{Hmac, KeyInit, Mac};
use serde::Serialize;
use sha2::Sha256;
use zeroize::{Zeroize, Zeroizing};

/// Giá trị bí mật. Không `Clone`, không `Display`, không `Serialize`.
pub struct Secret(Zeroizing<Vec<u8>>);

impl Secret {
    pub fn new(bytes: &[u8]) -> Self {
        Self(Zeroizing::new(bytes.to_vec()))
    }

    /// Truy cập giá trị gốc: chỉ dùng để tính vân tay/kiểm hình thức, không bao giờ để in hay ghi.
    pub fn expose(&self) -> &[u8] {
        &self.0
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Secret([đã che; {} byte])", self.0.len())
    }
}

/// Tiền tố công khai theo tài liệu nhà cung cấp: in ra không làm lộ phần bí mật. Dài trước, ngắn sau.
const PUBLIC_PREFIXES: &[&str] = &[
    "sk-ant-api03-",
    "sk-ant-admin01-",
    "github_pat_",
    "sk-proj-",
    "sk-svcacct-",
    "sk_live_",
    "sk_test_",
    "rk_live_",
    "rk_test_",
    "dop_v1_",
    "doo_v1_",
    "glpat-",
    "glptt-",
    "gldt-",
    "shpat_",
    "shpss_",
    "shpca_",
    "xoxb-",
    "xoxp-",
    "xoxa-",
    "xoxe-",
    "xapp-",
    "pypi-",
    "ghp_",
    "gho_",
    "ghu_",
    "ghs_",
    "ghr_",
    "npm_",
    "AKIA",
    "ASIA",
    "AIza",
    "hf_",
    "SG.",
];

/// Bản che: an toàn để in, ghi log, thông báo nổi, lưu SQLite.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Masked {
    /// Tiền tố công khai (vd. `ghp_`), rỗng nếu không có.
    pub prefix: String,
    /// Độ dài secret (byte).
    pub len: usize,
}

impl Masked {
    pub fn of(secret: &Secret) -> Self {
        let bytes = secret.expose();
        let prefix = PUBLIC_PREFIXES
            .iter()
            .find(|p| bytes.starts_with(p.as_bytes()))
            // Không bao giờ để tiền tố chiếm quá nửa giá trị.
            .filter(|p| p.len() * 2 <= bytes.len())
            .map(|p| (*p).to_owned())
            .unwrap_or_default();
        Self {
            prefix,
            len: bytes.len(),
        }
    }
}

impl fmt::Display for Masked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}…[{}]", self.prefix, self.len)
    }
}

/// Vân tay: 128 bit đầu của HMAC-SHA256(khoá cục bộ, secret), hex. Chỉ khớp trên máy có cùng khoá.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(transparent)]
pub struct Fingerprint(String);

impl Fingerprint {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// 12 ký tự đầu, đủ để người đọc đối chiếu.
    pub fn short(&self) -> &str {
        self.0.get(..12).unwrap_or(&self.0)
    }

    /// Nhận vân tay người dùng gõ (`TSUGUARD_ALLOW`, cấu hình): đúng 32 ký tự hex.
    pub fn parse(text: &str) -> Option<Self> {
        let t = text.trim().to_ascii_lowercase();
        (t.len() == 32 && t.bytes().all(|b| b.is_ascii_hexdigit())).then_some(Self(t))
    }
}

impl fmt::Display for Fingerprint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

const KEY_LEN: usize = 32;

/// Khoá HMAC cục bộ. P1: tệp quyền 600 trong `$TSUGUARD_HOME`; P3 chuyển sang kho khoá hệ điều hành.
pub struct FingerprintKey(Zeroizing<[u8; KEY_LEN]>);

impl fmt::Debug for FingerprintKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FingerprintKey([đã che])")
    }
}

impl FingerprintKey {
    /// Khoá cố định cho test. Không dùng ở mã sản phẩm.
    pub fn from_bytes(bytes: [u8; KEY_LEN]) -> Self {
        Self(Zeroizing::new(bytes))
    }

    /// Đọc khoá; chưa có thì sinh ngẫu nhiên và ghi với quyền 600 (thư mục 700). Quyền rộng hơn thì siết lại.
    pub fn load_or_create(path: &Path) -> io::Result<Self> {
        if let Some(dir) = path.parent() {
            create_private_dir(dir)?;
        }
        match std::fs::OpenOptions::new().read(true).open(path) {
            Ok(mut file) => {
                tighten(path)?;
                let mut buf = Zeroizing::new(Vec::with_capacity(KEY_LEN + 1));
                Read::by_ref(&mut file)
                    .take(KEY_LEN as u64 + 1)
                    .read_to_end(&mut buf)?;
                let bytes: [u8; KEY_LEN] = buf.as_slice().try_into().map_err(|_| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!(
                            "tệp khoá vân tay {} hỏng (phải đúng {KEY_LEN} byte)",
                            path.display()
                        ),
                    )
                })?;
                Ok(Self(Zeroizing::new(bytes)))
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => Self::create(path),
            Err(e) => Err(e),
        }
    }

    fn create(path: &Path) -> io::Result<Self> {
        let mut bytes = [0u8; KEY_LEN];
        getrandom::fill(&mut bytes).map_err(|e| io::Error::other(e.to_string()))?;
        let key = Self(Zeroizing::new(bytes));
        bytes.zeroize();
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        match options.open(path) {
            Ok(mut file) => {
                file.write_all(key.0.as_slice())?;
                file.sync_all()?;
                Ok(key)
            }
            // Tiến trình khác vừa tạo: dùng khoá của nó.
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Self::load_or_create(path),
            Err(e) => Err(e),
        }
    }

    pub fn fingerprint(&self, secret: &Secret) -> Fingerprint {
        // HMAC nhận khoá mọi độ dài: không thể lỗi với khoá 32 byte.
        let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(self.0.as_slice()) else {
            return Fingerprint(String::new());
        };
        mac.update(secret.expose());
        let out = mac.finalize().into_bytes();
        Fingerprint(out.iter().take(16).map(|b| format!("{b:02x}")).collect())
    }
}

fn create_private_dir(dir: &Path) -> io::Result<()> {
    if dir.as_os_str().is_empty() || dir.is_dir() {
        return Ok(());
    }
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(dir)
}

#[cfg(unix)]
fn tighten(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mode = std::fs::metadata(path)?.permissions().mode();
    if mode & 0o077 != 0 {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

#[cfg(not(unix))]
fn tighten(_path: &Path) -> io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_never_shows_value() {
        let s = Secret::new(b"value-NOT-REAL-123456");
        let shown = format!("{s:?}");
        assert!(!shown.contains("NOT-REAL"));
        assert!(shown.contains("21"));
    }

    #[test]
    fn mask_keeps_only_public_prefix_and_length() {
        let fake = ["ghp", "_", &"x".repeat(36)].concat();
        assert_eq!(
            Masked::of(&Secret::new(fake.as_bytes())).to_string(),
            "ghp_…[40]"
        );
        let m = Masked::of(&Secret::new(b"hunter2-NOT-REAL"));
        assert_eq!(m.to_string(), "…[16]");
        // Tiền tố không được chiếm quá nửa.
        assert_eq!(Masked::of(&Secret::new(b"AKIAab")).prefix, "");
    }

    #[test]
    fn fingerprint_is_keyed_and_stable() {
        let a = FingerprintKey::from_bytes([1; 32]);
        let b = FingerprintKey::from_bytes([2; 32]);
        let s = Secret::new(b"value-NOT-REAL");
        assert_eq!(a.fingerprint(&s), a.fingerprint(&s));
        assert_ne!(a.fingerprint(&s), b.fingerprint(&s));
        assert_eq!(a.fingerprint(&s).as_str().len(), 32);
        assert!(Fingerprint::parse(a.fingerprint(&s).as_str()).is_some());
        assert!(Fingerprint::parse("xyz").is_none());
    }

    #[cfg(unix)]
    #[test]
    fn key_file_created_private_and_reloaded() -> io::Result<()> {
        use std::os::unix::fs::PermissionsExt;
        let mode = |p: &Path| std::fs::metadata(p).map(|m| m.permissions().mode() & 0o777);
        let dir = std::env::temp_dir().join(format!("tsuguard-key-{}", std::process::id()));
        let sub = dir.join("sub");
        let path = sub.join("fingerprint.key");
        let k1 = FingerprintKey::load_or_create(&path)?;
        assert_eq!(mode(&path)?, 0o600);
        assert_eq!(mode(&sub)?, 0o700);
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644))?;
        let k2 = FingerprintKey::load_or_create(&path)?;
        assert_eq!(mode(&path)?, 0o600);
        let s = Secret::new(b"x-NOT-REAL");
        assert_eq!(k1.fingerprint(&s), k2.fingerprint(&s));
        std::fs::write(&path, b"short")?;
        assert!(FingerprintKey::load_or_create(&path).is_err());
        std::fs::remove_dir_all(&dir)
    }
}
