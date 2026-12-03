//! `tsuguard wsl install|uninstall|sync|status` - đặt bản Linux (ELF musl tĩnh đi kèm gói Windows) vào từng bản WSL
//! và cài cổng bên trong (ADR-0011).
//!
//! - Chép bằng **stdin của `wsl.exe`** vào một kịch bản sh cố định chạy dưới quyền người dùng WSL (không qua
//!   `\\wsl.localhost` - ADR-0011 mục 3.3 bổ sung): kịch bản từ chối thư mục đích là liên kết tượng trưng/không thuộc
//!   người dùng, ghi tệp tạm cùng thư mục, kiểm sha256 TRONG WSL rồi mới `chmod 755` + `mv` nguyên tử. Chỉ ghi
//!   `~/.local/bin/tsuguard`; không sudo, không `/usr`.
//! - Kịch bản là hằng, dữ liệu duy nhất truyền vào là sha256 (đã kiểm 64 hex) và đối số `tsuguard` từ danh sách cố định.
//! - Danh sách bản WSL đã cài + mục do chính lệnh này cài: `%LOCALAPPDATA%\TsuGuard\wsl.json`. Gỡ chỉ gỡ đúng các mục
//!   đó (cổng đã cài sẵn bằng bản khác giữ nguyên), gỡ trong WSL lỗi ⇒ KHÔNG xoá ELF (hook còn trỏ tới nó).
//! - Không mạng: ELF lấy từ gói đã cài (`<thư mục tsuguard.exe>\wsl\tsuguard` + `wsl\SHA256`).

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use serde::{Deserialize, Serialize};
use tsuguard_core::hash::sha256_hex;

use crate::paths;

/// Kịch bản chạy trong WSL. `$0` = `tsuguard-wsl`; đối số sau đó do mã Rust kiểm trước.
const PROBE_SCRIPT: &str = r#"printf 'distro=%s\n' "${WSL_DISTRO_NAME:-}"
d="$HOME/.local/bin/tsuguard"
if [ -f "$d" ] && [ ! -L "$d" ]; then printf 'sha256=%s\n' "$(sha256sum < "$d" | cut -d ' ' -f 1)"; fi
if [ -d /run/systemd/system ]; then echo systemd=1; fi
printf 'arch=%s\n' "$(uname -m 2>/dev/null)"
"#;

