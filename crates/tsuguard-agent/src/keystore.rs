//! Khoá HMAC của lịch sử + nơi lưu mốc neo (ADR-0008).
//!
//! - WSL/Windows: khoá được bọc bằng DPAPI `CurrentUser` qua `powershell.exe` (chỉ kiểu .NET; khoá đi qua stdin/stdout,
//!   không qua argv). Trên đĩa chỉ có blob đã bọc (`history.key.dpapi`, 600). Chép VHDX/bản sao lưu đi nơi khác không
//!   mở được khoá nếu không có phiên đăng nhập Windows của người dùng.
//! - Không có PowerShell (Linux thuần): tệp 600 `history.key`; `posture` báo "khoá chưa ở kho khoá HĐH".
//! - Blob DPAPI đã có mà không mở được ⇒ LỖI, không bao giờ tự sinh khoá mới (sẽ xoá dấu vết của chuỗi cũ).
//! - Mốc neo: cạnh lịch sử + thư mục cấu hình + `%LOCALAPPDATA%\TsuGuard` phía Windows (khi có).

use crate::{exec, paths, powershell};
use base64::Engine as _;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tsuguard_core::history::{AnchorStore, Auth, ChainKey, FileAnchor};
use zeroize::Zeroizing;

const BLOB: &str = "history.key.dpapi";
const PLAIN: &str = "history.key";
const ANCHOR: &str = "history.anchor.json";
const TIMEOUT: Duration = Duration::from_secs(20);
const ATTEMPTS: usize = 3;

/// Chỉ kiểu .NET. Vào: một dòng `protect|unprotect <base64>`. Ra: `DIR <LOCALAPPDATA>` rồi `OK <base64>` hoặc
/// `ERR <tên kiểu lỗi>` (không in thông điệp lỗi - có thể chứa dữ liệu).
const DPAPI_SCRIPT: &str = r#"
$ErrorActionPreference = 'Stop'
[Console]::Out.WriteLine('DIR ' + [Environment]::GetFolderPath('LocalApplicationData'))
try {
    $null = [System.Reflection.Assembly]::Load('System.Security, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b03f5f7f11d50a3a')
    $line = [Console]::In.ReadLine()
    $parts = $line.Split(' ')
    $data = [Convert]::FromBase64String($parts[1])
    $entropy = [Text.Encoding]::UTF8.GetBytes('TsuDEV.TsuGuard.history-key.v1')
    $scope = [Security.Cryptography.DataProtectionScope]::CurrentUser
    if ($parts[0] -eq 'protect') {
        $out = [Security.Cryptography.ProtectedData]::Protect($data, $entropy, $scope)
    } else {
        $out = [Security.Cryptography.ProtectedData]::Unprotect($data, $entropy, $scope)
    }
    [Console]::Out.WriteLine('OK ' + [Convert]::ToBase64String($out))
    [Array]::Clear($data, 0, $data.Length)
    [Array]::Clear($out, 0, $out.Length)
} catch {
    [Console]::Out.WriteLine('ERR ' + $_.Exception.GetType().Name)
}
[Console]::Out.Flush()
"#;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    /// Bọc bằng DPAPI CurrentUser (Windows/WSL).
    Dpapi,
    /// Tệp 600 - chưa ở kho khoá hệ điều hành.
    File,
}

impl Backend {
    pub fn label_vi(self) -> &'static str {
        match self {
            Backend::Dpapi => "DPAPI Windows (CurrentUser)",
            Backend::File => "tệp 600 - CHƯA ở kho khoá hệ điều hành",
        }
    }
}

pub struct HistoryAuth {
    key: ChainKey,
    pub backend: Backend,
    anchors: Vec<Box<dyn AnchorStore>>,
}

impl std::fmt::Debug for HistoryAuth {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HistoryAuth")
            .field("backend", &self.backend)
            .field("anchors", &self.anchor_names())
            .finish_non_exhaustive()
    }
}

impl HistoryAuth {
    pub fn auth(&self) -> Auth<'_> {
        Auth {
            key: &self.key,
            anchors: &self.anchors,
        }
    }

    pub fn anchor_names(&self) -> Vec<String> {
        self.anchors.iter().map(|a| a.name()).collect()
    }
}

/// Mở khoá lịch sử ở thư mục mặc định.
/// `TSUGUARD_HOME` (test, bản di động) ⇒ không dùng mốc neo phía Windows: nơi đó chung cho mọi bản cài.
pub fn open_default() -> Result<HistoryAuth, String> {
    let windows_anchor = std::env::var_os("TSUGUARD_HOME").is_none();
    open(
        &paths::data_dir(),
        &paths::config_dir(),
        powershell::locate(),
        windows_anchor,
    )
}

