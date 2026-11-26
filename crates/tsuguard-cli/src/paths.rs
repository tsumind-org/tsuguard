//! Thư mục dữ liệu/cấu hình của Tsu Guard. `TSUGUARD_HOME` ghi đè cả hai (test, cài đặt di động).

use std::path::PathBuf;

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
