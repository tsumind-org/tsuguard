//! Phase PD (a) - bí mật bị chép KHÔNG mã hoá ra ổ ngoài hoặc vào bản nén (`SECURITY_BASELINE.md` 12.2,
//! `DISK_AND_WSL_SAFETY.md` mục 2.5, phiếu WR1-GUARD).
//!
//! - **Ổ ngoài** = ổ rời Linux (vfat/exfat/ntfs... dưới `/media`, `/run/media`, `/mnt`) hoặc ổ Windows gắn vào WSL
//!   (`/mnt/<chữ>`) KHÔNG phải ổ hệ thống (ổ có `Windows/System32`). Lấy từ `/proc/self/mounts`, không cần quyền.
//! - Chỉ đọc TÊN tệp, vài KiB đầu (nhận diện khoá/định dạng) và MỤC LỤC tệp nén - không đọc/giữ nội dung bí mật.
//! - Dùng ở S7 (`audit`, duyệt ổ ngoài) và S4 (theo dõi ổ ngoài khi chép từ WSL/Linux; chép bằng Explorer không sinh
//!   sự kiện inotify ⇒ S7 định kỳ bắt).

use std::io::Read;
use std::path::{Path, PathBuf};

use tsuguard_core::archive::{self, Format};
use tsuguard_core::ioc::Severity;

use crate::audit::{AuditItem, AuditKind};

