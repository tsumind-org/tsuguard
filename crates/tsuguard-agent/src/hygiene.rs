//! S9 - vệ sinh dev (R7), **chỉ báo + gợi ý lệnh**: thư mục build vượt ngưỡng, VHDX của WSL chưa sparse. Không tự xoá
//! hay thu nhỏ gì: dọn đĩa do tsudisk/tsucwico lo (chủ dự án, 26/11/2026).

use std::path::{Path, PathBuf};

use tsuguard_core::ioc::Severity;

use crate::audit::{AuditItem, AuditKind, sh_quote};
use crate::probe::WindowsHost;

pub const DEFAULT_BUILD_DIR_GB: u64 = 5;
const GIB: u64 = 1024 * 1024 * 1024;
const SKIP_DIRS: &[&str] = &[".git", ".cache", ".venv", "venv"];
pub const CLEANUP_OWNER: &str =
    "Dọn đĩa/thu nhỏ VHDX: dùng tsudisk hoặc tsucwico - Tsu Guard chỉ báo, không tự xoá.";

/// Thư mục build nhận diện được: tên + điều kiện bên cạnh (tránh nhầm thư mục `build/` mã nguồn).
fn build_dir_kind(dir: &Path) -> Option<&'static str> {
    let name = dir.file_name()?.to_str()?;
    let parent = dir.parent()?;
    let sibling = |f: &str| parent.join(f).exists();
    match name {
        "target" if sibling("Cargo.toml") || dir.join("CACHEDIR.TAG").exists() => Some("cargo"),
        "node_modules" => Some("node"),
        ".dart_tool" => Some("dart"),
        ".gradle" => Some("gradle"),
        ".next" if sibling("package.json") => Some("next"),
        "build"
            if sibling("pubspec.yaml")
                || sibling("build.gradle")
                || sibling("build.gradle.kts")
                || sibling("CMakeLists.txt") =>
        {
            Some("build")
        }
        _ => None,
    }
}

/// Dung lượng thật trên đĩa (khối cấp phát), không theo symlink. Dừng sớm khi vượt `cap` (thư mục build hàng chục GB có
/// hàng triệu tệp; vượt `cap` là đủ kết luận) ⇒ `(byte, đã_dừng_sớm)`.
fn disk_usage(dir: &Path, cap: u64) -> (u64, bool) {
    let mut total = 0u64;
    for meta in walkdir::WalkDir::new(dir)
        .max_open(tsuguard_core::MAX_OPEN_DIRS)
        .follow_links(false)
        .into_iter()
        .flatten()
        .filter_map(|e| e.metadata().ok())
    {
        #[cfg(unix)]
        let size = walkdir::os::unix::MetadataExt::blocks(&meta) * 512;
        #[cfg(not(unix))]
        let size = meta.len();
        total += size;
        if total > cap {
            return (total, true);
        }
    }
    (total, false)
}

pub fn gib(bytes: u64) -> String {
    format!("{:.1} GiB", bytes as f64 / GIB as f64)
}

fn suggestion(kind: &str, dir: &Path) -> String {
    let quoted = sh_quote(&dir.display().to_string());
    match kind {
        "cargo" => {
            let manifest = dir
                .parent()
                .map(|p| p.join("Cargo.toml"))
                .unwrap_or_default();
            format!(
                "cargo clean --manifest-path {}",
                sh_quote(&manifest.display().to_string())
            )
        }
        "node" => format!("rm -rf {quoted}   # npm ci để cài lại"),
        _ => format!("rm -rf {quoted}   # build lại khi cần"),
    }
}

/// Thư mục build dưới các gốc vượt `threshold` byte. Trả (mục báo, tổng mọi thư mục build - cận dưới khi có thư mục
/// dừng đếm sớm).
pub fn build_dirs(roots: &[PathBuf], threshold: u64) -> (Vec<AuditItem>, u64) {
    let mut items = Vec::new();
    let mut total = 0u64;
    for root in roots {
        let mut walker = walkdir::WalkDir::new(root)
            .max_depth(8)
            .follow_links(false)
            .into_iter();
        while let Some(entry) = walker.next() {
            let Ok(entry) = entry else { continue };
            if !entry.file_type().is_dir() {
                continue;
            }
            if SKIP_DIRS.contains(&entry.file_name().to_string_lossy().as_ref()) {
                walker.skip_current_dir();
                continue;
            }
            let Some(kind) = build_dir_kind(entry.path()) else {
                continue;
            };
            walker.skip_current_dir();
            let cap = threshold.saturating_mul(4);
            let (size, capped) = disk_usage(entry.path(), cap);
            total += size;
            let shown = if capped {
                format!("≥ {}", gib(size))
            } else {
                gib(size)
            };
            if size >= threshold {
                items.push(AuditItem {
                    kind: AuditKind::BuildDir,
                    severity: if size >= cap {
                        Severity::Medium
                    } else {
                        Severity::Low
                    },
                    subject: entry.path().display().to_string(),
                    detail: format!("{shown} ({kind}) - ngưỡng {}", gib(threshold)),
                    suggestion: Some(suggestion(kind, entry.path())),
                });
            }
        }
    }
    items.sort_by(|a, b| a.subject.cmp(&b.subject));
    (items, total)
}

