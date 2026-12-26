//! Thư mục dữ liệu/cấu hình của Tsu Guard. `TSUGUARD_HOME` ghi đè cả hai (test, cài đặt di động).

use std::path::PathBuf;

/// Mở rộng `~`, `~/x` (và `~\\x` trên Windows) trong đường dẫn người dùng khai ở cấu hình. MỌI nơi đọc `project_roots`
/// phải qua hàm này: PathBuf không tự hiểu `~`, daemon từng theo dõi 0 thư mục vì thế.
pub fn expand_home(path: &str) -> PathBuf {
    if path == "~" {
        return home_dir();
    }
    let rest = path
        .strip_prefix("~/")
        .or_else(|| path.strip_prefix("~\\").filter(|_| cfg!(windows)));
    match rest {
        Some(rest) => home_dir().join(rest),
        None => PathBuf::from(path),
    }
}

/// Thư mục nhà của người dùng: `HOME`, Windows dự phòng `USERPROFILE` (Windows gốc thường không đặt `HOME`; Git for
/// Windows lại dùng `HOME` nếu có ⇒ giữ thứ tự này để khớp `~/.gitconfig` mà Git đọc). Không có ⇒ đường dẫn rỗng.
pub fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .filter(|h| !h.is_empty())
        .or_else(|| {
            if cfg!(windows) {
                std::env::var_os("USERPROFILE")
            } else {
                None
            }
        })
        .map(PathBuf::from)
        .unwrap_or_default()
}

/// Đường dẫn tuyệt đối của chính tệp thực thi đang chạy (đã giải liên kết). Windows: bỏ tiền tố `\\?\` mà
/// `canonicalize` thêm vào - `sh` của Git for Windows (Git/Claude Code chạy lệnh hook qua đó) không hiểu dạng này.
pub fn current_exe() -> std::io::Result<PathBuf> {
    let exe = std::env::current_exe()?;
    Ok(strip_verbatim(std::fs::canonicalize(&exe).unwrap_or(exe)))
}

/// `\\?\C:\a` ⇒ `C:\a`, `\\?\UNC\máy\chia-sẻ` ⇒ `\\máy\chia-sẻ`; dạng khác giữ nguyên.
pub fn strip_verbatim(p: PathBuf) -> PathBuf {
    let stripped = p.to_str().and_then(|s| {
        if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
            return Some(PathBuf::from(format!(r"\\{rest}")));
        }
        s.strip_prefix(r"\\?\")
            .filter(|rest| rest.as_bytes().get(1) == Some(&b':'))
            .map(PathBuf::from)
    });
    stripped.unwrap_or(p)
}

/// Tên thư mục hệ sinh thái và sản phẩm (`INSTALL_LOCATIONS.md` mục 2): Windows `TsuMIND\TsuGuard`, Linux/WSL
/// `tsumind/tsuguard`.
const ORG_WIN: &str = "TsuMIND";
const APP_WIN: &str = "TsuGuard";
const ORG_UNIX: &str = "tsumind";
const APP_UNIX: &str = "tsuguard";

/// Loại thư mục theo bảng `docs/ARCHITECTURE.md` mục 8.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Gắn với máy: lịch sử HMAC, khoá bọc DPAPI, mốc neo, SQLite cảnh báo (`%LOCALAPPDATA%`, không roaming).
    Data,
    /// Theo người dùng: `config.toml`, `ioc/` (`%APPDATA%`).
    Config,
    /// Xoá được: gói cập nhật tải về, tệp tạm của S5.
    Cache,
}

/// Bản dev trước Phase DP-0003 dùng chỗ cũ mà chép sang chỗ mới thất bại ⇒ phần còn lại của tiến trình này dùng
/// tiếp chỗ cũ (lần chạy sau thử chép lại), không bao giờ mở một chỗ mới trống song song với dữ liệu cũ.
static LEGACY_FALLBACK: std::sync::OnceLock<bool> = std::sync::OnceLock::new();

/// Bật dùng chỗ cũ cho tiến trình này (chỉ `migrate` gọi khi chép thất bại).
pub fn use_legacy_for_this_process() {
    let _ = LEGACY_FALLBACK.set(true);
}