/// Mở (hoặc tạo lần đầu) khoá lịch sử. `ps` = `powershell.exe` dùng được, hoặc `None`.
pub fn open(
    data_dir: &Path,
    config_dir: &Path,
    ps: Option<PathBuf>,
    windows_anchor: bool,
) -> Result<HistoryAuth, String> {
    paths::create_private_dir(data_dir).map_err(|e| format!("{}: {e}", data_dir.display()))?;
    let blob = data_dir.join(BLOB);
    let plain = data_dir.join(PLAIN);
    let mut anchors: Vec<Box<dyn AnchorStore>> = vec![Box::new(FileAnchor(data_dir.join(ANCHOR)))];
    if config_dir != data_dir {
        anchors.push(Box::new(FileAnchor(config_dir.join(ANCHOR))));
    }
    let Some(ps) = ps else {
        if blob.exists() {
            return Err(format!(
                "khoá lịch sử được bọc DPAPI ({}) nhưng không gọi được PowerShell Windows - không thể kiểm lịch sử. \
                 Không tự sinh khoá mới (sẽ làm mất khả năng kiểm chuỗi cũ).",
                blob.display()
            ));
        }
        let key = load_or_create_plain(&plain)?;
        return Ok(HistoryAuth {
            key,
            backend: Backend::File,
            anchors,
        });
    };
    let (key, local_appdata) = if blob.exists() {
        let wrapped = std::fs::read(&blob).map_err(|e| format!("{}: {e}", blob.display()))?;
        let (dir, bytes) = dpapi(&ps, "unprotect", &wrapped)?;
        let key = ChainKey::from_slice(&bytes)
            .ok_or_else(|| format!("khoá trong {} sai độ dài", blob.display()))?;
        (key, dir)
    } else {
        // Lần đầu, hoặc chuyển từ tệp 600 (đường lùi trước đó) sang DPAPI.
        let key = if plain.exists() {
            load_or_create_plain(&plain)?
        } else {
            ChainKey::generate().map_err(|e| format!("không sinh được khoá: {e}"))?
        };
        let (dir, wrapped) = dpapi(&ps, "protect", key.expose())?;
        // Kiểm mở lại được trước khi ghi: không bao giờ để lại blob không dùng được.
        let (_, check) = dpapi(&ps, "unprotect", &wrapped)?;
        if check.as_slice() != key.expose() {
            return Err("DPAPI trả khoá khác sau khi bọc - không ghi".into());
        }
        write_private_new(&blob, &wrapped)?;
        if plain.exists() {
            std::fs::remove_file(&plain).map_err(|e| format!("{}: {e}", plain.display()))?;
        }
        (key, dir)
    };
    if let Some(dir) = local_appdata
        .filter(|_| windows_anchor)
        .and_then(|d| windows_dir_to_local(&d))
    {
        anchors.push(Box::new(FileAnchor(dir.join("TsuGuard").join(ANCHOR))));
    }
    Ok(HistoryAuth {
        key,
        backend: Backend::Dpapi,
        anchors,
    })
}

/// Gọi script DPAPI (thử lại khi interop lỗi). Trả (LOCALAPPDATA, byte kết quả).
fn dpapi(ps: &Path, op: &str, data: &[u8]) -> Result<(Option<String>, Zeroizing<Vec<u8>>), String> {
    let b64 = base64::engine::general_purpose::STANDARD;
    let input = Zeroizing::new(format!("{op} {}\n", b64.encode(data)));
    let mut last = String::new();
    for _ in 0..ATTEMPTS {
        let output = match exec::run(
            powershell::command(ps, DPAPI_SCRIPT),
            Some(input.as_bytes()),
            TIMEOUT,
        ) {
            Ok(output) => output,
            Err(e) => {
                last = format!("PowerShell: {e}");
                continue;
            }
        };
        let text = Zeroizing::new(String::from_utf8_lossy(&output.stdout).into_owned());
        let mut dir = None;
        for line in text.lines() {
            let line = line.trim();
            if let Some(d) = line.strip_prefix("DIR ") {
                dir = Some(d.to_owned()).filter(|d| !d.is_empty());
            } else if let Some(value) = line.strip_prefix("OK ") {
                let bytes = b64
                    .decode(value)
                    .map_err(|_| "DPAPI trả dữ liệu không phải base64".to_owned())?;
                return Ok((dir, Zeroizing::new(bytes)));
            } else if let Some(kind) = line.strip_prefix("ERR ") {
                // Lỗi của DPAPI (khoá sai người dùng, blob hỏng) không thử lại.
                return Err(format!("DPAPI {op} lỗi: {kind}"));
            }
        }
        last = "PowerShell không trả kết quả (interop WSL lỗi?)".into();
    }
    Err(last)
}

/// `C:\Users\a\AppData\Local` ⇒ `/mnt/c/Users/a/AppData/Local` (WSL) hoặc giữ nguyên (Windows).
fn windows_dir_to_local(dir: &str) -> Option<PathBuf> {
    if cfg!(windows) {
        return Some(PathBuf::from(dir));
    }
    let mut chars = dir.chars();
    let drive = chars.next().filter(char::is_ascii_alphabetic)?;
    let rest = dir.get(2..).filter(|_| dir.get(1..2) == Some(":"))?;
    Some(PathBuf::from(format!(
        "/mnt/{}{}",
        drive.to_ascii_lowercase(),
        rest.replace('\\', "/")
    )))
}

