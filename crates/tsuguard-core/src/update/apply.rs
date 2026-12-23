//! Cập nhật một chạm (`APP_INTEGRITY.md` 2.7, Phase DP-0003): tải mô tả gói + chữ ký ⇒ kiểm (khoá phát hành ghim,
//! đúng `latest`, MỚI HƠN bản đang chạy) ⇒ tải bộ cài có tiến trình + huỷ được ⇒ đúng cỡ + SHA-256 đã ký ⇒ chỉ khi đó mới
//! trả đường dẫn bộ cài cho bước cài ngầm. Thuần: mạng qua [`Fetch`], không tự chạy gì - CLI (`update_cmd.rs`) nối mạng
//! thật (E2, ADR-0013) và chạy bộ cài `/S`.
//!
//! Thứ tự kiểm: chữ ký + phiên bản nằm trong mô tả gói đã ký nên được kiểm TRƯỚC khi tải gói (không tải thứ chưa
//! được ký cho phép); SHA-256 + cỡ của gói kiểm khi tải xong. Cả ba phải đạt trước khi có bất cứ thứ gì được chạy.
//! Sai bước nào ⇒ dừng, xoá thư mục tải của lần này (không sót tệp tạm), bản đang chạy không bị chạm tới.

use super::keys::PinnedKey;
use super::release::{self, FileCheck, ReleaseRejected, VerifiedRelease};
use super::version::AppVersion;
use std::io::{Read, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

/// Đường mạng (E2) do bên gọi cấp: CLI dùng HTTP thật, test dùng bộ nhớ.
pub trait Fetch {
    /// Tải trọn một tệp nhỏ, tối đa `cap` byte.
    fn bytes(&mut self, url: &str, cap: u64) -> Result<Vec<u8>, String>;
    /// Mở luồng tải tệp lớn.
    fn stream(&mut self, url: &str) -> Result<Box<dyn Read + '_>, String>;
}

/// Một lần cập nhật.
pub struct Plan<'a> {
    /// Khoá ký gói phát hành ghim (`keys::RELEASE`; test dùng khoá thử).
    pub keys: &'a [PinnedKey],
    /// `latest` của bản kê chung đã kiểm.
    pub latest: AppVersion,
    /// Bản đang chạy.
    pub current: AppVersion,
    /// `https://github.com/.../releases/download/v<latest>` (không có `/` cuối).
    pub base: String,
    /// Thư mục tải gốc trong bộ đệm (`cache_dir()/update`); lần này dùng `<root>/<latest>`.
    pub root: PathBuf,
}

/// Mốc tiến trình cho giao diện.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Đang tải + kiểm mô tả gói.
    Verifying,
    /// Đã tải `done` / `total` byte.
    Downloading { done: u64, total: u64 },
    /// Gói đã đạt cả ba lớp kiểm.
    Verified,
}

/// Loại lỗi - giao diện hiện một câu theo loại (APP_INTEGRITY 2.7 bước 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    Network,
    /// Chữ ký sai / không phải gói của Tsu Guard / sai nền tảng.
    Signature,
    /// Gói không mới hơn bản đang chạy hoặc lệch bản kê.
    Version,
    /// Cỡ/SHA-256 tệp tải về khác bản đã ký.
    Integrity,
    /// Ghi đĩa lỗi (hết chỗ, tệp bị khoá).
    Disk,
    Cancelled,
}

impl ErrorKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Network => "network",
            Self::Signature => "signature",
            Self::Version => "version",
            Self::Integrity => "integrity",
            Self::Disk => "disk",
            Self::Cancelled => "cancelled",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplyError {
    pub kind: ErrorKind,
    pub detail: String,
}

impl ApplyError {
    fn new(kind: ErrorKind, detail: impl Into<String>) -> Self {
        Self {
            kind,
            detail: detail.into(),
        }
    }
}

impl std::fmt::Display for ApplyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.detail)
    }
}

fn rejected(e: ReleaseRejected) -> ApplyError {
    let kind = match e {
        ReleaseRejected::NotNewer | ReleaseRejected::VersionMismatch => ErrorKind::Version,
        _ => ErrorKind::Signature,
    };
    ApplyError::new(kind, e.to_string())
}