/// `$1` = sha256 mong đợi; stdin = ELF. In `tsuguard <phiên bản>` khi xong.
const PLACE_SCRIPT: &str = r#"set -eu
umask 077
want=$1
case $want in *[!0-9a-f]*|'') echo 'tsuguard-wsl: sha256 không hợp lệ' >&2; exit 64;; esac
if [ ${#want} -ne 64 ]; then echo 'tsuguard-wsl: sha256 không hợp lệ' >&2; exit 64; fi
if [ -z "${HOME:-}" ] || [ ! -d "$HOME" ]; then echo 'tsuguard-wsl: không có HOME' >&2; exit 65; fi
for d in "$HOME/.local" "$HOME/.local/bin"; do
  if [ -L "$d" ]; then echo "tsuguard-wsl: $d là liên kết tượng trưng - không ghi qua đó" >&2; exit 65; fi
  if [ ! -e "$d" ]; then mkdir -m 755 "$d"; fi
  if [ ! -d "$d" ] || [ ! -O "$d" ]; then echo "tsuguard-wsl: $d không phải thư mục của người dùng hiện tại" >&2; exit 65; fi
done
dst="$HOME/.local/bin/tsuguard"
if [ -L "$dst" ] || { [ -e "$dst" ] && [ ! -f "$dst" ]; }; then echo "tsuguard-wsl: $dst không phải tệp thường - không ghi đè" >&2; exit 65; fi
tmp=$(mktemp "$HOME/.local/bin/.tsuguard.XXXXXX")
trap 'rm -f "$tmp"' EXIT
cat > "$tmp"
got=$(sha256sum < "$tmp" | cut -d ' ' -f 1)
if [ "$got" != "$want" ]; then echo "tsuguard-wsl: sha256 lệch sau khi chép ($got)" >&2; exit 66; fi
chmod 755 "$tmp"
mv -f "$tmp" "$dst"
trap - EXIT
got=$(sha256sum < "$dst" | cut -d ' ' -f 1)
if [ "$got" != "$want" ]; then echo "tsuguard-wsl: sha256 lệch sau khi đặt ($got)" >&2; exit 66; fi
"$dst" --version
"#;

/// `$1` = sha256 đã cài (rỗng = không kiểm). In `removed` | `absent` | `modified <sha>` (mã 67).
const REMOVE_SCRIPT: &str = r#"set -eu
dst="$HOME/.local/bin/tsuguard"
if [ -L "$dst" ]; then echo "tsuguard-wsl: $dst là liên kết tượng trưng - không xoá" >&2; exit 65; fi
if [ ! -e "$dst" ]; then echo absent; exit 0; fi
if [ ! -f "$dst" ]; then echo "tsuguard-wsl: $dst không phải tệp thường" >&2; exit 65; fi
got=$(sha256sum < "$dst" | cut -d ' ' -f 1)
if [ -n "$1" ] && [ "$got" != "$1" ]; then echo "modified $got"; exit 67; fi
rm -f "$dst"
echo removed
"#;

/// Chạy bản đã đặt với đối số (từ danh sách cố định). `XDG_RUNTIME_DIR` như phiên đăng nhập để `systemctl --user` chạy.
const RUN_SCRIPT: &str = r#": "${XDG_RUNTIME_DIR:=/run/user/$(id -u)}"; export XDG_RUNTIME_DIR
exec "$HOME/.local/bin/tsuguard" "$@"
"#;

const RESTART_SCRIPT: &str = r#": "${XDG_RUNTIME_DIR:=/run/user/$(id -u)}"; export XDG_RUNTIME_DIR
if [ -d /run/systemd/system ]; then systemctl --user try-restart tsuguard.service; fi
"#;

const MAX_ELF: u64 = 64 * 1024 * 1024;

pub struct Output {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

impl Output {
    fn ok(&self) -> bool {
        self.code == Some(0)
    }

    /// Dòng lỗi ngắn gọn để báo (stderr, không có thì stdout).
    fn reason(&self) -> String {
        let text = if self.stderr.trim().is_empty() {
            &self.stdout
        } else {
            &self.stderr
        };
        let text = text.trim();
        let code = self
            .code
            .map_or_else(|| "bị dừng".to_owned(), |c| format!("mã {c}"));
        if text.is_empty() {
            code
        } else {
            format!("{text} ({code})")
        }
    }
}

/// Cách chạy một kịch bản trong một bản WSL (thật: `wsl.exe`; test: `sh` cục bộ).
pub trait Runner {
    fn run(
        &self,
        distro: &str,
        script: &str,
        args: &[&str],
        stdin: Option<&[u8]>,
    ) -> Result<Output, String>;
    fn list(&self) -> Result<Vec<String>, String>;
    fn default_distro(&self) -> Result<String, String>;
}

/// Chạy `cmd`, ghi `stdin` ở luồng riêng (ELF vài MB - tránh kẹt khi tiến trình con cũng ghi ra).
fn spawn_with_stdin(mut cmd: Command, stdin: Option<&[u8]>) -> Result<Output, String> {
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    cmd.stdin(if stdin.is_some() {
        Stdio::piped()
    } else {
        Stdio::null()
    });
    let mut child = cmd.spawn().map_err(|e| format!("không chạy được: {e}"))?;
    let out = std::thread::scope(|scope| {
        if let (Some(data), Some(mut pipe)) = (stdin, child.stdin.take()) {
            scope.spawn(move || {
                let _ = pipe.write_all(data);
            });
        }
        child.wait_with_output()
    })
    .map_err(|e| e.to_string())?;
    Ok(Output {
        code: out.status.code(),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    })
}

/// `wsl.exe` của hệ thống (đường dẫn tuyệt đối, không tra PATH).
pub struct WslExe;

impl WslExe {
    fn command() -> Command {
        let root = std::env::var_os("SystemRoot")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
        let mut cmd = Command::new(root.join("System32").join("wsl.exe"));
        // Đầu ra của chính wsl.exe (danh sách, lỗi) bằng UTF-8 thay vì UTF-16.
        cmd.env("WSL_UTF8", "1");
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        cmd
    }
}

impl Runner for WslExe {
    fn run(
        &self,
        distro: &str,
        script: &str,
        args: &[&str],
        stdin: Option<&[u8]>,
    ) -> Result<Output, String> {
        let mut cmd = Self::command();
        cmd.args([
            "--distribution",
            distro,
            "--cd",
            "~",
            "--exec",
            "sh",
            "-c",
            script,
            "tsuguard-wsl",
        ]);
        cmd.args(args);
        spawn_with_stdin(cmd, stdin).map_err(|e| format!("wsl.exe ({distro}): {e}"))
    }

    fn list(&self) -> Result<Vec<String>, String> {
        let out = Self::command()
            .args(["--list", "--quiet"])
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("không chạy được wsl.exe: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "wsl.exe --list lỗi: {}",
                decode_wsl_output(&out.stdout).trim()
            ));
        }
        Ok(parse_distro_list(&decode_wsl_output(&out.stdout)))
    }

    fn default_distro(&self) -> Result<String, String> {
        let mut cmd = Self::command();
        cmd.args([
            "--cd",
            "~",
            "--exec",
            "sh",
            "-c",
            r#"printf %s "${WSL_DISTRO_NAME:-}""#,
        ]);
        let out = spawn_with_stdin(cmd, None)?;
        let name = out.stdout.trim().to_owned();
        if out.ok() && valid_distro(&name) {
            Ok(name)
        } else {
            Err(format!(
                "không xác định được bản WSL mặc định: {}",
                out.reason()
            ))
        }
    }
}

/// `wsl.exe` cũ bỏ qua `WSL_UTF8` và in UTF-16LE (có/không BOM) ⇒ nhận cả hai.
pub fn decode_wsl_output(bytes: &[u8]) -> String {
    let utf16 = bytes.starts_with(&[0xFF, 0xFE])
        || (bytes.len() >= 2 && bytes.chunks(2).take(16).any(|c| c.len() == 2 && c[1] == 0));
    if utf16 {
        let body = bytes.strip_prefix(&[0xFF, 0xFE]).unwrap_or(bytes);
        let units: Vec<u16> = body
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .collect();
        String::from_utf16_lossy(&units)
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    }
}

pub fn parse_distro_list(text: &str) -> Vec<String> {
    text.lines()
        .map(|l| l.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}' || c == '\0'))
        .filter(|l| valid_distro(l))
        .map(str::to_owned)
        .collect()
}

/// Tên bản WSL hợp lệ (chữ, số, `-_.`) - không bao giờ là một tham số của `wsl.exe`.
pub fn valid_distro(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && !name.starts_with(['-', '.'])
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
}

/// Bản WSL "thiết bị" của ứng dụng khác - `--all` bỏ qua (chọn rõ bằng `--distro` vẫn được).
fn appliance(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.starts_with("docker-desktop") || n.starts_with("rancher-desktop")
}

fn valid_sha(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Tệp `SHA256` kiểu `sha256sum`: token đầu, 64 hex.
pub fn parse_sha_file(text: &str) -> Option<String> {
    let token = text.split_whitespace().next()?.to_ascii_lowercase();
    valid_sha(&token).then_some(token)
}

pub struct Payload {
    pub bytes: Vec<u8>,
    pub sha256: String,
    pub source: PathBuf,
    /// Kiến trúc theo `uname -m` mà ELF này chạy được (đọc từ header ELF).
    pub arch: &'static str,
}

/// Kiến trúc (tên theo `uname -m`) của ELF 64 bit little-endian; `None` = không phải ELF Linux mà Tsu Guard dựng.
pub fn elf_arch(bytes: &[u8]) -> Option<&'static str> {
    // e_ident: magic, EI_CLASS = 2 (64 bit), EI_DATA = 1 (LE); e_machine ở byte 18-19.
    if bytes.len() < 20 || !bytes.starts_with(b"\x7fELF") || bytes[4] != 2 || bytes[5] != 1 {
        return None;
    }
    match u16::from_le_bytes([bytes[18], bytes[19]]) {
        0x3E => Some("x86_64"),
        0xB7 => Some("aarch64"),
        _ => None,
    }
}

/// ELF đi kèm gói: `<thư mục tsuguard.exe>\wsl\tsuguard` + `wsl\SHA256` (bắt buộc khớp). `--elf` (bản dev): kiểm `SHA256`
/// cạnh tệp nếu có.
fn load_payload(elf: Option<&Path>) -> Result<Payload, String> {
    let (path, sha_required) = match elf {
        Some(p) => (p.to_path_buf(), false),
        None => {
            let exe = tsuguard_agent::paths::current_exe()
                .map_err(|e| format!("không xác định được thư mục tsuguard: {e}"))?;
            let dir = exe.parent().ok_or("tsuguard.exe không có thư mục cha")?;
            (dir.join("wsl").join("tsuguard"), true)
        }
    };
    let meta = std::fs::metadata(&path).map_err(|e| {
        format!(
            "không đọc được bản WSL {} ({e}) - gói cài thiếu thư mục wsl\\? Bản dev: --elf ĐƯỜNG_DẪN",
            path.display()
        )
    })?;
    if !meta.is_file() || meta.len() > MAX_ELF {
        return Err(format!("{}: không phải tệp ELF hợp lệ", path.display()));
    }
    let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    if !bytes.starts_with(b"\x7fELF") {
        return Err(format!("{}: không phải tệp ELF", path.display()));
    }
    let arch = elf_arch(&bytes).ok_or_else(|| {
        format!(
            "{}: ELF không phải x86_64/aarch64 64 bit little-endian",
            path.display()
        )
    })?;
    let sha256 = sha256_hex(&bytes);
    let sha_file = path.with_file_name("SHA256");
    match std::fs::read_to_string(&sha_file) {
        Ok(text) => {
            let declared = parse_sha_file(&text)
                .ok_or_else(|| format!("{}: không có sha256 hợp lệ", sha_file.display()))?;
            if declared != sha256 {
                return Err(format!(
                    "{} lệch sha256 đã khai trong {} - gói cài bị hỏng hoặc bị sửa, KHÔNG đặt vào WSL",
                    path.display(),
                    sha_file.display()
                ));
            }
        }
        Err(_) if !sha_required => {}
        Err(e) => return Err(format!("{}: {e}", sha_file.display())),
    }
    Ok(Payload {
        bytes,
        sha256,
        source: path,
        arch,
    })
}

#[derive(Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Registry {
    pub version: u32,
    pub distros: BTreeMap<String, Entry>,
}