fn load_or_create_plain(path: &Path) -> Result<ChainKey, String> {
    match std::fs::read(path) {
        Ok(bytes) => {
            let bytes = Zeroizing::new(bytes);
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
            }
            ChainKey::from_slice(&bytes).ok_or_else(|| format!("tệp khoá {} hỏng", path.display()))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let key = ChainKey::generate().map_err(|e| format!("không sinh được khoá: {e}"))?;
            write_private_new(path, key.expose())?;
            Ok(key)
        }
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// Ghi tệp mới quyền 600; đã tồn tại ⇒ lỗi (không ghi đè khoá).
fn write_private_new(path: &Path, data: &[u8]) -> Result<(), String> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options
        .open(path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    file.write_all(data)
        .and_then(|()| file.sync_all())
        .map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use tsuguard_core::history::{self, Integrity};

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("tsuguard-ks-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    /// PowerShell giả: "bọc" = thêm tiền tố (đủ để chứng minh trên đĩa không phải khoá gốc), LOCALAPPDATA = thư mục tạm.
    fn fake_ps(dir: &Path, fail: bool) -> std::io::Result<PathBuf> {
        use std::os::unix::fs::PermissionsExt;
        std::fs::create_dir_all(dir)?;
        let path = dir.join("fake-ps.sh");
        let body = if fail {
            "echo 'DIR C:\\x'; echo 'ERR CryptographicException'".to_owned()
        } else {
            // protect: thêm tiền tố "FAKE"; unprotect: bỏ 4 byte đầu.
            "printf '%s\\n' 'DIR C:\\fakeappdata'; read op data; \
             if [ \"$op\" = protect ]; then r=$({ printf FAKE; printf %s \"$data\" | base64 -d; } | base64 -w0); \
             else r=$(printf %s \"$data\" | base64 -d | tail -c +5 | base64 -w0); fi; echo \"OK $r\""
                .to_owned()
        };
        std::fs::write(&path, format!("#!/bin/sh\n{body}\n"))?;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700))?;
        Ok(path)
    }

    #[test]
    fn file_backend_then_migrates_to_dpapi_and_keeps_chain() -> Result<(), String> {
        let root = temp("migrate");
        let (data, config) = (root.join("data"), root.join("config"));
        let history_path = data.join("history.jsonl");
        let first = open(&data, &config, None, true)?;
        assert_eq!(first.backend, Backend::File);
        history::record_scan(&history_path, &[], &[], 1, &first.auth())
            .map_err(|e| e.to_string())?;
        let ps = fake_ps(&root.join("bin"), false).map_err(|e| e.to_string())?;
        let second = open(&data, &config, Some(ps.clone()), true)?;
        assert_eq!(second.backend, Backend::Dpapi);
        assert!(
            !data.join(PLAIN).exists(),
            "tệp khoá thô phải bị xoá sau khi bọc"
        );
        assert!(
            second
                .anchor_names()
                .iter()
                .any(|n| n.contains("/mnt/c/fakeappdata/TsuGuard"))
        );
        // Cùng khoá ⇒ chuỗi cũ vẫn kiểm được (bỏ mốc neo phía Windows giả không tồn tại).
        let (_, integrity) =
            history::load_verified(&history_path, &second.auth()).map_err(|e| e.to_string())?;
        assert!(
            matches!(integrity, Integrity::Ok { entries: 1 }),
            "{integrity:?}"
        );
        // Lần mở sau đọc blob.
        let third = open(&data, &config, Some(ps), true)?;
        assert_eq!(third.key.expose(), second.key.expose());
        Ok(())
    }

    #[test]
    fn never_regenerates_when_blob_unreadable() -> Result<(), String> {
        let root = temp("noregen");
        let data = root.join("data");
        let ps = fake_ps(&root.join("bin"), false).map_err(|e| e.to_string())?;
        open(&data, &data, Some(ps), false)?;
        let broken = fake_ps(&root.join("bin2"), true).map_err(|e| e.to_string())?;
        let err = open(&data, &data, Some(broken), false)
            .err()
            .unwrap_or_default();
        assert!(err.contains("DPAPI unprotect lỗi"), "{err}");
        let err = open(&data, &data, None, false).err().unwrap_or_default();
        assert!(err.contains("Không tự sinh khoá mới"), "{err}");
        Ok(())
    }

    #[test]
    fn converts_windows_dirs() {
        assert_eq!(
            windows_dir_to_local(r"C:\Users\a\AppData\Local"),
            Some(PathBuf::from("/mnt/c/Users/a/AppData/Local"))
        );
        assert_eq!(windows_dir_to_local("relative"), None);
    }
}