/// Bộ cài đã tải + kiểm đủ.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ready {
    pub installer: PathBuf,
    pub release: VerifiedRelease,
}

/// Dọn mọi lần tải cũ trong `root` (bộ cài đã chạy xong, `.part` của lần bị giết giữa chừng). Lỗi bỏ qua.
pub fn clean_root(root: &Path) {
    if let Ok(entries) = std::fs::read_dir(root) {
        for e in entries.flatten() {
            let p = e.path();
            let _ = if p.is_dir() {
                std::fs::remove_dir_all(&p)
            } else {
                std::fs::remove_file(&p)
            };
        }
    }
}

/// Chạy luồng tải + kiểm. `cancel` được xem giữa mọi khúc tải; `progress` nhận từng mốc.
pub fn apply(
    plan: &Plan<'_>,
    fetch: &mut dyn Fetch,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(Step),
) -> Result<Ready, ApplyError> {
    clean_root(&plan.root);
    let dir = plan.root.join(plan.latest.to_string());
    let result = run(plan, fetch, cancel, progress, &dir);
    if result.is_err() {
        let _ = std::fs::remove_dir_all(&dir);
    }
    result
}

fn check_cancel(cancel: &AtomicBool) -> Result<(), ApplyError> {
    if cancel.load(Ordering::SeqCst) {
        Err(ApplyError::new(ErrorKind::Cancelled, "đã huỷ"))
    } else {
        Ok(())
    }
}

fn run(
    plan: &Plan<'_>,
    fetch: &mut dyn Fetch,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(Step),
    dir: &Path,
) -> Result<Ready, ApplyError> {
    progress(Step::Verifying);
    let net = |e: String| ApplyError::new(ErrorKind::Network, e);
    let descriptor = format!("{}/{}", plan.base, release::descriptor_name(plan.latest));
    let rel = fetch
        .bytes(&descriptor, release::MAX_RELEASE_JSON_BYTES as u64)
        .map_err(net)?;
    check_cancel(cancel)?;
    let sig = fetch
        .bytes(
            &format!("{descriptor}.sig"),
            super::jws::MAX_SIGNATURE_BYTES as u64,
        )
        .map_err(net)?;
    check_cancel(cancel)?;
    let verified =
        release::verify(&rel, &sig, plan.keys, plan.latest, plan.current).map_err(rejected)?;

    // `root` do bên gọi tạo riêng tư (700/ACL người dùng) ⇒ thư mục con được che theo.
    std::fs::create_dir_all(dir)
        .map_err(|e| ApplyError::new(ErrorKind::Disk, format!("tạo {}: {e}", dir.display())))?;
    let target = dir.join(&verified.installer.name);
    let part = target.with_extension("part");
    let total = verified.installer.size;
    {
        let mut reader = fetch
            .stream(&format!("{}/{}", plan.base, verified.installer.name))
            .map_err(net)?;
        let disk = |e: std::io::Error| {
            ApplyError::new(ErrorKind::Disk, format!("ghi {}: {e}", part.display()))
        };
        let mut out = std::fs::File::create(&part).map_err(disk)?;
        let mut check = FileCheck::new(&verified.installer);
        let mut buf = vec![0u8; 64 * 1024];
        let mut done = 0u64;
        progress(Step::Downloading { done, total });
        loop {
            check_cancel(cancel)?;
            let n = reader
                .read(&mut buf)
                .map_err(|e| ApplyError::new(ErrorKind::Network, format!("tải bộ cài: {e}")))?;
            if n == 0 {
                break;
            }
            let chunk = buf.get(..n).unwrap_or_default();
            check
                .update(chunk)
                .map_err(|e| ApplyError::new(ErrorKind::Integrity, e))?;
            out.write_all(chunk).map_err(disk)?;
            done = done.saturating_add(n as u64);
            progress(Step::Downloading { done, total });
        }
        out.sync_all().map_err(disk)?;
        check
            .finish()
            .map_err(|e| ApplyError::new(ErrorKind::Integrity, e))?;
    }
    check_cancel(cancel)?;
    std::fs::rename(&part, &target).map_err(|e| ApplyError::new(ErrorKind::Disk, e.to_string()))?;
    progress(Step::Verified);
    Ok(Ready {
        installer: target,
        release: verified,
    })
}

