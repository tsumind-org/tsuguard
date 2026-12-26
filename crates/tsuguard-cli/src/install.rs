//! `tsuguard install|uninstall [--git] [--claude] [--dry-run] [--git-bin GIT]` (ADR-0005, PLAN mục 2).
//!
//! - Trước khi sửa tệp của bên thứ ba: sao lưu nguyên byte + sha256 vào `$TSUGUARD_HOME/backups/`, ghi
//!   `$TSUGUARD_HOME/install-log.jsonl`.
//! - Gỡ: nếu tệp vẫn đúng sha256 ngay sau khi cài ⇒ trả lại bản sao lưu **đúng từng byte** (tệp ban đầu không có ⇒
//!   xoá). Người dùng đã sửa sau khi cài ⇒ chỉ gỡ phần của Tsu Guard, báo lệch, giữ bản sao lưu.
//! - Git: chỉ khối `[hook "tsuguard"]`, không đụng `core.hooksPath`; Git < 2.54 ⇒ từ chối (Git cũ bỏ qua im lặng).
//! - Shell (S3/S5, `--shell bash|zsh|pwsh`): một khối có đánh dấu trong `~/.bashrc`, `${ZDOTDIR:-~}/.zshrc` hoặc
//!   `$PROFILE`, nạp `tsuguard shell init`. Không bao giờ cài khi không chọn rõ (đọc mọi dòng lệnh - PRIVACY.md).
//! - Daemon (`--daemon`, Linux/WSL): unit `systemd --user` `tsuguard.service` + `enable --now`; gỡ ⇒ `disable --now` rồi
//!   khôi phục như mọi tệp khác. `tsuguard.exe wsl install` gọi lệnh này trong từng bản WSL (ADR-0011).
//! - `--status [--json]`: các mục đang cài theo nhật ký (`tsuguard.exe wsl` dùng để chỉ gỡ đúng phần mình đã cài).

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use serde_json::{Map, Value, json};
use tsuguard_core::hash::sha256_hex;

use crate::paths;
use crate::shell::Shell;

pub const MIN_GIT: (u32, u32) = (2, 54);
const CLAUDE_PRE: &str = "Bash|PowerShell|Write|Edit|MultiEdit|NotebookEdit";
/// Quét đầu ra (`claude_input::has_scanned_output`) + công cụ ghi tệp (nhận cảnh báo của daemon ngay sau khi sửa).
const CLAUDE_POST: &str = "Bash|PowerShell|BashOutput|TaskOutput|Read|Grep|WebFetch|Write|Edit|MultiEdit|NotebookEdit|mcp__.*";
/// Sự kiện Tsu Guard đăng ký. Bản trước PT1 chỉ có `PreToolUse` + `UserPromptSubmit` ⇒ `install --claude` thêm phần thiếu.
const CLAUDE_EVENTS: [(&str, Option<&str>); 5] = [
    ("PreToolUse", Some(CLAUDE_PRE)),
    ("UserPromptSubmit", None),
    ("PostToolUse", Some(CLAUDE_POST)),
    ("PostToolUseFailure", Some(CLAUDE_POST)),
    ("SessionStart", None),
];

struct Opts {
    git: bool,
    claude: bool,
    daemon: bool,
    /// Không chọn mục nào ⇒ mặc định `--git --claude` (gỡ không cờ: gỡ cả daemon + shell đang cài).
    defaulted: bool,
    shells: Vec<Shell>,
    /// Tệp khởi động shell thay cho mặc định (chỉ khi chọn đúng một shell).
    rc: Option<PathBuf>,
    dry_run: bool,
    git_bin: String,
}

fn parse(args: &[String]) -> Result<Opts, String> {
    let mut o = Opts {
        git: false,
        claude: false,
        daemon: false,
        defaulted: false,
        shells: Vec::new(),
        rc: None,
        dry_run: false,
        git_bin: "git".into(),
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--git" => o.git = true,
            "--claude" => o.claude = true,
            "--daemon" => o.daemon = true,
            "--shell" => {
                for name in it.next().ok_or("--shell cần bash|zsh|pwsh")?.split(',') {
                    let sh = Shell::parse(name.trim())
                        .ok_or_else(|| format!("shell không hỗ trợ: {name} (bash|zsh|pwsh)"))?;
                    if !o.shells.contains(&sh) {
                        o.shells.push(sh);
                    }
                }
            }
            "--rc" => o.rc = Some(PathBuf::from(it.next().ok_or("--rc cần đường dẫn tệp")?)),
            "--dry-run" => o.dry_run = true,
            "--git-bin" => o.git_bin = it.next().ok_or("--git-bin cần đường dẫn")?.clone(),
            s => return Err(format!("tuỳ chọn không hợp lệ: {s}")),
        }
    }
    if o.rc.is_some() && o.shells.len() != 1 {
        return Err("--rc chỉ dùng cùng đúng một --shell".into());
    }
    if !o.git && !o.claude && !o.daemon && o.shells.is_empty() {
        o.git = true;
        o.claude = true;
        o.defaulted = true;
    }
    Ok(o)
}

