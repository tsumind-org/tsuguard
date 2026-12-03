//! Thư mục dữ liệu/cấu hình của Tsu Guard. `TSUGUARD_HOME` ghi đè cả hai (test, cài đặt di động).

use std::path::PathBuf;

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

/// Dữ liệu: lịch sử, khoá vân tay. Mặc định `~/.local/share/tsuguard`, Windows `%LOCALAPPDATA%\TsuGuard`.
pub fn data_dir() -> PathBuf {
    if let Some(home) = std::env::var_os("TSUGUARD_HOME") {
        return PathBuf::from(home);
    }
    let base = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("TsuGuard"))
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .map(|d| d.join("tsuguard"))
    };
    base.unwrap_or_else(|| PathBuf::from(".tsuguard"))
}

/// Cấu hình người dùng. Mặc định `~/.config/tsuguard`, Windows `%APPDATA%\TsuGuard`.
pub fn config_dir() -> PathBuf {
    if let Some(home) = std::env::var_os("TSUGUARD_HOME") {
        return PathBuf::from(home);
    }
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("TsuGuard"))
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .map(|d| d.join("tsuguard"))
    };
    base.unwrap_or_else(|| PathBuf::from(".tsuguard"))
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