fn legacy_fallback() -> bool {
    LEGACY_FALLBACK.get().copied().unwrap_or(false)
}

fn env(name: &str) -> Option<std::ffi::OsString> {
    std::env::var_os(name).filter(|v| !v.is_empty())
}

/// Dựng đường dẫn chuẩn từ biến của hệ điều hành (hàm thuần, `windows` tách riêng để test cả hai nền tảng trên một máy).
/// Thiếu biến ⇒ `None`.
pub fn resolve(
    kind: Kind,
    windows: bool,
    var: impl Fn(&str) -> Option<std::ffi::OsString>,
) -> Option<PathBuf> {
    if windows {
        let (base, tail): (&str, &[&str]) = match kind {
            Kind::Config => ("APPDATA", &[]),
            Kind::Data => ("LOCALAPPDATA", &["Data"]),
            Kind::Cache => ("LOCALAPPDATA", &["Cache"]),
        };
        let mut p = PathBuf::from(var(base)?).join(ORG_WIN).join(APP_WIN);
        p.extend(tail);
        return Some(p);
    }
    let (xdg, fallback) = match kind {
        Kind::Config => ("XDG_CONFIG_HOME", ".config"),
        Kind::Data => ("XDG_DATA_HOME", ".local/share"),
        Kind::Cache => ("XDG_CACHE_HOME", ".cache"),
    };
    let base = var(xdg)
        .map(PathBuf::from)
        // XDG: giá trị tương đối phải bỏ qua.
        .filter(|p| p.is_absolute())
        .or_else(|| var("HOME").map(|h| PathBuf::from(h).join(fallback)))?;
    Some(base.join(ORG_UNIX).join(APP_UNIX))
}

/// Chỗ của bản dev trước Phase DP-0003 (`%LOCALAPPDATA%\TsuGuard`, `%APPDATA%\TsuGuard`, `~/.local/share/tsuguard`,
/// `~/.config/tsuguard`). Bộ đệm cũ nằm trong thư mục dữ liệu ⇒ không có chỗ riêng.
pub fn resolve_legacy(
    kind: Kind,
    windows: bool,
    var: impl Fn(&str) -> Option<std::ffi::OsString>,
) -> Option<PathBuf> {
    if windows {
        let base = match kind {
            Kind::Config => "APPDATA",
            Kind::Data => "LOCALAPPDATA",
            Kind::Cache => return None,
        };
        return Some(PathBuf::from(var(base)?).join(APP_WIN));
    }
    let (xdg, fallback) = match kind {
        Kind::Config => ("XDG_CONFIG_HOME", ".config"),
        Kind::Data => ("XDG_DATA_HOME", ".local/share"),
        Kind::Cache => return None,
    };
    let base = var(xdg)
        .map(PathBuf::from)
        .or_else(|| var("HOME").map(|h| PathBuf::from(h).join(fallback)))?;
    Some(base.join(APP_UNIX))
}

fn dir(kind: Kind) -> PathBuf {
    if let Some(home) = env("TSUGUARD_HOME") {
        let home = PathBuf::from(home);
        return match kind {
            Kind::Cache => home.join("cache"),
            Kind::Data | Kind::Config => home,
        };
    }
    if legacy_fallback() {
        if let Some(p) = legacy_dir(kind) {
            return p;
        }
        if kind == Kind::Cache {
            return dir(Kind::Data);
        }
    }
    resolve(kind, cfg!(windows), env).unwrap_or_else(|| PathBuf::from(".tsuguard"))
}

/// Chỗ cũ của `kind` trên máy này; `None` khi đặt `TSUGUARD_HOME` (test, bản di động: không có gì để chép).
pub fn legacy_dir(kind: Kind) -> Option<PathBuf> {
    if env("TSUGUARD_HOME").is_some() {
        return None;
    }
    resolve_legacy(kind, cfg!(windows), env)
}