/// Lệnh gọi lại chính tệp thực thi này (đường dẫn tuyệt đối, trích dẫn kiểu sh). Windows: dấu `/` (`C:/a/tsuguard.exe`)
/// chạy được cả trong `sh` của Git for Windows lẫn PowerShell/cmd.
fn self_command(sub: &str) -> Result<String, String> {
    let exe = tsuguard_agent::paths::current_exe()
        .map_err(|e| format!("không xác định được đường dẫn tsuguard: {e}"))?;
    let mut s = exe.display().to_string();
    if cfg!(windows) {
        s = s.replace('\\', "/");
    }
    Ok(format!("'{}' {sub}", s.replace('\'', "'\\''")))
}

/// "git version 2.56.1" / "git version 2.56.1.windows.1" ⇒ (2, 56).
pub fn parse_git_version(text: &str) -> Option<(u32, u32)> {
    let v = text.split_whitespace().nth(2)?;
    let mut p = v.split('.');
    Some((p.next()?.parse().ok()?, p.next()?.parse().ok()?))
}

fn git(bin: &str, args: &[&str]) -> Result<String, String> {
    let out = Command::new(bin)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("không chạy được {bin}: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git {} lỗi: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn home() -> PathBuf {
    tsuguard_agent::paths::home_dir()
}

/// Tệp mà `git config --global` sẽ ghi (theo đúng thứ tự của Git).
pub fn global_gitconfig() -> PathBuf {
    if let Some(p) = std::env::var_os("GIT_CONFIG_GLOBAL") {
        return PathBuf::from(p);
    }
    let dot = home().join(".gitconfig");
    if dot.exists() {
        return dot;
    }
    let xdg = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(".config"))
        .join("git/config");
    if xdg.exists() { xdg } else { dot }
}