#[derive(Debug, Default, Serialize, Deserialize, PartialEq, Clone)]
pub struct Entry {
    pub sha256: String,
    pub version: String,
    pub installed: i64,
    /// Mục do `wsl install` cài (theo `tsuguard install --status` trước/sau) - gỡ chỉ gỡ đúng các mục này.
    pub components: Vec<String>,
}

const COMPONENTS: [(&str, &[&str]); 6] = [
    ("git", &["--git"]),
    ("claude", &["--claude"]),
    ("daemon", &["--daemon"]),
    ("shell-bash", &["--shell", "bash"]),
    ("shell-zsh", &["--shell", "zsh"]),
    ("shell-pwsh", &["--shell", "pwsh"]),
];

fn load_registry(path: &Path) -> Result<Registry, String> {
    match std::fs::read(path) {
        Ok(b) => {
            let r: Registry = serde_json::from_slice(&b)
                .map_err(|e| format!("{}: JSON không hợp lệ ({e})", path.display()))?;
            if r.version != 1 {
                return Err(format!(
                    "{}: phiên bản {} không hỗ trợ",
                    path.display(),
                    r.version
                ));
            }
            Ok(r)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Registry {
            version: 1,
            distros: BTreeMap::new(),
        }),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

fn save_registry(path: &Path, r: &Registry) -> Result<(), String> {
    let mut data = serde_json::to_vec_pretty(r).map_err(|e| e.to_string())?;
    data.push(b'\n');
    paths::write_private_atomic(path, &data).map_err(|e| format!("{}: {e}", path.display()))
}

#[derive(Debug, Default, PartialEq)]
pub struct Probe {
    pub distro: String,
    pub sha256: Option<String>,
    pub systemd: bool,
    /// `uname -m` trong bản WSL (rỗng = không biết).
    pub arch: String,
}

pub fn parse_probe(text: &str) -> Probe {
    let mut p = Probe::default();
    for line in text.lines() {
        match line.split_once('=') {
            Some(("distro", v)) => p.distro = v.trim().to_owned(),
            Some(("sha256", v)) if valid_sha(v.trim()) => p.sha256 = Some(v.trim().to_owned()),
            Some(("systemd", "1")) => p.systemd = true,
            Some(("arch", v)) => p.arch = v.trim().to_owned(),
            _ => {}
        }
    }
    p
}

pub struct Ctx<'a> {
    pub runner: &'a dyn Runner,
    pub registry: PathBuf,
    pub now: i64,
}

impl Ctx<'_> {
    fn probe(&self, distro: &str) -> Result<Probe, String> {
        let out = self.runner.run(distro, PROBE_SCRIPT, &[], None)?;
        if !out.ok() {
            return Err(format!(
                "{distro}: không chạy được trong WSL: {}",
                out.reason()
            ));
        }
        Ok(parse_probe(&out.stdout))
    }

    /// Bản WSL khác kiến trúc của ELF trong gói (vd. Windows 11 ARM, distro `aarch64`) ⇒ bỏ qua, báo rõ thay vì để
    /// `Exec format error` (một target x64 - `docs/vi/PHAT-TRIEN.md` mục 1).
    fn check_arch(distro: &str, probe: &Probe, payload: &Payload) -> Result<(), String> {
        if probe.arch == payload.arch {
            return Ok(());
        }
        let arch = if probe.arch.is_empty() {
            "không xác định"
        } else {
            probe.arch.as_str()
        };
        Err(format!(
            "{distro}: bản WSL chạy kiến trúc {arch}, gói này chỉ có bản {} ⇒ bỏ qua, không đặt gì (chưa hỗ trợ {arch}).",
            payload.arch
        ))
    }

    /// Đặt ELF; trả dòng `tsuguard <phiên bản>` mà bản vừa đặt in ra.
    fn place(&self, distro: &str, payload: &Payload) -> Result<String, String> {
        let out = self.runner.run(
            distro,
            PLACE_SCRIPT,
            &[&payload.sha256],
            Some(&payload.bytes),
        )?;
        if !out.ok() {
            return Err(format!(
                "{distro}: không đặt được ~/.local/bin/tsuguard: {}",
                out.reason()
            ));
        }
        let version = out
            .stdout
            .lines()
            .last()
            .unwrap_or_default()
            .trim()
            .to_owned();
        if !version.starts_with("tsuguard ") {
            return Err(format!(
                "{distro}: bản vừa đặt không chạy được (`--version` in {version:?})"
            ));
        }
        Ok(version)
    }

    fn tsuguard(&self, distro: &str, args: &[&str]) -> Result<Output, String> {
        self.runner.run(distro, RUN_SCRIPT, args, None)
    }

    fn active(&self, distro: &str) -> Result<Vec<String>, String> {
        let out = self.tsuguard(distro, &["install", "--status", "--json"])?;
        if !out.ok() {
            return Err(format!("{distro}: install --status lỗi: {}", out.reason()));
        }
        let v: serde_json::Value = serde_json::from_str(out.stdout.trim())
            .map_err(|e| format!("{distro}: install --status không phải JSON ({e})"))?;
        Ok(v.get("active")
            .and_then(serde_json::Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(serde_json::Value::as_str)
                    .filter(|c| COMPONENTS.iter().any(|(k, _)| k == c))
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default())
    }

    /// Trả các dòng báo cáo; `Err` = bản WSL này thất bại.
    pub fn install(
        &self,
        distro: &str,
        payload: &Payload,
        report: &mut Vec<String>,
    ) -> Result<(), String> {
        let probe = self.probe(distro)?;
        Self::check_arch(distro, &probe, payload)?;
        let version = self.place(distro, payload)?;
        let expected = format!("tsuguard {}", env!("CARGO_PKG_VERSION"));
        report.push(format!(
            "{distro}: đã đặt ~/.local/bin/tsuguard ({version}, sha256 {}…, kiểm trong WSL khớp).",
            &payload.sha256[..16]
        ));
        if version != expected {
            report.push(format!(
                "{distro}: ⚠️  bản WSL ({version}) khác bản Windows ({expected})."
            ));
        }
        let mut reg = load_registry(&self.registry)?;
        let mut entry = reg.distros.get(distro).cloned().unwrap_or_default();
        entry.sha256.clone_from(&payload.sha256);
        entry.version = version.trim_start_matches("tsuguard ").to_owned();
        entry.installed = self.now;
        reg.distros.insert(distro.to_owned(), entry.clone());
        // Ghi ngay sau khi đặt: cài cổng lỗi giữa chừng vẫn gỡ được.
        save_registry(&self.registry, &reg)?;

        let before = self.active(distro)?;
        let mut steps: Vec<&[&str]> = vec![&["install", "--claude"], &["install", "--git"]];
        if probe.systemd {
            steps.push(&["install", "--daemon"]);
        } else {
            report.push(format!(
                "{distro}: bản WSL không chạy systemd ⇒ không cài daemon (S4/S8). Bật: `[boot]` + `systemd=true` trong /etc/wsl.conf, `wsl.exe --shutdown`, rồi `tsuguard.exe wsl install --distro {distro}`."
            ));
        }
        let mut failed = Vec::new();
        for args in steps {
            let out = self.tsuguard(distro, args)?;
            for line in out.stdout.lines().filter(|l| !l.trim().is_empty()) {
                report.push(format!("{distro}: {line}"));
            }
            if !out.ok() {
                report.push(format!("{distro}: ❌ {}", out.reason()));
                failed.push(args[1]);
            }
        }
        let after = self.active(distro)?;
        for c in after {
            if !before.contains(&c) && !entry.components.contains(&c) {
                entry.components.push(c);
            }
        }
        reg.distros.insert(distro.to_owned(), entry);
        save_registry(&self.registry, &reg)?;
        if failed.is_empty() {
            Ok(())
        } else {
            Err(format!("{distro}: chưa cài được {}", failed.join(", ")))
        }
    }

    pub fn uninstall(&self, distro: &str, report: &mut Vec<String>) -> Result<(), String> {
        let mut reg = load_registry(&self.registry)?;
        let Some(entry) = reg.distros.get(distro).cloned() else {
            return Err(format!(
                "{distro}: không có trong danh sách đã cài ({})",
                self.registry.display()
            ));
        };
        let probe = self.probe(distro)?;
        if !entry.components.is_empty() {
            if probe.sha256.is_none() {
                return Err(format!(
                    "{distro}: ~/.local/bin/tsuguard không còn ⇒ không gỡ được cổng ({}) bằng nó. Gỡ tay trong WSL: `tsuguard uninstall` bằng bản khác, rồi chạy lại.",
                    entry.components.join(", ")
                ));
            }
            let mut args = vec!["uninstall"];
            for c in &entry.components {
                if let Some((_, flags)) = COMPONENTS.iter().find(|(k, _)| k == c) {
                    args.extend_from_slice(flags);
                }
            }
            let out = self.tsuguard(distro, &args)?;
            for line in out.stdout.lines().filter(|l| !l.trim().is_empty()) {
                report.push(format!("{distro}: {line}"));
            }
            if !out.ok() {
                return Err(format!(
                    "{distro}: gỡ trong WSL lỗi ⇒ GIỮ ~/.local/bin/tsuguard (hook còn trỏ tới nó): {}",
                    out.reason()
                ));
            }
        }
        let out = self
            .runner
            .run(distro, REMOVE_SCRIPT, &[&entry.sha256], None)?;
        match (out.code, out.stdout.trim()) {
            (Some(0), "removed") => report.push(format!("{distro}: đã xoá ~/.local/bin/tsuguard.")),
            (Some(0), "absent") => report.push(format!("{distro}: ~/.local/bin/tsuguard đã không còn.")),
            (Some(67), _) => report.push(format!(
                "{distro}: ⚠️  ~/.local/bin/tsuguard đã bị thay sau khi cài (sha256 lệch) ⇒ giữ nguyên, không xoá tệp không phải của Tsu Guard."
            )),
            _ => return Err(format!("{distro}: không xoá được ELF: {}", out.reason())),
        }
        reg.distros.remove(distro);
        save_registry(&self.registry, &reg)?;
        Ok(())
    }

    pub fn sync(
        &self,
        distro: &str,
        payload: &Payload,
        report: &mut Vec<String>,
    ) -> Result<(), String> {
        let mut reg = load_registry(&self.registry)?;
        let Some(mut entry) = reg.distros.get(distro).cloned() else {
            return Err(format!("{distro}: không có trong danh sách đã cài"));
        };
        let probe = self.probe(distro)?;
        Self::check_arch(distro, &probe, payload)?;
        if probe.sha256.as_deref() == Some(payload.sha256.as_str()) {
            report.push(format!("{distro}: đã đúng bản trong gói (giữ nguyên)."));
        } else {
            if probe.sha256.as_deref().is_some_and(|s| s != entry.sha256) {
                return Err(format!(
                    "{distro}: ~/.local/bin/tsuguard đã bị thay sau khi cài (sha256 lệch) ⇒ không ghi đè. Kiểm tra tệp đó; muốn Tsu Guard quản lý lại: xoá nó rồi `wsl install --distro {distro}`."
                ));
            }
            let version = self.place(distro, payload)?;
            report.push(format!(
                "{distro}: đã cập nhật ~/.local/bin/tsuguard ⇒ {version}."
            ));
            entry.sha256.clone_from(&payload.sha256);
            entry.version = version.trim_start_matches("tsuguard ").to_owned();
            entry.installed = self.now;
            if entry.components.iter().any(|c| c == "daemon") {
                let out = self.runner.run(distro, RESTART_SCRIPT, &[], None)?;
                report.push(if out.ok() {
                    format!("{distro}: đã khởi động lại daemon.")
                } else {
                    format!(
                        "{distro}: ⚠️  không khởi động lại được daemon: {}",
                        out.reason()
                    )
                });
            }
            reg.distros.insert(distro.to_owned(), entry);
            save_registry(&self.registry, &reg)?;
        }
        Ok(())
    }
}

struct Opts {
    distros: Vec<String>,
    all: bool,
    elf: Option<PathBuf>,
}

fn parse(args: &[String]) -> Result<Opts, String> {
    let mut o = Opts {
        distros: Vec::new(),
        all: false,
        elf: None,
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--distro" | "-d" => {
                let d = it.next().ok_or("--distro cần tên bản WSL")?;
                if !valid_distro(d) {
                    return Err(format!("tên bản WSL không hợp lệ: {d}"));
                }
                if !o.distros.contains(d) {
                    o.distros.push(d.clone());
                }
            }
            "--all" => o.all = true,
            "--elf" => o.elf = Some(PathBuf::from(it.next().ok_or("--elf cần đường dẫn")?)),
            s => return Err(format!("tuỳ chọn không hợp lệ: {s}")),
        }
    }
    if o.all && !o.distros.is_empty() {
        return Err("--all và --distro không dùng cùng nhau".into());
    }
    Ok(o)
}