/// Dữ liệu gắn với máy: lịch sử, khoá vân tay, mốc neo. Windows `%LOCALAPPDATA%\TsuMIND\TsuGuard\Data`, Linux/WSL
/// `$XDG_DATA_HOME/tsumind/tsuguard` (mặc định `~/.local/share/tsumind/tsuguard`).
pub fn data_dir() -> PathBuf {
    dir(Kind::Data)
}

/// Cấu hình người dùng. Windows `%APPDATA%\TsuMIND\TsuGuard`, Linux/WSL `$XDG_CONFIG_HOME/tsumind/tsuguard`.
pub fn config_dir() -> PathBuf {
    dir(Kind::Config)
}

/// Bộ đệm xoá được (gói cập nhật tải về). Windows `%LOCALAPPDATA%\TsuMIND\TsuGuard\Cache`, Linux/WSL
/// `$XDG_CACHE_HOME/tsumind/tsuguard`; `TSUGUARD_HOME` ⇒ `<TSUGUARD_HOME>/cache`.
pub fn cache_dir() -> PathBuf {
    dir(Kind::Cache)
}

/// Tạo thư mục riêng tư (700 trên Unix) nếu chưa có.
pub fn create_private_dir(dir: &std::path::Path) -> std::io::Result<()> {
    if dir.as_os_str().is_empty() || dir.is_dir() {
        return Ok(());
    }
    let mut b = std::fs::DirBuilder::new();
    b.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut b, 0o700);
    b.create(dir)
}

