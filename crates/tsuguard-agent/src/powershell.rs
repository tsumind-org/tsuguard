//! Cầu nối PowerShell Windows (ADR-0003): mã script đi qua `-EncodedCommand` (argv chỉ chứa MÃ, không dữ liệu), dữ liệu đi
//! qua stdin. Script chỉ dùng kiểu .NET/WinRT - không cmdlet của `Microsoft.PowerShell.Utility` (DLL đó đã hỏng trên máy
//! dev, ISS-20261126-2315-954d).

use base64::Engine as _;
use std::path::{Path, PathBuf};
use std::process::Command;

const WSL_POWERSHELL: &str = "/mnt/c/Windows/System32/WindowsPowerShell/v1.0/powershell.exe";

/// Đường dẫn `powershell.exe` dùng được từ tiến trình này (Windows thật hoặc WSL có interop); `None` nếu không có.
pub fn locate() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("TSUGUARD_POWERSHELL") {
        // Chỉ dùng trong test: thay bằng script giả. Đường dẫn rỗng = coi như không có PowerShell.
        return (!path.is_empty()).then(|| PathBuf::from(path));
    }
    if cfg!(windows) {
        let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
        let path = Path::new(&root).join("System32\\WindowsPowerShell\\v1.0\\powershell.exe");
        return path.is_file().then_some(path);
    }
    let interop = Path::new("/proc/sys/fs/binfmt_misc/WSLInterop").exists()
        || Path::new("/proc/sys/fs/binfmt_misc/WSLInterop-late").exists();
    let path = PathBuf::from(WSL_POWERSHELL);
    (interop && path.is_file()).then_some(path)
}

/// `-EncodedCommand` nhận base64 của UTF-16LE.
pub fn encode(script: &str) -> String {
    let utf16: Vec<u8> = script.encode_utf16().flat_map(u16::to_le_bytes).collect();
    base64::engine::general_purpose::STANDARD.encode(utf16)
}

/// Lệnh `powershell.exe -NoProfile -NonInteractive -EncodedCommand <script>` chưa chạy.
pub fn command(exe: &Path, script: &str) -> Command {
    let mut command = Command::new(exe);
    let is_real = exe
        .file_name()
        .is_some_and(|n| n.eq_ignore_ascii_case("powershell.exe"));
    if is_real {
        command
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-EncodedCommand",
            ])
            .arg(encode(script));
        if !cfg!(windows) {
            // Thư mục hiện tại kiểu Linux làm powershell cảnh báo UNC; chạy ở ổ Windows.
            command.current_dir("/mnt/c/Windows/System32");
        }
    }
    command
}

#[cfg(test)]
mod tests {
    #[test]
    fn encodes_utf16le() {
        // "a" ⇒ 61 00 ⇒ "YQA="
        assert_eq!(super::encode("a"), "YQA=");
    }
}