pub const USAGE: &str = "cách dùng: tsuguard wsl install [--distro TÊN]... [--all] [--elf ĐƯỜNG_DẪN] | uninstall [--distro TÊN]... | sync [--elf ĐƯỜNG_DẪN] | status";

pub fn run(args: &[String]) -> Result<ExitCode, String> {
    if !cfg!(windows) {
        return Err("`wsl` chỉ chạy trên Windows (tsuguard.exe). Trong WSL dùng `tsuguard install --git --claude --daemon`.".into());
    }
    let ctx = Ctx {
        runner: &WslExe,
        registry: paths::data_dir().join("wsl.json"),
        now: jiff::Timestamp::now().as_second(),
    };
    let sub = args.first().map(String::as_str).ok_or(USAGE)?;
    let o = parse(&args[1..])?;
    let installed = ctx.runner.list()?;
    let mut report = Vec::new();
    let mut errors = Vec::new();
    match sub {
        "install" => {
            let payload = load_payload(o.elf.as_deref())?;
            report.push(format!(
                "Bản WSL: {} (sha256 {}).",
                payload.source.display(),
                payload.sha256
            ));
            let targets = if o.all {
                installed
                    .iter()
                    .filter(|d| !appliance(d))
                    .cloned()
                    .collect()
            } else if o.distros.is_empty() {
                vec![ctx.runner.default_distro()?]
            } else {
                o.distros.clone()
            };
            for d in &targets {
                if !installed.contains(d) {
                    errors.push(format!("{d}: không có bản WSL này (wsl.exe --list)"));
                    continue;
                }
                if let Err(e) = ctx.install(d, &payload, &mut report) {
                    errors.push(e);
                }
            }
        }
        "uninstall" | "sync" => {
            let mut reg = load_registry(&ctx.registry)?;
            let targets: Vec<String> = if o.distros.is_empty() {
                reg.distros.keys().cloned().collect()
            } else {
                o.distros.clone()
            };
            // Bản WSL đã bị gỡ khỏi Windows ⇒ chỉ bỏ khỏi danh sách.
            let gone: Vec<String> = targets
                .iter()
                .filter(|d| !installed.contains(d) && reg.distros.contains_key(*d))
                .cloned()
                .collect();
            for d in &gone {
                reg.distros.remove(d);
                report.push(format!("{d}: bản WSL không còn ⇒ bỏ khỏi danh sách."));
            }
            if !gone.is_empty() {
                save_registry(&ctx.registry, &reg)?;
            }
            let payload = if sub == "sync" {
                Some(load_payload(o.elf.as_deref())?)
            } else {
                None
            };
            for d in targets.iter().filter(|d| !gone.contains(d)) {
                let r = match &payload {
                    Some(p) => ctx.sync(d, p, &mut report),
                    None => ctx.uninstall(d, &mut report),
                };
                if let Err(e) = r {
                    errors.push(e);
                }
            }
            if targets.is_empty() {
                report.push(format!(
                    "Chưa cài vào bản WSL nào ({}).",
                    ctx.registry.display()
                ));
            }
        }
        "status" => {
            let reg = load_registry(&ctx.registry)?;
            let payload = load_payload(o.elf.as_deref()).ok();
            let default = ctx.runner.default_distro().ok();
            for d in &installed {
                let mark = if default.as_deref() == Some(d.as_str()) {
                    " (mặc định)"
                } else {
                    ""
                };
                let line = match reg.distros.get(d) {
                    None => "chưa cài".to_owned(),
                    Some(e) => match ctx.probe(d) {
                        Ok(p) if p.sha256.as_deref() == Some(e.sha256.as_str()) => {
                            let fresh = match &payload {
                                Some(pl) if pl.sha256 == e.sha256 => ", đúng bản trong gói",
                                Some(_) => ", khác bản trong gói ⇒ `tsuguard.exe wsl sync`",
                                None => "",
                            };
                            format!("đã cài {} [{}]{fresh}", e.version, e.components.join(", "))
                        }
                        Ok(p) if p.sha256.is_none() => {
                            "đã đăng ký nhưng ~/.local/bin/tsuguard không còn".to_owned()
                        }
                        Ok(_) => {
                            "⚠️  ~/.local/bin/tsuguard bị thay sau khi cài (sha256 lệch)".to_owned()
                        }
                        Err(e) => format!("không kiểm được: {e}"),
                    },
                };
                report.push(format!("{d}{mark}: {line}"));
            }
        }
        _ => return Err(USAGE.into()),
    }
    for line in &report {
        println!("{line}");
    }
    for e in &errors {
        eprintln!("tsuguard: {e}");
    }
    Ok(if errors.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(2)
    })
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static N: AtomicUsize = AtomicUsize::new(0);

    struct Tmp(PathBuf);
    impl Tmp {
        fn new() -> Result<Self, String> {
            let p = std::env::temp_dir().join(format!(
                "tsuguard-wsl-{}-{}",
                std::process::id(),
                N.fetch_add(1, Ordering::Relaxed)
            ));
            let _ = std::fs::remove_dir_all(&p);
            std::fs::create_dir_all(p.join("home")).map_err(|e| e.to_string())?;
            Ok(Self(p))
        }
        fn home(&self) -> PathBuf {
            self.0.join("home")
        }
    }
    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// "Bản WSL" giả: `sh` cục bộ với HOME riêng. Không bao giờ khởi động lại daemon thật của máy chạy test.
    struct Local {
        home: PathBuf,
    }

    impl Runner for Local {
        fn run(
            &self,
            _d: &str,
            script: &str,
            args: &[&str],
            stdin: Option<&[u8]>,
        ) -> Result<Output, String> {
            if script == RESTART_SCRIPT {
                return Ok(Output {
                    code: Some(0),
                    stdout: String::new(),
                    stderr: String::new(),
                });
            }
            let mut cmd = Command::new("sh");
            cmd.arg("-c").arg(script).arg("tsuguard-wsl").args(args);
            cmd.env("HOME", &self.home).env_remove("WSL_DISTRO_NAME");
            spawn_with_stdin(cmd, stdin)
        }
        fn list(&self) -> Result<Vec<String>, String> {
            Ok(vec!["Thu".into()])
        }
        fn default_distro(&self) -> Result<String, String> {
            Ok("Thu".into())
        }
    }

    /// "ELF" giả: kịch bản sh mô phỏng `tsuguard --version|install|uninstall` (trạng thái ở ~/state).
    fn fake_elf(version: &str) -> Vec<u8> {
        r#"#!/bin/sh
case "$1" in
--version) echo 'tsuguard {V}';;
install)
  if [ "$2" = --status ]; then printf '{"active":[%s]}\n' "$(cat "$HOME/state" 2>/dev/null)"; exit 0; fi
  echo "cài $2"
  n="\"${2#--}\""
  s=$(cat "$HOME/state" 2>/dev/null || true)
  case "$s" in *"$n"*) ;; '') printf '%s' "$n" > "$HOME/state";; *) printf '%s' "$s,$n" > "$HOME/state";; esac;;