pub fn claude_settings() -> PathBuf {
    std::env::var_os("CLAUDE_CONFIG_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(".claude"))
        .join("settings.json")
}

fn log_path() -> PathBuf {
    paths::data_dir().join("install-log.jsonl")
}

fn read_opt(p: &Path) -> Result<Option<Vec<u8>>, String> {
    match std::fs::read(p) {
        Ok(b) => Ok(Some(b)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", p.display())),
    }
}

/// Ghi nguyên tử (tệp tạm cùng thư mục + rename), giữ quyền tệp cũ.
fn write_atomic(p: &Path, data: &[u8]) -> Result<(), String> {
    let dir = p.parent().ok_or("đường dẫn không có thư mục cha")?;
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let tmp = dir.join(format!(
        ".{}.tsuguard-tmp",
        p.file_name().and_then(|n| n.to_str()).unwrap_or("x")
    ));
    std::fs::write(&tmp, data).map_err(|e| format!("{}: {e}", tmp.display()))?;
    if let Ok(m) = std::fs::metadata(p) {
        let _ = std::fs::set_permissions(&tmp, m.permissions());
    }
    std::fs::rename(&tmp, p).map_err(|e| format!("{}: {e}", p.display()))
}

/// Mục nhật ký cài đặt còn hiệu lực (chưa gỡ) của `target`.
pub fn active_install(target: &str) -> Result<Option<Value>, String> {
    let text = match std::fs::read_to_string(log_path()) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    let mut active = None;
    for line in text.lines() {
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if v.get("target").and_then(Value::as_str) != Some(target) {
            continue;
        }
        match v.get("action").and_then(Value::as_str) {
            Some("install") => active = Some(v),
            Some("uninstall") => active = None,
            _ => {}
        }
    }
    Ok(active)
}

fn log(entry: Value) -> Result<(), String> {
    paths::append_private(&log_path(), &entry.to_string())
        .map_err(|e| format!("{}: {e}", log_path().display()))
}

fn now() -> String {
    jiff::Timestamp::now().to_string()
}

/// Sao lưu tệp (nếu có), trả (có tồn tại, sha256 trước, đường dẫn bản sao lưu).
fn backup(target: &str, file: &Path) -> Result<(bool, String, String), String> {
    let before = read_opt(file)?;
    let sha = before.as_deref().map(sha256_hex).unwrap_or_default();
    let mut backup_path = String::new();
    if let Some(b) = &before {
        let dir = paths::data_dir().join("backups");
        paths::create_private_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let stamp = jiff::Timestamp::now().as_millisecond();
        let p = dir.join(format!("{target}-{stamp}.bak"));
        let mut o = std::fs::OpenOptions::new();
        o.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
        let mut f = o.open(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        std::io::Write::write_all(&mut f, b).map_err(|e| e.to_string())?;
        backup_path = p.display().to_string();
    }
    Ok((before.is_some(), sha, backup_path))
}

// ---------------------------------------------------------------- Git

fn install_git(o: &Opts) -> Result<String, String> {
    let ver_text = git(&o.git_bin, &["--version"])?;
    let ver = parse_git_version(&ver_text)
        .ok_or_else(|| format!("không đọc được phiên bản Git: {}", ver_text.trim()))?;
    if ver < MIN_GIT {
        return Err(format!(
            "Git {}.{} < 2.54: CỔNG GIT CHƯA BẢO VỆ. Git cũ bỏ qua [hook] im lặng nên Tsu Guard không cài. Nâng Git (Ubuntu/WSL: sudo add-apt-repository ppa:git-core/ppa && sudo apt install git) rồi chạy lại.",
            ver.0, ver.1
        ));
    }
    let file = global_gitconfig();
    let fs = file.display().to_string();
    let cmd = self_command("hook git")?;
    let existing = git(
        &o.git_bin,
        &["config", "--file", &fs, "--get", "hook.tsuguard.command"],
    )
    .ok();
    if existing.is_some() {
        if active_install("git")?.is_some() {
            return Ok(format!("Cổng Git: đã cài trong {fs} (giữ nguyên)."));
        }
        return Err(format!(
            "{fs} đã có [hook \"tsuguard\"] nhưng không có trong nhật ký cài đặt - không ghi đè. Xem lại tệp rồi xoá khối đó nếu muốn cài lại."
        ));
    }
    if o.dry_run {
        return Ok(format!(
            "[dry-run] sẽ thêm vào {fs}:\n[hook \"tsuguard\"]\n\tcommand = {cmd}\n\tevent = pre-commit\n\tevent = pre-push"
        ));
    }
    let (existed, sha_before, backup_path) = backup("git", &file)?;
    let run = |args: &[&str]| -> Result<String, String> {
        let mut full = vec!["config", "--file", fs.as_str()];
        full.extend_from_slice(args);
        git(&o.git_bin, &full)
    };
    let applied = run(&["hook.tsuguard.command", &cmd])
        .and_then(|_| run(&["--add", "hook.tsuguard.event", "pre-commit"]))
        .and_then(|_| run(&["--add", "hook.tsuguard.event", "pre-push"]));
    // Tự kiểm: Git phải thấy hook (ngoài repo cũng chạy được).
    let check = applied.and_then(|_| {
        let out = Command::new(&o.git_bin)
            .args(["hook", "list", "pre-commit"])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .map_err(|e| e.to_string())?;
        if String::from_utf8_lossy(&out.stdout)
            .lines()
            .any(|l| l.trim_end().ends_with("tsuguard"))
        {
            Ok(())
        } else {
            Err("tự kiểm thất bại: `git hook list pre-commit` không thấy tsuguard".into())
        }
    });
    if let Err(e) = check {
        // Hoàn tác: trả lại đúng bản cũ.
        match std::fs::read(&backup_path) {
            Ok(b) if existed => write_atomic(&file, &b)?,
            _ if !existed => {
                let _ = std::fs::remove_file(&file);
            }
            _ => {}
        }
        return Err(format!("{e}. Đã hoàn tác {fs}."));
    }
    let after = read_opt(&file)?.unwrap_or_default();
    log(json!({
        "ts": now(), "action": "install", "target": "git", "file": fs, "existed": existed,
        "sha256_before": sha_before, "sha256_after": sha256_hex(&after), "backup": backup_path,
        "command": cmd,
    }))?;
    Ok(format!(
        "Cổng Git: đã cài vào {fs} (Git {}.{}); tự kiểm `git hook list pre-commit` thấy tsuguard. Tắt riêng một repo: git config hook.tsuguard.enabled false",
        ver.0, ver.1
    ))
}

// ---------------------------------------------------------------- Claude Code

fn is_ours(hook: &Value) -> bool {
    hook.get("command")
        .and_then(Value::as_str)
        .is_some_and(|c| c.contains("tsuguard") && c.ends_with(" hook claude"))
}

fn group_is_ours(group: &Value) -> bool {
    group
        .get("hooks")
        .and_then(Value::as_array)
        .is_some_and(|hs| hs.iter().any(is_ours))
}

/// Lệnh hook của Tsu Guard đang có trong `settings.json`.
fn our_command(v: &Value) -> Option<String> {
    v.get("hooks")?
        .as_object()?
        .values()
        .filter_map(Value::as_array)
        .flatten()
        .filter_map(|g| g.get("hooks")?.as_array())
        .flatten()
        .find(|h| is_ours(h))?
        .get("command")?
        .as_str()
        .map(str::to_owned)
}

/// Thêm mục hook của Tsu Guard còn thiếu (không đụng mục khác).
pub fn add_claude_hooks(settings: &mut Value, command: &str) -> Result<(), String> {
    let root = settings
        .as_object_mut()
        .ok_or("settings.json không phải object JSON")?;
    let hooks = root
        .entry("hooks")
        .or_insert_with(|| Value::Object(Map::new()));
    let hooks = hooks
        .as_object_mut()
        .ok_or("\"hooks\" trong settings.json không phải object")?;
    let entry = |matcher: Option<&str>| {
        let mut m = Map::new();
        if let Some(x) = matcher {
            m.insert("matcher".into(), json!(x));
        }
        m.insert(
            "hooks".into(),
            json!([{ "type": "command", "command": command, "timeout": 30 }]),
        );
        Value::Object(m)
    };
    for (event, matcher) in CLAUDE_EVENTS {
        let list = hooks
            .entry(event)
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .ok_or_else(|| format!("\"hooks.{event}\" không phải mảng"))?;
        let mut ours = list.iter_mut().filter(|g| group_is_ours(g)).peekable();
        if ours.peek().is_none() {
            list.push(entry(matcher));
            continue;
        }
        // Nhóm chỉ chứa hook của Tsu Guard: đưa bộ lọc công cụ về bản hiện hành. Nhóm dùng chung: không đụng.
        for g in ours {
            let alone = g["hooks"].as_array().is_some_and(|h| h.len() == 1);
            if let (true, Some(m)) = (alone, matcher) {
                g["matcher"] = json!(m);
            }
        }
    }
    Ok(())
}

/// Gỡ đúng các mục của Tsu Guard; dọn mảng/đối tượng rỗng do việc gỡ để lại.
pub fn remove_claude_hooks(settings: &mut Value) {
    let Some(root) = settings.as_object_mut() else {
        return;
    };
    let Some(hooks) = root.get_mut("hooks").and_then(Value::as_object_mut) else {
        return;
    };
    for list in hooks.values_mut() {
        if let Some(groups) = list.as_array_mut() {
            for g in groups.iter_mut() {
                if let Some(hs) = g.get_mut("hooks").and_then(Value::as_array_mut) {
                    hs.retain(|h| !is_ours(h));
                }
            }
            groups.retain(|g| {
                g.get("hooks")
                    .and_then(Value::as_array)
                    .is_none_or(|hs| !hs.is_empty())
            });
        }
    }
    hooks.retain(|_, v| v.as_array().is_none_or(|a| !a.is_empty()));
    if hooks.is_empty() {
        root.remove("hooks");
    }
}

fn to_pretty(v: &Value) -> Result<Vec<u8>, String> {
    let mut s = serde_json::to_vec_pretty(v).map_err(|e| e.to_string())?;
    s.push(b'\n');
    Ok(s)
}

fn install_claude(o: &Opts) -> Result<String, String> {
    let file = claude_settings();
    let fs = file.display().to_string();
    let before = read_opt(&file)?;
    let mut v: Value = match &before {
        Some(b) if !b.iter().all(u8::is_ascii_whitespace) => serde_json::from_slice(b)
            .map_err(|e| format!("{fs}: JSON không hợp lệ ({e}) - không sửa"))?,
        _ => json!({}),
    };
    if let Some(cmd) = our_command(&v) {
        let Some(active) = active_install("claude")? else {
            return Err(format!(
                "{fs} đã có hook tsuguard nhưng không có trong nhật ký cài đặt - không ghi đè."
            ));
        };
        return upgrade_claude(o, &file, before.as_deref(), v, &cmd, active);
    }
    let cmd = self_command("hook claude")?;
    add_claude_hooks(&mut v, &cmd)?;
    let data = to_pretty(&v)?;
    if o.dry_run {
        // Chỉ in phần thêm vào: settings.json có thể chứa "env" với khoá bí mật - không bao giờ in cả tệp.
        let mut added = json!({});
        add_claude_hooks(&mut added, &cmd)?;
        let part = serde_json::to_string_pretty(&added).map_err(|e| e.to_string())?;
        return Ok(format!(
            "[dry-run] sẽ thêm vào {fs} (mục khác giữ nguyên):\n{part}"
        ));
    }
    let (existed, sha_before, backup_path) = backup("claude", &file)?;
    write_atomic(&file, &data)?;
    log(json!({
        "ts": now(), "action": "install", "target": "claude", "file": fs, "existed": existed,
        "sha256_before": sha_before, "sha256_after": sha256_hex(&data), "backup": backup_path,
        "command": cmd,
    }))?;
    Ok(format!(
        "Hook Claude Code: đã thêm {} vào {fs}; hook sẵn có (noleak-guard...) giữ nguyên. Mở lại phiên Claude Code để nạp.",
        CLAUDE_EVENTS.map(|(e, _)| e).join(", ")
    ))
}

/// Hook đã cài bởi bản cũ: thêm sự kiện còn thiếu, giữ nguyên lệnh đang dùng. Gỡ về sau vẫn đúng: tệp chưa bị sửa từ lúc
/// cài ⇒ giữ mốc và bản sao lưu GỐC (gỡ trả lại đúng từng byte); đã bị sửa ⇒ để trống `sha256_after` nên gỡ chỉ bỏ phần
/// của Tsu Guard.
fn upgrade_claude(
    o: &Opts,
    file: &Path,
    before: Option<&[u8]>,
    mut v: Value,
    cmd: &str,
    mut active: Value,
) -> Result<String, String> {
    let fs = file.display().to_string();
    let old = v.clone();
    add_claude_hooks(&mut v, cmd)?;
    if v == old {
        return Ok(format!("Hook Claude Code: đã cài trong {fs} (giữ nguyên)."));
    }
    let events = CLAUDE_EVENTS.map(|(e, _)| e).join(", ");
    if o.dry_run {
        return Ok(format!(
            "[dry-run] sẽ nâng hook Claude Code trong {fs} lên đủ sự kiện: {events} (mục khác giữ nguyên)."
        ));
    }
    let data = to_pretty(&v)?;
    let untouched = before.map(sha256_hex).as_deref() == active["sha256_after"].as_str();
    let mut note = String::new();
    if !untouched {
        // Người dùng đã sửa từ lần cài: bản sao lưu gốc không có phần sửa đó.
        let (_, _, copy) = backup("claude", file)?;
        note = format!(" Bản trước khi nâng: {copy}.");
    }
    write_atomic(file, &data)?;
    active["ts"] = json!(now());
    active["sha256_after"] = json!(if untouched {
        sha256_hex(&data)
    } else {
        String::new()
    });
    log(active)?;
    Ok(format!(
        "Hook Claude Code: đã nâng trong {fs} lên đủ sự kiện: {events}; bộ lọc công cụ của nhóm Tsu Guard về mặc định.{note} Mở lại phiên Claude Code để nạp."
    ))
}

// ---------------------------------------------------------------- Shell (S3/S5)

const SHELL_BEGIN: &str = "# >>> tsuguard shell";
const SHELL_END: &str = "# <<< tsuguard shell <<<";

fn shell_rc(sh: Shell, o: &Opts) -> Result<PathBuf, String> {
    if let Some(rc) = &o.rc {
        return Ok(rc.clone());
    }
    match sh {
        Shell::Bash => Ok(home().join(".bashrc")),
        Shell::Zsh => Ok(std::env::var_os("ZDOTDIR")
            .map(PathBuf::from)
            .unwrap_or_else(home)
            .join(".zshrc")),
        Shell::Pwsh => {
            let candidates: &[&str] = if cfg!(windows) {
                &["pwsh", "powershell"]
            } else {
                &["pwsh"]
            };
            for exe in candidates {
                let out = Command::new(exe)
                    .args([
                        "-NoLogo",
                        "-NoProfile",
                        "-NonInteractive",
                        "-Command",
                        "$PROFILE.CurrentUserCurrentHost",
                    ])
                    .stdin(Stdio::null())
                    .stderr(Stdio::null())
                    .output();
                if let Ok(out) = out {
                    let p = String::from_utf8_lossy(&out.stdout).trim().to_owned();
                    if out.status.success() && !p.is_empty() {
                        return Ok(PathBuf::from(p));
                    }
                }
            }
            Err("không tìm thấy PowerShell để hỏi $PROFILE - chỉ rõ tệp bằng --rc".into())
        }
    }
}

/// Khối nạp tích hợp shell (có đánh dấu để gỡ được khi tệp đã bị sửa).
pub fn shell_block(sh: Shell, exe: &str) -> String {
    let q = sh.quote(exe);
    let body = match sh {
        Shell::Bash | Shell::Zsh => {
            format!(
                "if [ -x {q} ]; then eval \"$({q} shell init {})\"; fi",
                sh.key()
            )
        }
        Shell::Pwsh => format!(
            "if (Test-Path -LiteralPath {q}) {{ (& {q} shell init pwsh) -join \"`n\" | Invoke-Expression }}"
        ),
    };
    format!(
        "{SHELL_BEGIN} (S3/S5, PRIVACY.md) - gỡ: tsuguard uninstall --shell {} >>>\n{body}\n{SHELL_END}\n",
        sh.key()
    )
}

/// Bỏ khối của Tsu Guard (kể cả dòng trống ngay trước do lúc cài thêm vào).
pub fn remove_shell_block(text: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    let mut inside = false;
    for line in text.split_inclusive('\n') {
        if !inside && line.starts_with(SHELL_BEGIN) {
            inside = true;
            if out.last().is_some_and(|l| l.trim().is_empty()) {
                out.pop();
            }
            continue;
        }
        if inside {
            if line.starts_with(SHELL_END) {
                inside = false;
            }
            continue;
        }
        out.push(line);
    }
    out.concat()
}

fn install_shell(sh: Shell, o: &Opts) -> Result<String, String> {
    let target = format!("shell-{}", sh.key());
    let file = shell_rc(sh, o)?;
    let fs = file.display().to_string();
    let before = read_opt(&file)?;
    let text = String::from_utf8(before.clone().unwrap_or_default())
        .map_err(|_| format!("{fs}: không phải UTF-8 - không sửa"))?;
    if text.lines().any(|l| l.starts_with(SHELL_BEGIN)) {
        if active_install(&target)?.is_some() {
            return Ok(format!(
                "Shell {}: đã cài trong {fs} (giữ nguyên).",
                sh.key()
            ));
        }
        return Err(format!(
            "{fs} đã có khối tsuguard nhưng không có trong nhật ký cài đặt - không ghi đè."
        ));
    }
    let exe = crate::shell::self_exe()?;
    let block = shell_block(sh, &exe);
    if o.dry_run {
        return Ok(format!("[dry-run] sẽ thêm vào cuối {fs}:\n{block}"));
    }
    let mut data = text;
    if !data.is_empty() {
        if !data.ends_with('\n') {
            data.push('\n');
        }
        data.push('\n');
    }
    data.push_str(&block);
    let (existed, sha_before, backup_path) = backup(&target, &file)?;
    write_atomic(&file, data.as_bytes())?;
    log(json!({
        "ts": now(), "action": "install", "target": target, "file": fs, "existed": existed,
        "sha256_before": sha_before, "sha256_after": sha256_hex(data.as_bytes()), "backup": backup_path,
    }))?;
    Ok(format!(
        "Shell {}: đã thêm khối nạp vào {fs}. Mở shell mới để có hiệu lực. Dòng lệnh có secret sẽ bị cảnh báo + giữ khỏi lịch sử; \
         npm/pnpm/yarn/cargo publish, docker push, gh release upload|create được kiểm trước khi chạy. Tắt tạm: TSUGUARD_SHELL=off.",
        sh.key()
    ))
}

// ---------------------------------------------------------------- Daemon (systemd --user)

const UNIT_NAME: &str = "tsuguard.service";

fn systemd_unit_path() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| home().join(".config"))
        .join("systemd/user")
        .join(UNIT_NAME)
}

/// Cách `sd_booted()` kiểm: hệ thống khởi động bằng systemd (bản WSL bật `[boot] systemd=true`).
fn systemd_running() -> bool {
    Path::new("/run/systemd/system").is_dir()
}

fn systemctl(args: &[&str]) -> Result<(), String> {
    let out = Command::new("systemctl")
        .arg("--user")
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("không chạy được systemctl: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "systemctl --user {} lỗi: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

fn install_daemon(o: &Opts) -> Result<String, String> {
    if !cfg!(target_os = "linux") {
        return Err("--daemon chỉ dùng trên Linux/WSL (systemd --user)".into());
    }
    let file = systemd_unit_path();
    let fs = file.display().to_string();
    if read_opt(&file)?.is_some() {
        if active_install("daemon")?.is_some() {
            return Ok(format!("Daemon: đã cài {fs} (giữ nguyên)."));
        }
        return Err(format!(
            "{fs} đã có nhưng không có trong nhật ký cài đặt (unit tự viết?) - không ghi đè. Xoá tệp đó nếu muốn Tsu Guard quản lý."
        ));
    }
    let exe = tsuguard_agent::paths::current_exe()
        .map_err(|e| format!("không xác định được đường dẫn tsuguard: {e}"))?;
    let unit = tsuguard_agent::daemon::unit(&exe);
    if o.dry_run {
        return Ok(format!("[dry-run] sẽ ghi {fs}:\n{unit}"));
    }
    let (existed, sha_before, backup_path) = backup("daemon", &file)?;
    write_atomic(&file, unit.as_bytes())?;
    log(json!({
        "ts": now(), "action": "install", "target": "daemon", "file": fs, "existed": existed,
        "sha256_before": sha_before, "sha256_after": sha256_hex(unit.as_bytes()), "backup": backup_path,
    }))?;
    if !systemd_running() {
        return Ok(format!(
            "Daemon: đã ghi {fs} nhưng hệ thống không chạy systemd ⇒ daemon CHƯA tự chạy. Bật: thêm `[boot]` + `systemd=true` vào /etc/wsl.conf, chạy `wsl.exe --shutdown`, rồi `systemctl --user enable --now {UNIT_NAME}`."
        ));
    }
    systemctl(&["daemon-reload"])?;
    systemctl(&["enable", "--now", UNIT_NAME])?;
    Ok(format!(
        "Daemon: đã ghi {fs} và bật `systemctl --user enable --now {UNIT_NAME}` (S4 theo dõi project_roots, S8 định kỳ)."
    ))
}

/// Tắt unit trước khi gỡ tệp (lỗi bỏ qua: unit có thể chưa từng chạy).
fn stop_daemon() {
    if systemd_running() {
        let _ = systemctl(&["disable", "--now", UNIT_NAME]);
    }
}

const TARGETS: [&str; 6] = [
    "git",
    "claude",
    "daemon",
    "shell-bash",
    "shell-zsh",
    "shell-pwsh",
];

/// `install --status [--json]`: mục đang cài theo nhật ký.
fn status(json_out: bool) -> Result<ExitCode, String> {
    let mut active = Vec::new();
    for t in TARGETS {
        if let Some(entry) = active_install(t)? {
            let file = entry
                .get("file")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            active.push((t, file));
        }
    }
    if json_out {
        let names: Vec<&str> = active.iter().map(|(t, _)| *t).collect();
        println!("{}", json!({ "active": names }));
    } else if active.is_empty() {
        println!("Chưa cài mục nào (nhật ký {}).", log_path().display());
    } else {
        for (t, file) in &active {
            println!("{t}\t{file}");
        }
    }
    Ok(ExitCode::SUCCESS)
}

// ---------------------------------------------------------------- Gỡ

fn uninstall_target(target: &str, o: &Opts) -> Result<String, String> {
    let Some(entry) = active_install(target)? else {
        return Ok(format!(
            "{target}: chưa cài (không có trong nhật ký) - không làm gì."
        ));
    };
    let get = |k: &str| {
        entry
            .get(k)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let file = PathBuf::from(get("file"));
    let fs = file.display().to_string();
    let existed = entry
        .get("existed")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let (sha_before, sha_after, backup_path) =
        (get("sha256_before"), get("sha256_after"), get("backup"));
    let current = read_opt(&file)?;
    let current_sha = current.as_deref().map(sha256_hex).unwrap_or_default();
    let untouched = current.is_some() && current_sha == sha_after;
    if o.dry_run {
        return Ok(if untouched {
            format!("[dry-run] {fs}: chưa bị sửa sau khi cài ⇒ sẽ trả lại bản gốc đúng từng byte.")
        } else {
            format!(
                "[dry-run] {fs}: đã đổi sau khi cài ⇒ sẽ chỉ gỡ phần của Tsu Guard, giữ bản sao lưu {backup_path}."
            )
        });
    }
    let report = if untouched {
        if existed {
            let b = std::fs::read(&backup_path)
                .map_err(|e| format!("bản sao lưu {backup_path}: {e}"))?;
            if sha256_hex(&b) != sha_before {
                return Err(format!(
                    "bản sao lưu {backup_path} không khớp sha256 đã ghi - không khôi phục, kiểm tra tay."
                ));
            }
            write_atomic(&file, &b)?;
        } else {
            std::fs::remove_file(&file).map_err(|e| format!("{fs}: {e}"))?;
        }
        let restored = read_opt(&file)?
            .as_deref()
            .map(sha256_hex)
            .unwrap_or_default();
        if restored != sha_before {
            return Err(format!(
                "{fs}: sau khôi phục sha256 vẫn lệch - giữ bản sao lưu {backup_path}."
            ));
        }
        if !backup_path.is_empty() {
            let _ = std::fs::remove_file(&backup_path);
        }
        format!("{target}: đã khôi phục {fs} đúng từng byte như trước khi cài.")
    } else {
        match target {
            t if t.starts_with("shell-") => {
                if let Some(b) = &current {
                    let text = String::from_utf8_lossy(b);
                    write_atomic(&file, remove_shell_block(&text).as_bytes())?;
                }
            }
            // Unit người dùng đã sửa: đã tắt ở `stop_daemon`, giữ nguyên tệp.
            "daemon" => {}
            "git" => {
                if current.is_some() {
                    let _ = git(
                        &o.git_bin,
                        &["config", "--file", &fs, "--remove-section", "hook.tsuguard"],
                    );
                }
            }
            _ => {
                if let Some(b) = &current {
                    let mut v: Value = serde_json::from_slice(b).map_err(|e| {
                        format!("{fs}: JSON không hợp lệ ({e}) - gỡ tay mục \"hook claude\"")
                    })?;
                    remove_claude_hooks(&mut v);
                    write_atomic(&file, &to_pretty(&v)?)?;
                }
            }
        }
        format!(
            "{target}: {fs} đã bị sửa sau khi cài (sha256 lệch) ⇒ chỉ gỡ phần của Tsu Guard, không ghi đè thay đổi của bạn. Bản trước khi cài vẫn ở: {}",
            if backup_path.is_empty() {
                "(tệp chưa tồn tại lúc cài)"
            } else {
                &backup_path
            }
        )
    };
    log(
        json!({ "ts": now(), "action": "uninstall", "target": target, "file": fs, "restored_exact": untouched }),
    )?;
    Ok(report)
}

pub fn run(args: &[String], uninstall: bool) -> Result<ExitCode, String> {
    if !uninstall && args.first().map(String::as_str) == Some("--status") {
        return match &args[1..] {
            [] => status(false),
            [j] if j == "--json" => status(true),
            _ => Err("cách dùng: tsuguard install --status [--json]".into()),
        };
    }
    let o = parse(args)?;
    let mut failed = false;
    let mut out = |r: Result<String, String>| match r {
        Ok(m) => println!("{m}"),
        Err(e) => {
            failed = true;
            eprintln!("tsuguard: {e}");
        }
    };
    if o.git {
        out(if uninstall {
            uninstall_target("git", &o)
        } else {
            install_git(&o)
        });
    }
    if o.claude {
        out(if uninstall {
            uninstall_target("claude", &o)
        } else {
            install_claude(&o)
        });
    }
    // `uninstall` không cờ: gỡ cả daemon + tích hợp shell đang cài.
    let bare = o.defaulted;
    if o.daemon || (uninstall && bare && active_install("daemon")?.is_some()) {
        out(if uninstall {
            if !o.dry_run && active_install("daemon")?.is_some() {
                stop_daemon();
            }
            let r = uninstall_target("daemon", &o);
            if !o.dry_run && systemd_running() {
                let _ = systemctl(&["daemon-reload"]);
            }
            r
        } else {
            install_daemon(&o)
        });
    }
    let mut shells = o.shells.clone();
    if uninstall && bare {
        for sh in [Shell::Bash, Shell::Zsh, Shell::Pwsh] {
            if active_install(&format!("shell-{}", sh.key()))?.is_some() {
                shells.push(sh);
            }
        }
    }
    for sh in shells {
        out(if uninstall {
            uninstall_target(&format!("shell-{}", sh.key()), &o)
        } else {
            install_shell(sh, &o)
        });
    }
    Ok(if failed {
        ExitCode::from(2)
    } else {
        ExitCode::SUCCESS
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn git_versions() {
        assert_eq!(parse_git_version("git version 2.56.1\n"), Some((2, 56)));
        assert_eq!(
            parse_git_version("git version 2.56.1.windows.1"),
            Some((2, 56))
        );
        assert!(parse_git_version("git version 2.53.0").is_some_and(|v| v < MIN_GIT));
        assert_eq!(parse_git_version("rác"), None);
    }

    #[test]
    fn shell_block_roundtrip() {
        let original = "export A=1\n# >>> tsuguard-like comment of user\nalias x=y\n";
        let block = shell_block(Shell::Bash, "/opt/tsu guard/tsuguard");
        assert!(
            block.contains("eval \"$('/opt/tsu guard/tsuguard' shell init bash)\""),
            "{block}"
        );
        let installed = format!("{original}\n{block}");
        assert_eq!(remove_shell_block(&installed), original);
        let edited = format!("{installed}echo sau\n");
        assert_eq!(remove_shell_block(&edited), format!("{original}echo sau\n"));
        let ps = shell_block(Shell::Pwsh, r"C:\T G\tsuguard.exe");
        assert!(
            ps.contains(r"Test-Path -LiteralPath 'C:\T G\tsuguard.exe'"),
            "{ps}"
        );
    }

    #[test]
    fn claude_hooks_roundtrip_keeps_others() -> Result<(), String> {
        let original = json!({
            "model": "x",
            "hooks": { "PreToolUse": [ { "matcher": "Bash", "hooks": [ { "type": "command", "command": "python3 noleak.py" } ] } ] }
        });
        let mut v = original.clone();
        add_claude_hooks(&mut v, "'/opt/tsuguard' hook claude")?;
        assert!(our_command(&v).is_some());
        assert_eq!(
            v.pointer("/hooks/PreToolUse")
                .and_then(Value::as_array)
                .map(Vec::len),
            Some(2)
        );
        remove_claude_hooks(&mut v);
        assert_eq!(v, original);
        let mut empty = json!({});
        add_claude_hooks(&mut empty, "'/bin/tsuguard' hook claude")?;
        remove_claude_hooks(&mut empty);
        assert_eq!(empty, json!({}));
        Ok(())
    }
}
