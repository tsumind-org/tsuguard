//! Khoá HMAC của lịch sử + nơi lưu mốc neo (ADR-0008).
//!
//! - WSL/Windows: khoá được bọc bằng DPAPI `CurrentUser` qua `powershell.exe` (chỉ kiểu .NET; khoá đi qua stdin/stdout,
//!   không qua argv). Trên đĩa chỉ có blob đã bọc (`history.key.dpapi`, 600). Chép VHDX/bản sao lưu đi nơi khác không
//!   mở được khoá nếu không có phiên đăng nhập Windows của người dùng.
//! - Không có PowerShell (Linux thuần): tệp 600 `history.key`; `posture` báo "khoá chưa ở kho khoá HĐH".
//! - Blob DPAPI đã có mà không mở được ⇒ LỖI, không bao giờ tự sinh khoá mới (sẽ xoá dấu vết của chuỗi cũ).
//! - Mốc neo: cạnh lịch sử + thư mục cấu hình + phía Windows (khi có) ở
//!   `%LOCALAPPDATA%\TsuGuard\anchors\<wsl|win>-<id>.json`, `id` riêng cho từng bản cài (machine-id của distro +
//!   thư mục dữ liệu). Trước 03/12/2026 mọi bản cài (mọi distro WSL, `tsuguard.exe` gốc) dùng chung một tệp
//!   `TsuGuard\history.anchor.json` ⇒ ghi đè mốc neo của nhau ⇒ báo động giả "lịch sử bị sửa"; tệp chung đó được
//!   chuyển sang chỗ mới khi xác thực được bằng khoá của mình (`migrate_shared_anchor`).

use crate::{exec, paths, powershell};
use base64::Engine as _;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tsuguard_core::history::{AnchorStore, Auth, ChainKey, FileAnchor, MAC_ALG};
use tsuguard_core::keyfile::{self, Header};
use zeroize::Zeroizing;

const BLOB: &str = "history.key.dpapi";
const PLAIN: &str = "history.key";
const ANCHOR: &str = "history.anchor.json";
const TIMEOUT: Duration = Duration::from_secs(20);
const ATTEMPTS: usize = 3;
/// Tiền tố lỗi do chính DPAPI trả (khác lỗi interop/PowerShell): chỉ lỗi này mới chứng minh khoá cũ mất hẳn.
const DPAPI_ERR_PREFIX: &str = "DPAPI ";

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

/// Tiêu đề tệp khoá lịch sử (ADR-0008 mục 7): blob DPAPI hoặc tệp thô 600. Tệp không tiêu đề (trước Phase PN) đọc
/// được và được nâng định dạng (cùng khoá, cùng blob) sau khi mở thành công.
fn dpapi_header() -> Header {
    Header::new("history", MAC_ALG, "dpapi-currentuser")
}

fn plain_header() -> Header {
    Header::new("history", MAC_ALG, "none")
}

/// Đọc blob DPAPI, tách tiêu đề. Trả (blob đã bọc, có phải bản cũ không tiêu đề).
fn read_blob(blob: &Path) -> Result<(Zeroizing<Vec<u8>>, bool), String> {
    let raw = std::fs::read(blob).map_err(|e| format!("{}: {e}", blob.display()))?;
    let (wrapped, legacy) =
        keyfile::expect(&raw, &dpapi_header()).map_err(|e| format!("{}: {e}", blob.display()))?;
    Ok((Zeroizing::new(wrapped.to_vec()), legacy))
}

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

    /// Mục thay khoá đang có hiệu lực với khoá này (khoá không rời khỏi kiểu này).
    pub fn active_rekey<'e>(
        &self,
        entries: &'e [tsuguard_core::history::Entry],
    ) -> Option<&'e tsuguard_core::history::Entry> {
        tsuguard_core::history::active_rekey(entries, &self.key)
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
        let (wrapped, legacy) = read_blob(&blob)?;
        let (dir, bytes) = dpapi(&ps, "unprotect", &wrapped)?;
        let key = ChainKey::from_slice(&bytes)
            .ok_or_else(|| format!("khoá trong {} sai độ dài", blob.display()))?;
        if legacy {
            // Đã mở được ⇒ nâng định dạng: cùng blob, thêm tiêu đề (ghi nguyên tử). Lỗi ghi không chặn việc dùng.
            let _ =
                keyfile::write_atomic_private(&blob, &keyfile::encode(&dpapi_header(), &wrapped));
        }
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
        write_private_new(&blob, &keyfile::encode(&dpapi_header(), &wrapped))?;
        if plain.exists() {
            std::fs::remove_file(&plain).map_err(|e| format!("{}: {e}", plain.display()))?;
        }
        (key, dir)
    };
    if let Some(dir) = local_appdata
        .filter(|_| windows_anchor)
        .and_then(|d| windows_dir_to_local(&d))
    {
        let shared = dir.join("TsuGuard");
        if let Some(path) = windows_anchor_path(&shared, data_dir, &install_tag()) {
            migrate_shared_anchor(&shared, &path, &key);
            anchors.push(Box::new(FileAnchor(path)));
        }
    }
    Ok(HistoryAuth {
        key,
        backend: Backend::Dpapi,
        anchors,
    })
}