/// Kiểm lại bộ cài ngay trước khi chạy (tiến trình chạy bộ cài khác tiến trình đã tải): đúng cỡ + SHA-256 đã ký.
pub fn recheck(installer: &Path, expected: &release::ReleaseFile) -> Result<(), String> {
    let mut f =
        std::fs::File::open(installer).map_err(|e| format!("mở {}: {e}", installer.display()))?;
    let mut check = FileCheck::new(expected);
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        check.update(buf.get(..n).unwrap_or_default())?;
    }
    check.finish()
}

#[cfg(test)]
mod tests {
    //! Năm ca bắt buộc của `APP_INTEGRITY.md` 2.7 (a)-(e) với khoá ký THỬ (`jws::test_support`, không phải khoá phát
    //! hành). Phần "cài ngầm + mở lại" của (a) ở `tsuguard-cli` (`update_cmd::tests`).
    use super::*;
    use crate::update::jws::test_support::{keys, sign, sign_ok};
    use sha2::{Digest, Sha256};
    use std::collections::HashMap;
    use std::sync::atomic::AtomicUsize;

    // GHLINK-MAY: gốc tải gói cập nhật dùng trong test (E2)
    const BASE: &str = "https://github.com/tsumind-org/tsuguard/releases/download/v26.12.0201";
    const NAME: &str = "tsuguard_26.12.0201_windows-x64-setup.exe";
    const DESCRIPTOR: &str = "tsuguard_26.12.0201_update-windows-x64.json";

    fn ver(s: &str) -> AppVersion {
        AppVersion::from_manifest(s).unwrap_or_else(|| panic!("phiên bản {s}"))
    }