uninstall) echo "gỡ $*" >> "$HOME/uninstalled"; : > "$HOME/state";;
esac
"#
        .replace("{V}", version)
        .into_bytes()
    }

    fn payload(bytes: Vec<u8>) -> Payload {
        Payload {
            sha256: sha256_hex(&bytes),
            bytes,
            source: PathBuf::from("/x"),
            arch: std::env::consts::ARCH,
        }
    }

    #[test]
    fn decodes_wsl_list_utf16_and_utf8() {
        let mut utf16 = vec![0xFF, 0xFE];
        for u in "Ubuntu\r\nUbuntu-24.04\r\ndocker-desktop\r\n\r\n".encode_utf16() {
            utf16.extend_from_slice(&u.to_le_bytes());
        }
        let list = parse_distro_list(&decode_wsl_output(&utf16));
        assert_eq!(list, ["Ubuntu", "Ubuntu-24.04", "docker-desktop"]);
        assert_eq!(
            parse_distro_list(&decode_wsl_output(b"Debian\nkali-linux\n")),
            ["Debian", "kali-linux"]
        );
        assert!(appliance("docker-desktop-data") && !appliance("Ubuntu"));
    }

    #[test]
    fn distro_names_never_look_like_options() {
        for ok in ["Ubuntu", "Ubuntu-24.04", "my_distro"] {
            assert!(valid_distro(ok), "{ok}");
        }
        for bad in [
            "", "-u", "--exec", "a b", "a;b", "Ubuntu\"", ".hidden", "x/y",
        ] {
            assert!(!valid_distro(bad), "{bad}");
        }
    }

    #[test]
    fn sha_file_and_probe() {
        let h = "a".repeat(64);
        assert_eq!(
            parse_sha_file(&format!("{}  tsuguard\n", h.to_uppercase())),
            Some(h.clone())
        );
        assert_eq!(parse_sha_file("abc tsuguard"), None);
        let p = parse_probe(&format!(
            "distro=Ubuntu\nsha256={h}\nsystemd=1\narch=aarch64\n"
        ));
        assert_eq!(
            p,
            Probe {
                distro: "Ubuntu".into(),
                sha256: Some(h),
                systemd: true,
                arch: "aarch64".into(),
            }
        );
        assert_eq!(parse_probe("sha256=rác\n").sha256, None);
    }

    #[test]
    fn place_checks_sha_and_refuses_symlinks() -> Result<(), String> {
        let t = Tmp::new()?;
        let r = Local { home: t.home() };
        let p = payload(fake_elf("9.9.9"));
        let ok = r.run("Thu", PLACE_SCRIPT, &[&p.sha256], Some(&p.bytes))?;
        assert!(ok.ok(), "{}", ok.reason());
        assert_eq!(ok.stdout.trim(), "tsuguard 9.9.9");
        let dst = t.home().join(".local/bin/tsuguard");
        assert_eq!(std::fs::read(&dst).map_err(|e| e.to_string())?, p.bytes);
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&dst)
            .map_err(|e| e.to_string())?
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o755);

        // sha256 sai ⇒ không thay bản đang có, không để tệp tạm.
        let bad = r.run(
            "Thu",
            PLACE_SCRIPT,
            &[&"0".repeat(64)],
            Some(b"\x7fELF khac"),
        )?;
        assert_eq!(bad.code, Some(66), "{}", bad.reason());
        assert_eq!(std::fs::read(&dst).map_err(|e| e.to_string())?, p.bytes);
        let leftovers = std::fs::read_dir(t.home().join(".local/bin"))
            .map_err(|e| e.to_string())?
            .count();
        assert_eq!(leftovers, 1);
        // Đối số không phải hex ⇒ từ chối trước khi ghi gì.
        let inj = r.run("Thu", PLACE_SCRIPT, &["$(touch x)"], Some(b""))?;
        assert_eq!(inj.code, Some(64));

        // ~/.local/bin là liên kết tượng trưng ⇒ từ chối (không ghi qua nó).
        let t2 = Tmp::new()?;
        let elsewhere = t2.0.join("elsewhere");
        std::fs::create_dir_all(&elsewhere).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(t2.home().join(".local")).map_err(|e| e.to_string())?;
        std::os::unix::fs::symlink(&elsewhere, t2.home().join(".local/bin"))
            .map_err(|e| e.to_string())?;
        let r2 = Local { home: t2.home() };
        let out = r2.run("Thu", PLACE_SCRIPT, &[&p.sha256], Some(&p.bytes))?;
        assert_eq!(out.code, Some(65), "{}", out.reason());
        assert_eq!(
            std::fs::read_dir(&elsewhere)
                .map_err(|e| e.to_string())?
                .count(),
            0
        );

        // Đích là liên kết tượng trưng ⇒ từ chối.
        let t3 = Tmp::new()?;
        std::fs::create_dir_all(t3.home().join(".local/bin")).map_err(|e| e.to_string())?;
        std::os::unix::fs::symlink("/bin/sh", t3.home().join(".local/bin/tsuguard"))
            .map_err(|e| e.to_string())?;
        let out =
            Local { home: t3.home() }.run("Thu", PLACE_SCRIPT, &[&p.sha256], Some(&p.bytes))?;
        assert_eq!(out.code, Some(65), "{}", out.reason());
        Ok(())
    }

    #[test]
    fn install_then_uninstall_only_removes_own_components() -> Result<(), String> {
        let t = Tmp::new()?;
        let r = Local { home: t.home() };
        // Cổng git đã cài từ trước bằng bản khác ⇒ không phải của `wsl install`.
        std::fs::write(t.home().join("state"), "\"git\"").map_err(|e| e.to_string())?;
        let ctx = Ctx {
            runner: &r,
            registry: t.0.join("wsl.json"),
            now: 1,
        };
        let p = payload(fake_elf(env!("CARGO_PKG_VERSION")));
        let mut report = Vec::new();
        ctx.install("Thu", &p, &mut report)?;
        let reg = load_registry(&ctx.registry)?;
        let e = reg.distros.get("Thu").ok_or("thiếu mục")?;
        // PROBE đọc /run/systemd/system của máy chạy test: có systemd ⇒ daemon cũng được cài.
        let systemd = Path::new("/run/systemd/system").is_dir();
        let want: &[&str] = if systemd {
            &["claude", "daemon"]
        } else {
            &["claude"]
        };
        assert_eq!(e.components, want, "{report:?}");
        assert_eq!(e.sha256, p.sha256);
        assert_eq!(
            report.iter().any(|l| l.contains("không chạy systemd")),
            !systemd,
            "{report:?}"
        );

        // sync cùng bản ⇒ giữ nguyên; bản mới ⇒ thay.
        ctx.sync("Thu", &p, &mut report)?;
        let p2 = payload(fake_elf("9.9.9"));
        ctx.sync("Thu", &p2, &mut report)?;
        assert_eq!(
            load_registry(&ctx.registry)?.distros["Thu"].version,
            "9.9.9"
        );

        ctx.uninstall("Thu", &mut report)?;
        let log =
            std::fs::read_to_string(t.home().join("uninstalled")).map_err(|e| e.to_string())?;
        let want = if systemd {
            "gỡ uninstall --claude --daemon"
        } else {
            "gỡ uninstall --claude"
        };
        assert_eq!(log.trim(), want);
        assert!(!t.home().join(".local/bin/tsuguard").exists());
        assert!(load_registry(&ctx.registry)?.distros.is_empty());
        Ok(())
    }

    #[test]
    fn uninstall_keeps_replaced_binary_and_sync_refuses() -> Result<(), String> {
        let t = Tmp::new()?;
        let r = Local { home: t.home() };
        let ctx = Ctx {
            runner: &r,
            registry: t.0.join("wsl.json"),
            now: 1,
        };
        let p = payload(fake_elf(env!("CARGO_PKG_VERSION")));
        let mut report = Vec::new();
        ctx.install("Thu", &p, &mut report)?;
        let dst = t.home().join(".local/bin/tsuguard");
        let mut other = fake_elf("0.0.1");
        other.extend_from_slice(b"# nguoi dung thay\n");
        std::fs::write(&dst, &other).map_err(|e| e.to_string())?;
        assert!(
            ctx.sync("Thu", &payload(fake_elf("9.9.9")), &mut report)
                .is_err()
        );
        ctx.uninstall("Thu", &mut report)?;
        assert_eq!(
            std::fs::read(&dst).map_err(|e| e.to_string())?,
            other,
            "{report:?}"
        );
        Ok(())
    }

    #[test]
    fn payload_requires_matching_sha_file() -> Result<(), String> {
        let t = Tmp::new()?;
        let elf = t.0.join("tsuguard");
        let bytes = elf_header(0x3E);
        std::fs::write(&elf, &bytes).map_err(|e| e.to_string())?;
        assert_eq!(load_payload(Some(&elf))?.arch, "x86_64");
        std::fs::write(
            t.0.join("SHA256"),
            format!("{}  tsuguard\n", "b".repeat(64)),
        )
        .map_err(|e| e.to_string())?;
        assert!(load_payload(Some(&elf)).is_err_and(|e| e.contains("lệch")));
        std::fs::write(
            t.0.join("SHA256"),
            format!("{}  tsuguard\n", sha256_hex(&bytes)),
        )
        .map_err(|e| e.to_string())?;
        assert!(load_payload(Some(&elf)).is_ok());
        let not_elf = t.0.join("x.sh");
        std::fs::write(&not_elf, b"#!/bin/sh").map_err(|e| e.to_string())?;
        assert!(load_payload(Some(&not_elf)).is_err());
        // ELF của kiến trúc khác (RISC-V) ⇒ từ chối ngay khi nạp.
        let other = t.0.join("riscv");
        std::fs::write(&other, elf_header(0xF3)).map_err(|e| e.to_string())?;
        assert!(load_payload(Some(&other)).is_err_and(|e| e.contains("x86_64/aarch64")));
        Ok(())
    }

    /// Header ELF64 LE tối thiểu với `e_machine` cho trước.
    fn elf_header(machine: u16) -> Vec<u8> {
        let mut b = b"\x7fELF\x02\x01\x01".to_vec();
        b.resize(18, 0);
        b.extend_from_slice(&machine.to_le_bytes());
        b.extend_from_slice(b" payload");
        b
    }

    #[test]
    fn elf_arch_reads_machine() {
        assert_eq!(elf_arch(&elf_header(0x3E)), Some("x86_64"));
        assert_eq!(elf_arch(&elf_header(0xB7)), Some("aarch64"));
        assert_eq!(elf_arch(&elf_header(0x28)), None); // ARM 32 bit
        let mut be = elf_header(0x3E);
        be[5] = 2; // big-endian
        assert_eq!(elf_arch(&be), None);
        let mut ia32 = elf_header(0x3E);
        ia32[4] = 1; // ELF32
        assert_eq!(elf_arch(&ia32), None);
        assert_eq!(elf_arch(b"\x7fELF"), None);
    }

    #[test]
    fn other_arch_distro_is_skipped_without_placing() -> Result<(), String> {
        let t = Tmp::new()?;
        let r = Local { home: t.home() };
        let ctx = Ctx {
            runner: &r,
            registry: t.0.join("wsl.json"),
            now: 1,
        };
        let mut p = payload(fake_elf(env!("CARGO_PKG_VERSION")));
        // Gói dựng cho kiến trúc khác máy chạy test (mô phỏng Windows ARM: distro aarch64, gói x86_64).
        p.arch = if std::env::consts::ARCH == "x86_64" {
            "aarch64"
        } else {
            "x86_64"
        };
        let mut report = Vec::new();
        let e = ctx
            .install("Thu", &p, &mut report)
            .err()
            .ok_or("install phải từ chối")?;
        assert!(e.contains("chưa hỗ trợ") && e.contains(p.arch), "{e}");
        assert!(!t.home().join(".local/bin/tsuguard").exists());
        assert!(!t.0.join("wsl.json").exists(), "không ghi danh sách");

        // Đã cài đúng kiến trúc rồi gói đổi kiến trúc ⇒ sync từ chối, giữ bản đang chạy.
        let good = payload(fake_elf(env!("CARGO_PKG_VERSION")));
        ctx.install("Thu", &good, &mut report)?;
        let e = ctx
            .sync("Thu", &p, &mut report)
            .err()
            .ok_or("sync phải từ chối")?;
        assert!(e.contains("chưa hỗ trợ"), "{e}");
        assert_eq!(
            std::fs::read(t.home().join(".local/bin/tsuguard")).map_err(|e| e.to_string())?,
            good.bytes
        );
        Ok(())
    }
}