/// Kết quả `rekey_lost`.
#[derive(Debug)]
pub struct RekeyReport {
    pub outcome: tsuguard_core::history::RekeyOutcome,
    /// Blob cũ được giữ lại (đổi tên), không xoá.
    pub old_blob: PathBuf,
    pub dpapi_error: String,
}

/// Thay khoá lịch sử khi blob DPAPI cũ KHÔNG mở được nữa (ADR-0008 mục 6, vd. cài lại Windows). Chỉ gọi từ lệnh
/// tường minh của người dùng. Từ chối khi: không có PowerShell; không có blob; blob vẫn mở được; lỗi chỉ là interop
/// (không chứng minh được khoá mất). Blob cũ đổi tên `history.key.dpapi.lost-<giây>` (không xoá); lịch sử bị sửa ⇒
/// `history::rekey` từ chối và blob cũ được trả về chỗ cũ.
pub fn rekey_lost(
    data_dir: &Path,
    config_dir: &Path,
    ps: Option<PathBuf>,
    windows_anchor: bool,
    history_path: &Path,
    now: i64,
    reason: &str,
) -> Result<RekeyReport, String> {
    let ps = ps.ok_or(
        "không gọi được PowerShell Windows - không xác minh được khoá cũ đã mất; không thay khoá",
    )?;
    let blob = data_dir.join(BLOB);
    if !blob.exists() {
        return Err(format!(
            "không có {} - không có khoá nào để thay",
            blob.display()
        ));
    }
    // Tiêu đề lạ (bản mới hơn ghi) ⇒ lỗi ở đây, không bao giờ coi là "khoá mất".
    let (wrapped, _) = read_blob(&blob)?;
    let dpapi_error = match dpapi(&ps, "unprotect", &wrapped) {
        Ok(_) => return Err("khoá cũ vẫn mở được - không cần thay khoá".into()),
        Err(e) if e.starts_with(DPAPI_ERR_PREFIX) => e,
        Err(e) => {
            return Err(format!(
                "lỗi không phải của DPAPI ({e}) - chưa chứng minh được khoá mất; sửa interop rồi thử lại"
            ));
        }
    };
    let old_blob = data_dir.join(format!("{BLOB}.lost-{now}"));
    if old_blob.exists() {
        return Err(format!("{} đã tồn tại", old_blob.display()));
    }
    std::fs::rename(&blob, &old_blob).map_err(|e| format!("{}: {e}", blob.display()))?;
    let restore = |message: String| -> String {
        // Chưa ghi gì vào lịch sử ⇒ trả blob cũ về chỗ cũ, bỏ blob mới (khoá mới chưa ký gì).
        let _ = std::fs::remove_file(&blob);
        match std::fs::rename(&old_blob, &blob) {
            Ok(()) => message,
            Err(e) => format!("{message}; KHÔNG trả lại được {}: {e}", old_blob.display()),
        }
    };
    let store = open(data_dir, config_dir, Some(ps), windows_anchor).map_err(&restore)?;
    match tsuguard_core::history::rekey(history_path, now, &store.auth(), reason) {
        Ok(outcome) => Ok(RekeyReport {
            outcome,
            old_blob,
            dpapi_error,
        }),
        Err(e) => Err(restore(e.to_string())),
    }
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
                return Err(format!("{DPAPI_ERR_PREFIX}{op} lỗi: {kind}"));
            }
        }
        last = "PowerShell không trả kết quả (interop WSL lỗi?)".into();
    }
    Err(last)
}