/// Đọc trước để nhận diện định dạng/khoá.
const HEAD_BYTES: u64 = 4096;
/// Trần duyệt một ổ ngoài.
const MAX_DEPTH: usize = 8;
const MAX_ENTRIES: usize = 200_000;
/// Tệp nén lớn hơn mức này chỉ đọc mục lục ZIP (ở cuối tệp); tar phải đọc tuần tự nên bỏ qua.
const MAX_TAR_BYTES: u64 = 4 * 1024 * 1024 * 1024;
const SKIP_DIRS: &[&str] = &[
    "System Volume Information",
    "$RECYCLE.BIN",
    ".Trash-1000",
    ".Spotlight-V100",
    "node_modules",
    ".git",
    "target",
];
const REMOVABLE_FS: &[&str] = &[
    "vfat", "exfat", "msdos", "ntfs", "ntfs3", "fuseblk", "hfsplus", "udf", "iso9660",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mount {
    pub path: PathBuf,
    pub fstype: String,
}

/// Bỏ mã thoát bát phân của `/proc/mounts` (`\040` = khoảng trắng).
fn unescape(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\'
            && let Some(oct) = b.get(i + 1..i + 4)
            && oct.iter().all(|c| (b'0'..=b'7').contains(c))
        {
            out.push(
                oct.iter()
                    .fold(0u8, |v, c| v.wrapping_mul(8).wrapping_add(c - b'0')),
            );
            i += 4;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Ổ Windows gắn vào WSL: `/mnt/<một chữ cái>` kiểu drvfs (9p `aname=drvfs`, hoặc `drvfs`).
fn wsl_drive(point: &str, fstype: &str, opts: &str) -> bool {
    let letter = point
        .strip_prefix("/mnt/")
        .is_some_and(|l| l.len() == 1 && l.bytes().all(|b| b.is_ascii_alphabetic()));
    letter && (fstype == "drvfs" || (fstype == "9p" && opts.contains("drvfs")))
}

/// Ổ ngoài từ nội dung `/proc/self/mounts`. `is_system` quyết ổ Windows nào là ổ hệ thống (tách ra để test).
pub fn external_mounts(text: &str, is_system: impl Fn(&Path) -> bool) -> Vec<Mount> {
    let mut out = Vec::new();
    for line in text.lines() {
        let f: Vec<&str> = line.split(' ').collect();
        let [_, point, fstype, opts, ..] = f.as_slice() else {
            continue;
        };
        let point = unescape(point);
        let removable = REMOVABLE_FS.contains(fstype)
            && ["/media/", "/run/media/", "/mnt/"]
                .iter()
                .any(|p| point.starts_with(p));
        let drive = wsl_drive(&point, fstype, opts) && !is_system(Path::new(&point));
        if removable || drive {
            out.push(Mount {
                path: PathBuf::from(point),
                fstype: (*fstype).to_owned(),
            });
        }
    }
    out.sort_by(|a, b| a.path.cmp(&b.path));
    out.dedup_by(|a, b| a.path == b.path);
    out
}

/// Ổ ngoài của máy này.
pub fn current_mounts() -> Vec<Mount> {
    let text = std::fs::read_to_string("/proc/self/mounts").unwrap_or_default();
    external_mounts(&text, |p| p.join("Windows/System32").is_dir())
}

/// Tên mục (trong tệp nén) trông như bí mật. Chỉ theo tên - không có nội dung để xét.
pub fn secret_name(path_in_archive: &str) -> Option<&'static str> {
    let lower = path_in_archive.to_lowercase();
    let name = lower.rsplit(['/', '\\']).next().unwrap_or(&lower);
    if crate::audit::is_env_file(name) {
        return Some("tệp .env");
    }
    if name == "debug.keystore" {
        return None;
    }
    if matches!(
        name,
        "id_rsa" | "id_ecdsa" | "id_ed25519" | "id_dsa" | "id_ecdsa_sk" | "id_ed25519_sk"
    ) {
        return Some("khoá SSH riêng");
    }
    if name == "updater.key" || name.ends_with(".key.txt") {
        return Some("khoá ký updater");
    }
    if matches!(name, "secring.gpg" | "secring.kbx" | "private-keys-v1.d")
        || lower.contains(".gnupg/private-keys-v1.d/")
    {
        return Some("khoá GPG riêng");
    }
    if matches!(name, ".git-credentials" | ".netrc" | ".pgpass")
        || lower.ends_with(".aws/credentials")
    {
        return Some("tệp thông tin xác thực");
    }
    let ext = name.rsplit_once('.').map(|(_, e)| e).unwrap_or("");
    match ext {
        "jks" | "keystore" => Some("kho khoá Java/Android"),
        "p12" | "pfx" => Some("chứng thư + khoá riêng PKCS#12"),
        "key" => Some("tệp khoá (.key)"),
        _ => None,
    }
}

fn head(path: &Path) -> Vec<u8> {
    let mut buf = Vec::new();
    if let Ok(f) = std::fs::File::open(path) {
        let _ = f.take(HEAD_BYTES).read_to_end(&mut buf);
    }
    buf
}

/// Mục bí mật KHÔNG mã hoá trong tệp nén (ZIP/tar); `Ok(None)` = không phải tệp nén đọc được mục lục.
fn archive_secrets(
    path: &Path,
    lower: &str,
    head: &[u8],
) -> Result<Option<(Format, Vec<String>)>, String> {
    let Some(format) = archive::detect(lower, head) else {
        return Ok(None);
    };
    let entries = match format {
        Format::Zip => {
            let mut f = std::fs::File::open(path).map_err(|e| e.to_string())?;
            archive::list_zip(&mut f)?
        }
        Format::Tar => {
            let len = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
            if len > MAX_TAR_BYTES {
                return Ok(Some((Format::Opaque, Vec::new())));
            }
            let f = std::fs::File::open(path).map_err(|e| e.to_string())?;
            archive::list_tar(std::io::BufReader::new(f))?
        }
        Format::Opaque | Format::Encrypted => return Ok(Some((format, Vec::new()))),
    };
    let mut hits: Vec<String> = entries
        .iter()
        .filter(|e| !e.encrypted)
        .filter_map(|e| secret_name(&e.name).map(|k| format!("{} ({k})", e.name)))
        .collect();
    hits.sort();
    hits.dedup();
    Ok(Some((format, hits)))
}

fn item(severity: Severity, subject: &Path, detail: String) -> AuditItem {
    AuditItem {
        kind: AuditKind::UnencryptedCopy,
        severity,
        subject: subject.display().to_string(),
        detail,
        suggestion: Some(
            "Mã hoá trước khi chép ra ngoài: `age -p -o <tệp>.age <tệp>` (hoặc 7z/zip có mật khẩu AES), rồi xoá bản rõ".into(),
        ),
    }
}

/// Xét một tệp. `external` = nằm trên ổ ngoài. Tệp bí mật chỉ báo khi ở ổ ngoài; tệp nén chứa bí mật không mã hoá
/// báo ở mọi nơi (cao trên ổ ngoài, trung bình trong máy).
pub fn check_file(path: &Path, external: bool) -> Result<Option<AuditItem>, String> {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if !candidate(&name) {
        return Ok(None);
    }
    // Chỉ có trên đám mây: tên tệp vẫn xét được (khoá/.env trên ổ ngoài) nhưng KHÔNG mở - mở là tải về qua mạng.
    let cloud = tsuguard_core::cloud::path_is_cloud_only(path);
    let h = if cloud { Vec::new() } else { head(path) };
    if external {
        let key = crate::audit::signing_key_kind(&name, path)
            .filter(|_| !crate::audit::is_test_fixture(path));
        let kind = key
            .or_else(|| crate::audit::is_env_file(&name).then_some("tệp .env"))
            .or_else(|| password_name(&name).then_some("tệp mật khẩu (theo tên)"));
        if let Some(what) = kind {
            return Ok(Some(item(
                Severity::High,
                path,
                format!(
                    "{what} nằm KHÔNG mã hoá trên ổ ngoài/ổ rời (exFAT/FAT32/NTFS không giữ quyền 600, dễ mất/bị chép) - coi như có nguy cơ lộ"
                ),
            )));
        }
    }
    if cloud {
        return Ok(None);
    }
    let Some((format, hits)) = archive_secrets(path, &name, &h)? else {
        return Ok(None);
    };
    Ok(match format {
        Format::Encrypted => None,
        Format::Opaque if external && backup_like(&name) => Some(item(
            Severity::Low,
            path,
            "Bản nén KHÔNG mã hoá trên ổ ngoài, Tsu Guard không đọc được mục lục (gz/zst/xz/7z/rar) - nếu có bí mật bên trong hãy mã hoá".into(),
        )),
        Format::Opaque => None,
        _ if hits.is_empty() => None,
        _ => {
            let n = hits.len();
            let shown: Vec<&str> = hits.iter().take(5).map(String::as_str).collect();
            let more = if n > 5 { format!(" và {} mục khác", n - 5) } else { String::new() };
            Some(item(
                if external { Severity::High } else { Severity::Medium },
                path,
                format!(
                    "Bản nén KHÔNG mã hoá chứa {n} mục bí mật{}: {}{more}",
                    if external { " trên ổ ngoài" } else { "" },
                    shown.join(", ")
                ),
            ))
        }
    })
}

/// Duyệt các ổ ngoài (S7).
pub fn scan_mounts(
    mounts: &[Mount],
    items: &mut Vec<AuditItem>,
    errors: &mut Vec<String>,
    cloud_only: &mut Vec<String>,
) {
    for m in mounts {
        let mut seen = 0usize;
        let mut walker = walkdir::WalkDir::new(&m.path)
            .max_depth(MAX_DEPTH)
            .follow_links(false)
            .into_iter();
        while let Some(entry) = walker.next() {
            let Ok(entry) = entry else { continue };
            seen += 1;
            if seen > MAX_ENTRIES {
                errors.push(format!(
                    "dừng duyệt ổ ngoài {} sau {MAX_ENTRIES} mục (giới hạn)",
                    m.path.display()
                ));
                break;
            }
            if entry.depth() > 0
                && entry
                    .metadata()
                    .is_ok_and(|m| tsuguard_core::cloud::is_cloud_only(&m))
            {
                cloud_only.push(entry.path().display().to_string());
                if entry.file_type().is_dir() {
                    walker.skip_current_dir();
                }
                continue;
            }
            if entry.file_type().is_dir() {
                if entry.depth() > 0 && SKIP_DIRS.iter().any(|s| entry.file_name() == *s) {
                    walker.skip_current_dir();
                }
                continue;
            }
            if !entry.file_type().is_file() {
                continue;
            }
            match check_file(entry.path(), true) {
                Ok(Some(i)) => items.push(i),
                Ok(None) => {}
                Err(e) => errors.push(format!("{}: {e}", entry.path().display())),
            }
        }
    }
}

const ARCHIVE_EXT: &[&str] = &[
    ".zip", ".tar", ".tar.gz", ".tgz", ".tar.zst", ".tzst", ".tar.xz", ".txz", ".tar.bz2", ".tbz2",
    ".7z", ".rar",
];
/// Đuôi khoá mơ hồ mà `audit::signing_key_kind` sẽ xét thêm nội dung.
const KEY_EXT: &[&str] = &[
    ".jks",
    ".keystore",
    ".p12",
    ".pfx",
    ".snk",
    ".key",
    ".pem",
    ".asc",
    ".gpg",
    ".sec",
    ".minisign",
    ".key.txt",
];

/// Tệp văn bản đặt tên như mật khẩu (`mat-khau-kho-khoa.txt`, `password.txt`) - thường nằm cạnh kho khoá, làm kho khoá
/// mất tác dụng bảo vệ. Chỉ theo tên, chỉ xét trên ổ ngoài.
fn password_name(lower: &str) -> bool {
    // Không xét `.md`: ghi chú/bài học có chữ "mat-khau" trong slug rất nhiều (đo thật 02/12/2026).
    let text = lower.ends_with(".txt") || !lower.contains('.');
    text && lower.chars().count() <= 48
        && [
            "password",
            "passwd",
            "mat-khau",
            "matkhau",
            "mat_khau",
            "mật-khẩu",
            "mật khẩu",
        ]
        .iter()
        .any(|w| lower.contains(w))
}

/// Tên đáng mở để xét (tránh đọc mọi tệp trên ổ ngoài - 9p/USB chậm).
fn candidate(lower: &str) -> bool {
    crate::audit::is_env_file(lower)
        || password_name(lower)
        || lower.starts_with("id_")
        || ARCHIVE_EXT
            .iter()
            .chain(KEY_EXT)
            .any(|e| lower.ends_with(e))
}

/// Bản nén không đọc được mục lục chỉ đáng báo khi trông như bản SAO LƯU (tar nén - cách sao lưu WSL/dự án - hoặc
/// 7z/rar có tên gợi ý sao lưu/khoá); tài liệu `.rar` thường ngày thì không (quá nhiễu).
fn backup_like(lower: &str) -> bool {
    lower.contains(".tar.")
        || [".tgz", ".tzst", ".txz", ".tbz2"]
            .iter()
            .any(|e| lower.ends_with(e))
        || [
            "backup", "sao-luu", "saoluu", "sao_luu", "secret", "bi-mat", "khoa", "key", "wsl",
            "home",
        ]
        .iter()
        .any(|w| lower.contains(w))
}

/// Tên tệp (chữ thường) là tệp nén ZIP/tar - để S7 chỉ mở tệp có khả năng (không đọc mọi tệp trong `~`).
pub fn archive_name(lower: &str) -> bool {
    lower.ends_with(".zip") || lower.ends_with(".tar")
}

/// S4: đường dẫn nằm trên ổ ngoài nào (nếu có).
pub fn on_mount<'a>(mounts: &'a [Mount], path: &Path) -> Option<&'a Mount> {
    mounts.iter().find(|m| path.starts_with(&m.path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_mounts() {
        let text = "\
C:\\134 /mnt/c 9p rw,relatime,aname=drvfs;path=C:\\;uid=1000 0 0
E:\\134 /mnt/e 9p rw,relatime,aname=drvfs;path=E:\\;uid=1000 0 0
/dev/sdb1 /media/me/USB\\040KEY exfat rw 0 0
/dev/sdc /mnt/wslg/distro ext4 ro 0 0
tmpfs /mnt/wsl tmpfs rw 0 0
/dev/sdd1 /home/me/ntfs ntfs3 rw 0 0
none /mnt/x tmpfs rw 0 0
";
        let m = external_mounts(text, |p| p == Path::new("/mnt/c"));
        let paths: Vec<&Path> = m.iter().map(|m| m.path.as_path()).collect();
        assert_eq!(
            paths,
            vec![Path::new("/media/me/USB KEY"), Path::new("/mnt/e")]
        );
        assert_eq!(unescape("a\\040b\\134"), "a b\\");
    }

    #[test]
    fn secret_names_in_archives() {
        assert_eq!(secret_name("proj/.env.production"), Some("tệp .env"));
        assert_eq!(secret_name("proj/.env.example"), None);
        assert!(secret_name("android/app/release.jks").is_some());
        assert!(secret_name("home/u/.ssh/id_ed25519").is_some());
        assert!(secret_name("src-tauri/updater.key").is_some());
        assert_eq!(secret_name("android/debug.keystore"), None);
        assert_eq!(secret_name("README.md"), None);
        assert!(password_name("mat-khau-kho-khoa.txt") && password_name("password"));
        assert!(!password_name("doi-mat-khau.png") && !password_name("notes.txt"));
        assert!(!password_name(
            "les-20261120-postgres-rieng-khi-khong-biet-mat-khau.md"
        ));
    }
}