/// Ghi nguyên tử một tệp riêng tư (600 trên Unix): tệp tạm cùng thư mục + `rename`.
pub fn write_private_atomic(path: &std::path::Path, data: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let dir = path
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or(std::path::Path::new("."));
    create_private_dir(dir)?;
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let tmp = dir.join(format!(".{name}.{}.tmp", std::process::id()));
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    let result = o
        .open(&tmp)
        .and_then(|mut f| {
            f.write_all(data)?;
            f.sync_all()
        })
        .and_then(|()| std::fs::rename(&tmp, path));
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

/// Mở tệp riêng tư (600 trên Unix) để ghi nối.
pub fn append_private(path: &std::path::Path, line: &str) -> std::io::Result<()> {
    use std::io::Write;
    if let Some(dir) = path.parent() {
        create_private_dir(dir)?;
    }
    let mut o = std::fs::OpenOptions::new();
    o.append(true).create(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    let mut f = o.open(path)?;
    f.write_all(line.as_bytes())?;
    f.write_all(b"\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expand_home_mo_rong_dau_nga() {
        assert_eq!(expand_home("~"), home_dir());
        assert_eq!(expand_home("~/projects"), home_dir().join("projects"));
        assert_eq!(expand_home("/a/~/b"), PathBuf::from("/a/~/b"));
        assert_eq!(expand_home("~khac/x"), PathBuf::from("~khac/x"));
    }

    fn vars<'a>(
        pairs: &'a [(&'a str, &'a str)],
    ) -> impl Fn(&str) -> Option<std::ffi::OsString> + 'a {
        move |k| {
            pairs
                .iter()
                .find(|(n, _)| *n == k)
                .map(|(_, v)| std::ffi::OsString::from(v))
        }
    }

    fn tail(p: &std::path::Path, n: usize) -> Vec<String> {
        let all: Vec<String> = p
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect();
        all[all.len().saturating_sub(n)..].to_vec()
    }

    #[test]
    fn windows_dung_tsumind_tsuguard_tu_bien_hdh() {
        let v = [
            ("APPDATA", r"C:\Users\a\AppData\Roaming"),
            ("LOCALAPPDATA", r"C:\Users\a\AppData\Local"),
            ("ProgramFiles", r"C:\Program Files"),
        ];
        let get = |k| resolve(k, true, vars(&v)).map(|p| p.display().to_string());
        // Trên Linux `PathBuf::join` nối bằng `/` ⇒ so từng thành phần thay vì cả chuỗi.
        let cfg = resolve(Kind::Config, true, vars(&v)).unwrap_or_default();
        assert!(cfg.starts_with(r"C:\Users\a\AppData\Roaming"));
        assert_eq!(tail(&cfg, 2), ["TsuMIND", "TsuGuard"]);
        let data = resolve(Kind::Data, true, vars(&v)).unwrap_or_default();
        assert!(data.starts_with(r"C:\Users\a\AppData\Local"));
        assert_eq!(tail(&data, 3), ["TsuMIND", "TsuGuard", "Data"]);
        let cache = resolve(Kind::Cache, true, vars(&v)).unwrap_or_default();
        assert_eq!(tail(&cache, 3), ["TsuMIND", "TsuGuard", "Cache"]);
        for k in [Kind::Config, Kind::Data, Kind::Cache] {
            let p = get(k).unwrap_or_default();
            assert!(
                !p.contains("Program Files"),
                "{p} dưới thư mục chương trình"
            );
            assert!(!p.contains("Documents") && !p.contains("OneDrive"), "{p}");
        }
        assert_eq!(resolve(Kind::Data, true, vars(&[])), None);
        // Chỗ cũ (để chép một lần).
        let old = resolve_legacy(Kind::Data, true, vars(&v)).unwrap_or_default();
        assert_eq!(
            old,
            PathBuf::from(r"C:\Users\a\AppData\Local").join("TsuGuard")
        );
        assert_eq!(resolve_legacy(Kind::Cache, true, vars(&v)), None);
    }

    /// Nhánh XDG chỉ dùng ngoài Windows (`/x` không phải đường dẫn tuyệt đối trên Windows).
    #[cfg(not(windows))]
    #[test]
    fn unix_dung_xdg_tsumind_tsuguard() {
        let home = [("HOME", "/home/a")];
        let p = |k| resolve(k, false, vars(&home)).unwrap_or_default();
        assert_eq!(
            p(Kind::Data),
            PathBuf::from("/home/a/.local/share/tsumind/tsuguard")
        );
        assert_eq!(
            p(Kind::Config),
            PathBuf::from("/home/a/.config/tsumind/tsuguard")
        );
        assert_eq!(
            p(Kind::Cache),
            PathBuf::from("/home/a/.cache/tsumind/tsuguard")
        );
        let xdg = [
            ("HOME", "/home/a"),
            ("XDG_DATA_HOME", "/x/data"),
            ("XDG_CONFIG_HOME", "rel/cfg"),
            ("XDG_CACHE_HOME", "/x/cache"),
        ];
        let q = |k| resolve(k, false, vars(&xdg)).unwrap_or_default();
        assert_eq!(q(Kind::Data), PathBuf::from("/x/data/tsumind/tsuguard"));
        // XDG tương đối bị bỏ qua (đặc tả XDG).
        assert_eq!(
            q(Kind::Config),
            PathBuf::from("/home/a/.config/tsumind/tsuguard")
        );
        assert_eq!(q(Kind::Cache), PathBuf::from("/x/cache/tsumind/tsuguard"));
        assert_eq!(
            resolve_legacy(Kind::Data, false, vars(&home)),
            Some(PathBuf::from("/home/a/.local/share/tsuguard"))
        );
        assert_eq!(
            resolve_legacy(Kind::Config, false, vars(&home)),
            Some(PathBuf::from("/home/a/.config/tsuguard"))
        );
        assert_eq!(resolve(Kind::Data, false, vars(&[])), None);
    }

    #[test]
    fn verbatim_prefix_is_stripped_only_where_safe() {
        let f = |s: &str| strip_verbatim(PathBuf::from(s)).display().to_string();
        assert_eq!(
            f(r"\\?\C:\Users\a\tsuguard.exe"),
            r"C:\Users\a\tsuguard.exe"
        );
        assert_eq!(
            f(r"\\?\UNC\wsl.localhost\Ubuntu\x"),
            r"\\wsl.localhost\Ubuntu\x"
        );
        // Thiết bị/GUID ổ: không có dạng tương đương không-verbatim ⇒ giữ nguyên.
        assert_eq!(f(r"\\?\Volume{0}\x"), r"\\?\Volume{0}\x");
        assert_eq!(f("/home/a/tsuguard"), "/home/a/tsuguard");
    }
}