/// `C:\Users\a\AppData\Local` ⇒ `/mnt/c/Users/a/AppData/Local` (WSL) hoặc giữ nguyên (Windows).
/// Định danh bản cài cho mốc neo phía Windows: machine-id của distro (mỗi distro WSL một id, kể cả khi cùng tên máy).
/// Windows gốc: rỗng (thư mục dữ liệu đã đủ phân biệt).
fn install_tag() -> String {
    if cfg!(windows) {
        return String::new();
    }
    std::fs::read_to_string("/etc/machine-id")
        .map(|s| s.trim().to_owned())
        .unwrap_or_default()
}

/// Mốc neo phía Windows RIÊNG cho bản cài này: `<TsuGuard>\anchors\<wsl|win>-<16 hex>.json`, id = sha256(tag +
/// thư mục dữ liệu). `None` khi thư mục dữ liệu chính là `<TsuGuard>` (Windows gốc mặc định): mốc neo cạnh lịch sử đã
/// nằm phía Windows rồi.
fn windows_anchor_path(shared: &Path, data_dir: &Path, tag: &str) -> Option<PathBuf> {
    let canon = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let data = canon(data_dir);
    if data == canon(shared) {
        return None;
    }
    let id = tsuguard_core::hash::sha256_hex(format!("{tag}\0{}", data.display()).as_bytes());
    let prefix = if cfg!(windows) { "win" } else { "wsl" };
    Some(
        shared
            .join("anchors")
            .join(format!("{prefix}-{}.json", id.get(..16).unwrap_or(&id))),
    )
}