/// Một bản phân phối WSL đọc từ `reg query HKCU\...\Lxss /s`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WslDistro {
    pub name: String,
    /// Đường dẫn Windows tới tệp VHDX.
    pub vhdx: String,
}

pub fn parse_lxss(text: &str) -> Vec<WslDistro> {
    let mut out = Vec::new();
    let mut name = None;
    let mut base = None;
    let mut file = None;
    let mut flush =
        |name: &mut Option<String>, base: &mut Option<String>, file: &mut Option<String>| {
            if let (Some(n), Some(b)) = (name.take(), base.take()) {
                let f = file.take().unwrap_or_else(|| "ext4.vhdx".into());
                out.push(WslDistro {
                    name: n,
                    vhdx: format!("{}\\{f}", b.trim_end_matches('\\')),
                });
            }
            *file = None;
        };
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with("HKEY_") {
            flush(&mut name, &mut base, &mut file);
            continue;
        }
        let mut parts = line
            .splitn(3, "    ")
            .map(str::trim)
            .filter(|p| !p.is_empty());
        let (Some(key), Some(kind), Some(value)) = (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        if kind != "REG_SZ" && kind != "REG_EXPAND_SZ" {
            continue;
        }
        match key {
            "DistributionName" => name = Some(value.to_owned()),
            "BasePath" => base = Some(value.trim_start_matches(r"\\?\").to_owned()),
            "VhdFileName" => file = Some(value.to_owned()),
            _ => {}
        }
    }
    flush(&mut name, &mut base, &mut file);
    out
}

/// `fsutil sparse queryflag`: `Some(true)` sparse, `Some(false)` chưa, `None` không hiểu (vd. Windows ngôn ngữ khác).
pub fn parse_sparse_flag(text: &str) -> Option<bool> {
    let lower = text.to_lowercase();
    if lower.contains("not set as sparse") {
        Some(false)
    } else if lower.contains("set as sparse") {
        Some(true)
    } else {
        None
    }
}

/// VHDX của các bản WSL chưa sparse (chỉ khi chạy trong WSL/Windows).
pub fn vhdx(host: &WindowsHost, errors: &mut Vec<String>) -> Vec<AuditItem> {
    let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Lxss";
    let text = match host.query("reg.exe", &["query", key, "/s"]) {
        Ok(t) => t,
        Err(e) => {
            errors.push(format!("không đọc được danh sách WSL: {e}"));
            return Vec::new();
        }
    };
    let mut items = Vec::new();
    for distro in parse_lxss(&text) {
        let size = host
            .local_path(&distro.vhdx)
            .and_then(|p| std::fs::metadata(p).ok())
            .map(|m| m.len());
        let Some(size) = size else { continue };
        match host
            .query("fsutil.exe", &["sparse", "queryflag", &distro.vhdx])
            .map(|t| parse_sparse_flag(&t))
        {
            Ok(Some(false)) => items.push(AuditItem {
                kind: AuditKind::VhdxNotSparse,
                severity: if size >= 64 * GIB { Severity::Medium } else { Severity::Low },
                subject: distro.vhdx.clone(),
                detail: format!(
                    "VHDX của {} ({}) chưa sparse: xoá tệp trong Linux không trả lại dung lượng cho ổ Windows",
                    distro.name,
                    gib(size)
                ),
                suggestion: Some(format!(
                    "wsl --shutdown; wsl --manage {} --set-sparse true   # chạy trong PowerShell Windows; bản mới: .wslconfig [experimental] sparseVhd=true",
                    distro.name
                )),
            }),
            Ok(Some(true)) => {}
            Ok(None) => errors.push(format!("fsutil: không hiểu kết quả cho {}", distro.vhdx)),
            Err(e) => errors.push(e),
        }
    }
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lxss_and_sparse_parsers() {
        let text = "HKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Lxss\r\n    DefaultDistribution    REG_SZ    {1}\r\n\r\n\
HKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Lxss\\{1}\r\n    DistributionName    REG_SZ    Ubuntu\r\n\
    BasePath    REG_SZ    C:\\Users\\a\\AppData\\Local\\wsl\\{1}\r\n    VhdFileName    REG_SZ    ext4.vhdx\r\n\r\n\
HKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Lxss\\{2}\r\n    DistributionName    REG_SZ    Debian\r\n\
    BasePath    REG_SZ    \\\\?\\D:\\wsl\\debian\\\r\n";
        assert_eq!(
            parse_lxss(text),
            vec![
                WslDistro {
                    name: "Ubuntu".into(),
                    vhdx: "C:\\Users\\a\\AppData\\Local\\wsl\\{1}\\ext4.vhdx".into()
                },
                WslDistro {
                    name: "Debian".into(),
                    vhdx: "D:\\wsl\\debian\\ext4.vhdx".into()
                },
            ]
        );
        assert_eq!(
            parse_sparse_flag("This file is NOT set as sparse\r\n"),
            Some(false)
        );
        assert_eq!(parse_sparse_flag("This file is set as sparse"), Some(true));
        assert_eq!(parse_sparse_flag("Tệp này..."), None);
        assert!(parse_lxss("\u{0}garbage    REG_SZ").is_empty());
    }
}