    fn tmp() -> PathBuf {
        static N: AtomicUsize = AtomicUsize::new(0);
        let p = std::env::temp_dir().join(format!(
            "tsuguard-apply-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = std::fs::remove_dir_all(&p);
        p
    }

    /// Bộ cài giả 200 KiB (nhiều khúc ⇒ có tiến trình + điểm huỷ giữa chừng).
    fn installer() -> Vec<u8> {
        (0..200 * 1024u32).map(|i| (i % 251) as u8).collect()
    }

    fn hex(data: &[u8]) -> String {
        Sha256::digest(data)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    struct Mem {
        files: HashMap<String, Vec<u8>>,
        streams: usize,
    }

    impl Fetch for Mem {
        fn bytes(&mut self, url: &str, cap: u64) -> Result<Vec<u8>, String> {
            let b = self.files.get(url).cloned().ok_or(format!("404 {url}"))?;
            if b.len() as u64 > cap {
                return Err("quá lớn".into());
            }
            Ok(b)
        }
        fn stream(&mut self, url: &str) -> Result<Box<dyn Read + '_>, String> {
            self.streams += 1;
            let b = self.files.get(url).cloned().ok_or(format!("404 {url}"))?;
            // Khúc nhỏ để có nhiều lần đọc.
            Ok(Box::new(Chunked(std::io::Cursor::new(b))))
        }
    }

    struct Chunked(std::io::Cursor<Vec<u8>>);
    impl Read for Chunked {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            let n = buf.len().min(16 * 1024);
            self.0.read(buf.get_mut(..n).unwrap_or_default())
        }
    }

    /// Gói phát hành `version` với bộ cài `served`; `declared` = bộ cài mà mô tả gói khai (SHA-256 + cỡ).
    fn server(version: &str, declared: &[u8], served: Vec<u8>, sig: Option<Vec<u8>>) -> Mem {
        let name = format!("tsuguard_{version}_windows-x64-setup.exe");
        let rel = format!(
            r#"{{"v":1,"product":"tsuguard","platform":"windows","arch":"x64","version":"{version}","asset":"{name}","size":{},"sha256":"{}"}}"#,
            declared.len(),
            hex(declared)
        )
        .into_bytes();
        let sig = sig.unwrap_or_else(|| sign_ok(&rel).unwrap_or_default());
        let mut files = HashMap::new();
        files.insert(format!("{BASE}/{DESCRIPTOR}.sig"), sig);
        files.insert(format!("{BASE}/{DESCRIPTOR}"), rel);
        files.insert(format!("{BASE}/{name}"), served);
        Mem { files, streams: 0 }
    }

    fn plan<'a>(k: &'a [PinnedKey], root: &Path) -> Plan<'a> {
        Plan {
            keys: k,
            latest: ver("26.12.0201"),
            current: ver("26.12.0101"),
            base: BASE.into(),
            root: root.to_path_buf(),
        }
    }

    /// Thư mục tải không còn tệp nào (không sót tệp tạm).
    fn empty(root: &Path) -> bool {
        walk(root).is_empty()
    }

    fn walk(dir: &Path) -> Vec<PathBuf> {
        let mut out = Vec::new();
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                out.extend(walk(&p));
            } else {
                out.push(p);
            }
        }
        out
    }

    #[test]
    fn a_goi_hop_le_tai_du_kiem_dat_tra_bo_cai() -> Result<(), String> {
        let k = keys(7)?;
        let root = tmp();
        let data = installer();
        let mut srv = server("26.12.0201", &data, data.clone(), None);
        let mut steps = Vec::new();
        let ready = apply(
            &plan(&k, &root),
            &mut srv,
            &AtomicBool::new(false),
            &mut |s| steps.push(s),
        )
        .map_err(|e| e.to_string())?;
        assert_eq!(ready.installer, root.join("26.12.0201").join(NAME));
        assert_eq!(
            std::fs::read(&ready.installer).map_err(|e| e.to_string())?,
            data
        );
        assert_eq!(steps.first(), Some(&Step::Verifying));
        assert_eq!(steps.last(), Some(&Step::Verified));
        let total = data.len() as u64;
        assert!(steps.contains(&Step::Downloading { done: total, total }));
        // Tiến trình tăng dần, có mốc giữa chừng.
        assert!(
            steps
                .iter()
                .any(|s| matches!(s, Step::Downloading { done, .. } if *done > 0 && *done < total))
        );
        // Chỉ bộ cài, không `.part`.
        assert_eq!(walk(&root), vec![ready.installer.clone()]);
        recheck(&ready.installer, &ready.release.installer)?;
        // Lần sau dọn lần tải cũ trước khi tải.
        let mut srv = server("26.12.0201", &data, data.clone(), None);
        apply(
            &plan(&k, &root),
            &mut srv,
            &AtomicBool::new(false),
            &mut |_| {},
        )
        .map_err(|e| e.to_string())?;
        assert_eq!(walk(&root).len(), 1);
        let _ = std::fs::remove_dir_all(&root);
        Ok(())
    }

    #[test]
    fn b_sha256_sai_dung_khong_sot_tep() -> Result<(), String> {
        let k = keys(7)?;
        let root = tmp();
        let data = installer();
        let mut bad = data.clone();
        if let Some(b) = bad.get_mut(1000) {
            *b ^= 0xff;
        }
        let mut srv = server("26.12.0201", &data, bad, None);
        let e = apply(
            &plan(&k, &root),
            &mut srv,
            &AtomicBool::new(false),
            &mut |_| {},
        )
        .err()
        .ok_or("phải từ chối")?;
        assert_eq!(e.kind, ErrorKind::Integrity, "{e}");
        assert!(empty(&root));
        // Cỡ sai (dài hơn) cũng dừng.
        let mut srv = server("26.12.0201", &data, [data.as_slice(), b"x"].concat(), None);
        let e = apply(
            &plan(&k, &root),
            &mut srv,
            &AtomicBool::new(false),
            &mut |_| {},
        )
        .err()
        .ok_or("phải từ chối")?;
        assert_eq!(e.kind, ErrorKind::Integrity);
        assert!(empty(&root));
        let _ = std::fs::remove_dir_all(&root);
        Ok(())
    }

    #[test]
    fn c_chu_ky_sai_dung_truoc_khi_tai_goi() -> Result<(), String> {
        let k = keys(7)?;
        let root = tmp();
        let data = installer();
        // Ký bằng khoá khác (hạt giống 8) nhưng cùng `kid`.
        let probe = server("26.12.0201", &data, data.clone(), None);
        let rel = probe
            .files
            .get(&format!("{BASE}/{DESCRIPTOR}"))
            .cloned()
            .unwrap_or_default();
        let wrong = sign(8, r#"{"alg":"EdDSA","kid":"test-only-NOT-REAL"}"#, &rel)?;
        let mut srv = server("26.12.0201", &data, data.clone(), Some(wrong));
        let e = apply(
            &plan(&k, &root),
            &mut srv,
            &AtomicBool::new(false),
            &mut |_| {},
        )
        .err()
        .ok_or("phải từ chối")?;
        assert_eq!(e.kind, ErrorKind::Signature, "{e}");
        assert_eq!(srv.streams, 0, "không tải gói khi chữ ký sai");
        assert!(empty(&root));
        let _ = std::fs::remove_dir_all(&root);
        Ok(())
    }

    #[test]
    fn d_phien_ban_khong_moi_hon_dung() -> Result<(), String> {
        let k = keys(7)?;
        let root = tmp();
        let data = installer();
        let mut srv = server("26.12.0201", &data, data.clone(), None);
        for current in ["26.12.0201", "26.12.0301"] {
            let p = Plan {
                current: ver(current),
                ..plan(&k, &root)
            };
            let e = apply(&p, &mut srv, &AtomicBool::new(false), &mut |_| {})
                .err()
                .ok_or("phải từ chối")?;
            assert_eq!(e.kind, ErrorKind::Version, "{current}: {e}");
        }
        assert_eq!(srv.streams, 0);
        assert!(empty(&root));
        let _ = std::fs::remove_dir_all(&root);
        Ok(())
    }

    #[test]
    fn e_huy_giua_chung_khong_sot_tep_tam() -> Result<(), String> {
        let k = keys(7)?;
        let root = tmp();
        let data = installer();
        let mut srv = server("26.12.0201", &data, data.clone(), None);
        let cancel = AtomicBool::new(false);
        let mut seen_part = false;
        let e = apply(&plan(&k, &root), &mut srv, &cancel, &mut |s| {
            if let Step::Downloading { done, total } = s
                && done > 0
                && done < total
            {
                seen_part = walk(&root)
                    .iter()
                    .any(|p| p.extension().is_some_and(|x| x == "part"));
                cancel.store(true, Ordering::SeqCst);
            }
        })
        .err()
        .ok_or("phải dừng")?;
        assert_eq!(e.kind, ErrorKind::Cancelled);
        assert!(seen_part, "huỷ đúng lúc đang tải dở");
        assert!(empty(&root), "còn tệp: {:?}", walk(&root));
        let _ = std::fs::remove_dir_all(&root);
        Ok(())
    }

    #[test]
    fn mang_loi_va_kiem_lai_bo_cai_bi_sua() -> Result<(), String> {
        let k = keys(7)?;
        let root = tmp();
        let mut srv = Mem {
            files: HashMap::new(),
            streams: 0,
        };
        let e = apply(
            &plan(&k, &root),
            &mut srv,
            &AtomicBool::new(false),
            &mut |_| {},
        )
        .err()
        .ok_or("phải lỗi")?;
        assert_eq!(e.kind, ErrorKind::Network);
        // Bộ cài bị sửa sau khi tải ⇒ `recheck` từ chối.
        let data = installer();
        let mut srv = server("26.12.0201", &data, data.clone(), None);
        let ready = apply(
            &plan(&k, &root),
            &mut srv,
            &AtomicBool::new(false),
            &mut |_| {},
        )
        .map_err(|e| e.to_string())?;
        std::fs::write(&ready.installer, b"khac").map_err(|e| e.to_string())?;
        assert!(recheck(&ready.installer, &ready.release.installer).is_err());
        let _ = std::fs::remove_dir_all(&root);
        Ok(())
    }
}