/// Tệp mốc neo chung cũ `<TsuGuard>\history.anchor.json`: chỉ khi MAC đúng theo khoá của mình (= của chuỗi này) thì
/// chép sang chỗ riêng (nếu chỗ riêng chưa có) rồi xoá. Của bản cài khác (hoặc là mốc neo cạnh lịch sử của
/// `tsuguard.exe` gốc) ⇒ không đụng. Lỗi đọc/ghi ⇒ bỏ qua: không bao giờ chặn việc mở lịch sử.
fn migrate_shared_anchor(shared: &Path, own: &Path, key: &ChainKey) {
    let legacy = FileAnchor(shared.join(ANCHOR));
    let Ok(Some(old)) = legacy.load() else {
        return;
    };
    if !old.authentic(key) {
        return;
    }
    let own = FileAnchor(own.to_path_buf());
    match own.load() {
        Ok(Some(_)) => {}
        Ok(None) => {
            if own.save(&old).is_err() {
                return;
            }
        }
        Err(_) => return,
    }
    let _ = std::fs::remove_file(&legacy.0);
}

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
            let (payload, legacy) = keyfile::expect(&bytes, &plain_header())
                .map_err(|e| format!("{}: {e}", path.display()))?;
            let key = ChainKey::from_slice(payload)
                .ok_or_else(|| format!("tệp khoá {} hỏng", path.display()))?;
            if legacy {
                let encoded = Zeroizing::new(keyfile::encode(&plain_header(), key.expose()));
                let _ = keyfile::write_atomic_private(path, &encoded);
            }
            Ok(key)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let key = ChainKey::generate().map_err(|e| format!("không sinh được khoá: {e}"))?;
            let encoded = Zeroizing::new(keyfile::encode(&plain_header(), key.expose()));
            write_private_new(path, &encoded)?;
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
    fn legacy_blob_and_plain_key_are_upgraded_with_header() -> Result<(), String> {
        let root = temp("header");
        let data = root.join("data");
        let history_path = data.join("history.jsonl");
        // Tệp thô cũ (không tiêu đề) ⇒ đọc được, được nâng định dạng, cùng khoá.
        std::fs::create_dir_all(&data).map_err(|e| e.to_string())?;
        std::fs::write(data.join(PLAIN), [5u8; 32]).map_err(|e| e.to_string())?;
        let plain = open(&data, &data, None, false)?;
        assert_eq!(plain.key.expose(), &[5u8; 32]);
        let text = std::fs::read(data.join(PLAIN)).map_err(|e| e.to_string())?;
        assert!(text.starts_with(b"tsuguard-key v=1 kind=history alg=hmac-sha256 wrap=none\n"));
        history::record_scan(&history_path, &[], &[], 1, &plain.auth())
            .map_err(|e| e.to_string())?;
        // Bọc DPAPI: blob mới có tiêu đề.
        let ps = fake_ps(&root.join("bin"), false).map_err(|e| e.to_string())?;
        let wrapped = open(&data, &data, Some(ps.clone()), false)?;
        let blob = std::fs::read(data.join(BLOB)).map_err(|e| e.to_string())?;
        assert!(blob.starts_with(
            b"tsuguard-key v=1 kind=history alg=hmac-sha256 wrap=dpapi-currentuser\n"
        ));
        // Blob cũ không tiêu đề (dữ liệu thật trước PN) ⇒ mở được, được nâng, chuỗi vẫn kiểm đạt.
        let header_len = blob.iter().position(|&b| b == b'\n').map_or(0, |i| i + 1);
        std::fs::write(data.join(BLOB), blob.get(header_len..).unwrap_or_default())
            .map_err(|e| e.to_string())?;
        let reopened = open(&data, &data, Some(ps.clone()), false)?;
        assert_eq!(reopened.key.expose(), wrapped.key.expose());
        assert_eq!(std::fs::read(data.join(BLOB)).ok(), Some(blob.clone()));
        let (_, integrity) =
            history::load_verified(&history_path, &reopened.auth()).map_err(|e| e.to_string())?;
        assert!(matches!(integrity, Integrity::Ok { .. }), "{integrity:?}");
        // Thuật toán lạ ⇒ lỗi rõ, không tự sinh khoá, rekey cũng từ chối.
        let alien = keyfile::encode(
            &Header::new("history", "hmac-sha3-256", "dpapi-currentuser"),
            blob.get(header_len..).unwrap_or_default(),
        );
        std::fs::write(data.join(BLOB), &alien).map_err(|e| e.to_string())?;
        let err = open(&data, &data, Some(ps.clone()), false)
            .err()
            .unwrap_or_default();
        assert!(err.contains("thuật toán lạ"), "{err}");
        let err = rekey_lost(&data, &data, Some(ps), false, &history_path, 2, "x")
            .err()
            .unwrap_or_default();
        assert!(err.contains("thuật toán lạ"), "{err}");
        assert_eq!(std::fs::read(data.join(BLOB)).ok(), Some(alien));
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
    /// PowerShell giả của "một người dùng Windows" `tag` (4 ký tự): blob của người dùng khác ⇒ lỗi DPAPI thật.
    fn fake_ps_user(dir: &Path, tag: &str) -> std::io::Result<PathBuf> {
        use std::os::unix::fs::PermissionsExt;
        std::fs::create_dir_all(dir)?;
        let path = dir.join("fake-ps.sh");
        let body = format!(
            "printf '%s\\n' 'DIR C:\\fakeappdata'; read op data; \
             if [ \"$op\" = protect ]; then r=$({{ printf {tag}; printf %s \"$data\" | base64 -d; }} | base64 -w0); echo \"OK $r\"; \
             else h=$(printf %s \"$data\" | base64 -d | head -c 4); \
             if [ \"$h\" = {tag} ]; then r=$(printf %s \"$data\" | base64 -d | tail -c +5 | base64 -w0); echo \"OK $r\"; \
             else echo 'ERR MethodInvocationException'; fi; fi"
        );
        std::fs::write(&path, format!("#!/bin/sh\n{body}\n"))?;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700))?;
        Ok(path)
    }

    #[test]
    fn rekey_only_when_old_key_is_really_lost() -> Result<(), String> {
        let root = temp("rekey");
        let data = root.join("data");
        let history_path = data.join("history.jsonl");
        let old_user = fake_ps_user(&root.join("old"), "OLDU").map_err(|e| e.to_string())?;
        let first = open(&data, &data, Some(old_user.clone()), false)?;
        history::record_scan(&history_path, &[], &[], 1, &first.auth())
            .map_err(|e| e.to_string())?;
        // Khoá vẫn mở được ⇒ từ chối.
        let err = rekey_lost(&data, &data, Some(old_user), false, &history_path, 2, "x")
            .err()
            .unwrap_or_default();
        assert!(err.contains("vẫn mở được"), "{err}");
        // Interop hỏng (không trả gì) ⇒ chưa chứng minh mất khoá ⇒ từ chối, blob giữ nguyên.
        let silent = root.join("silent.sh");
        std::fs::write(&silent, "#!/bin/sh\nexit 0\n").map_err(|e| e.to_string())?;
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&silent, std::fs::Permissions::from_mode(0o700))
                .map_err(|e| e.to_string())?;
        }
        let err = rekey_lost(&data, &data, Some(silent), false, &history_path, 2, "x")
            .err()
            .unwrap_or_default();
        assert!(err.contains("không phải của DPAPI"), "{err}");
        assert!(data.join(BLOB).exists());
        // Người dùng Windows mới (cài lại) ⇒ thay khoá được, blob cũ giữ lại, chuỗi kiểm được bằng khoá mới.
        let new_user = fake_ps_user(&root.join("new"), "NEWU").map_err(|e| e.to_string())?;
        assert!(open(&data, &data, Some(new_user.clone()), false).is_err());
        let report = rekey_lost(
            &data,
            &data,
            Some(new_user.clone()),
            false,
            &history_path,
            3,
            "cài lại Windows",
        )?;
        assert_eq!(report.outcome.prior_entries, 1);
        assert!(report.old_blob.exists());
        assert!(report.dpapi_error.contains("MethodInvocationException"));
        let reopened = open(&data, &data, Some(new_user), false)?;
        let (entries, integrity) =
            history::load_verified(&history_path, &reopened.auth()).map_err(|e| e.to_string())?;
        assert!(
            matches!(integrity, Integrity::Ok { entries: 2 }),
            "{integrity:?}"
        );
        assert!(reopened.active_rekey(&entries).is_some());
        Ok(())
    }

    #[test]
    fn rekey_restores_old_blob_when_history_was_tampered() -> Result<(), String> {
        let root = temp("rekey-tamper");
        let data = root.join("data");
        let history_path = data.join("history.jsonl");
        let old_user = fake_ps_user(&root.join("old"), "OLDU").map_err(|e| e.to_string())?;
        let first = open(&data, &data, Some(old_user), false)?;
        history::record_scan(&history_path, &[], &[], 1, &first.auth())
            .map_err(|e| e.to_string())?;
        let text = std::fs::read_to_string(&history_path).map_err(|e| e.to_string())?;
        std::fs::write(&history_path, text.replacen("\"ts\":1", "\"ts\":9", 1))
            .map_err(|e| e.to_string())?;
        let original = std::fs::read(data.join(BLOB)).map_err(|e| e.to_string())?;
        let new_user = fake_ps_user(&root.join("new"), "NEWU").map_err(|e| e.to_string())?;
        let err = rekey_lost(&data, &data, Some(new_user), false, &history_path, 3, "x")
            .err()
            .unwrap_or_default();
        assert!(err.contains("chuỗi băm hỏng"), "{err}");
        assert_eq!(std::fs::read(data.join(BLOB)).ok(), Some(original));
        Ok(())
    }

    #[test]
    fn windows_anchor_path_rieng_tung_ban_cai() {
        let root = temp("anchor-path");
        let shared = root.join("Local/TsuGuard");
        let (a, b) = (root.join("a"), root.join("b"));
        let pa = windows_anchor_path(&shared, &a, "distro-1");
        assert!(
            pa.as_ref()
                .is_some_and(|p| p.starts_with(shared.join("anchors")))
        );
        assert_eq!(
            pa,
            windows_anchor_path(&shared, &a, "distro-1"),
            "ổn định giữa các lần mở"
        );
        assert_ne!(
            pa,
            windows_anchor_path(&shared, &b, "distro-1"),
            "khác thư mục dữ liệu"
        );
        assert_ne!(
            pa,
            windows_anchor_path(&shared, &a, "distro-2"),
            "khác distro WSL"
        );
        assert_ne!(
            pa,
            Some(shared.join(ANCHOR)),
            "không bao giờ là tệp chung cũ"
        );
        // Windows gốc mặc định: thư mục dữ liệu = <TsuGuard> ⇒ mốc neo cạnh lịch sử đã ở phía Windows.
        assert_eq!(windows_anchor_path(&shared, &shared, ""), None);
    }

    /// Sự cố 03/12/2026 (đo mạng Phase PE): một bản cài thứ hai (thư mục dữ liệu khác) ghi đè mốc neo phía Windows dùng
    /// chung ⇒ lịch sử thật bị báo "mốc neo bị sửa (MAC sai)". Hai bản cài ghi xen kẽ phải đều toàn vẹn.
    /// Một bản cài thử: khoá, các nơi lưu mốc neo, tệp lịch sử.
    type Install = (ChainKey, Vec<Box<dyn AnchorStore>>, PathBuf);

    #[test]
    fn hai_ban_cai_ghi_xen_ke_khong_bao_dong_gia() -> Result<(), String> {
        let root = temp("two-installs");
        let shared = root.join("Local/TsuGuard");
        let install = |name: &str, windows: PathBuf| -> Result<Install, String> {
            let data = root.join(name);
            std::fs::create_dir_all(&data).map_err(|e| e.to_string())?;
            let key = ChainKey::generate().map_err(|e| e.to_string())?;
            let anchors: Vec<Box<dyn AnchorStore>> = vec![
                Box::new(FileAnchor(data.join(ANCHOR))),
                Box::new(FileAnchor(windows)),
            ];
            Ok((key, anchors, data.join("history.jsonl")))
        };
        let verify_all = |installs: &[&Install]| -> Result<Vec<Integrity>, String> {
            installs
                .iter()
                .map(|(key, anchors, path)| {
                    history::load_verified(path, &Auth { key, anchors })
                        .map(|(_, i)| i)
                        .map_err(|e| e.to_string())
                })
                .collect()
        };
        let write = |(key, anchors, path): &Install, t: i64| {
            history::record_scan(path, &[], &[], t, &Auth { key, anchors })
                .map_err(|e| e.to_string())
        };

        // Đối chứng: cách cũ (cùng một tệp phía Windows) đúng là gây báo động giả.
        let old_a = install("old-a", shared.join(ANCHOR))?;
        let old_b = install("old-b", shared.join(ANCHOR))?;
        write(&old_a, 1)?;
        write(&old_b, 2)?;
        let before = verify_all(&[&old_a])?;
        assert!(
            matches!(before[0], Integrity::Broken { .. }),
            "đối chứng phải hỏng: {before:?}"
        );

        let a_path = windows_anchor_path(&shared, &root.join("a"), "distro-1").ok_or("a")?;
        let b_path = windows_anchor_path(&shared, &root.join("b"), "distro-2").ok_or("b")?;
        let a = install("a", a_path)?;
        let b = install("b", b_path)?;
        for t in 1..=3 {
            write(&a, t)?;
            write(&b, t)?;
        }
        for integrity in verify_all(&[&a, &b])? {
            assert!(
                matches!(integrity, Integrity::Ok { entries: 3 }),
                "{integrity:?}"
            );
        }
        Ok(())
    }

    #[test]
    fn chuyen_moc_neo_chung_cu_chi_khi_la_cua_minh() -> Result<(), String> {
        use tsuguard_core::history::Anchor;
        let root = temp("migrate-shared");
        let shared = root.join("Local/TsuGuard");
        let legacy = FileAnchor(shared.join(ANCHOR));
        let own = windows_anchor_path(&shared, &root.join("data"), "d").ok_or("own")?;
        let mine = ChainKey::generate().map_err(|e| e.to_string())?;
        let other = ChainKey::generate().map_err(|e| e.to_string())?;

        // Của bản cài khác ⇒ không đụng, không chép.
        let foreign = Anchor::new(&other, 4, "hash-cua-ban-cai-khac");
        legacy.save(&foreign).map_err(|e| e.to_string())?;
        migrate_shared_anchor(&shared, &own, &mine);
        assert_eq!(legacy.load().ok().flatten(), Some(foreign));
        assert!(!own.exists());

        // Của mình ⇒ chép sang chỗ riêng (giữ seq/hash/MAC) rồi xoá tệp chung.
        let ours = Anchor::new(&mine, 7, "hash-cua-minh");
        legacy.save(&ours).map_err(|e| e.to_string())?;
        migrate_shared_anchor(&shared, &own, &mine);
        assert!(!legacy.0.exists());
        assert_eq!(FileAnchor(own.clone()).load().ok().flatten(), Some(ours));

        // Chỗ riêng đã có ⇒ không ghi đè (có thể mới hơn), chỉ dọn tệp chung.
        let stale = Anchor::new(&mine, 2, "hash-cu");
        legacy.save(&stale).map_err(|e| e.to_string())?;
        migrate_shared_anchor(&shared, &own, &mine);
        assert!(!legacy.0.exists());
        assert_eq!(
            FileAnchor(own).load().ok().flatten().map(|a| a.seq),
            Some(7)
        );
        Ok(())
    }
}
