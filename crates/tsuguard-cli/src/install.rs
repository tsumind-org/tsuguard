//! `tsuguard install|uninstall [--git] [--claude] [--dry-run] [--git-bin GIT]` (ADR-0005, PLAN mục 2).
//!
//! - Trước khi sửa tệp của bên thứ ba: sao lưu nguyên byte + sha256 vào `$TSUGUARD_HOME/backups/`, ghi
//!   `$TSUGUARD_HOME/install-log.jsonl`.
//! - Gỡ: nếu tệp vẫn đúng sha256 ngay sau khi cài ⇒ trả lại bản sao lưu **đúng từng byte** (tệp ban đầu không có ⇒
//!   xoá). Người dùng đã sửa sau khi cài ⇒ chỉ gỡ phần của Tsu Guard, báo lệch, giữ bản sao lưu.
//! - Git: chỉ khối `[hook "tsuguard"]`, không đụng `core.hooksPath`; Git < 2.54 ⇒ từ chối (Git cũ bỏ qua im lặng).

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use serde_json::{Map, Value, json};
use tsuguard_core::hash::sha256_hex;

use crate::paths;

pub const MIN_GIT: (u32, u32) = (2, 54);
const CLAUDE_MATCHER: &str = "Bash|Write|Edit|MultiEdit|NotebookEdit";

struct Opts {
    git: bool,
    claude: bool,
    dry_run: bool,
    git_bin: String,
}

fn parse(args: &[String]) -> Result<Opts, String> {
    let mut o = Opts {
        git: false,
        claude: false,
        dry_run: false,
        git_bin: "git".into(),
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--git" => o.git = true,
            "--claude" => o.claude = true,
            "--dry-run" => o.dry_run = true,
            "--git-bin" => o.git_bin = it.next().ok_or("--git-bin cần đường dẫn")?.clone(),
            s => return Err(format!("tuỳ chọn không hợp lệ: {s}")),
        }
    }
    if !o.git && !o.claude {
        o.git = true;
        o.claude = true;
    }
    Ok(o)
}

/// Lệnh gọi lại chính tệp thực thi này (đường dẫn tuyệt đối, trích dẫn kiểu sh).
fn self_command(sub: &str) -> Result<String, String> {
    let exe = std::env::current_exe()
        .map_err(|e| format!("không xác định được đường dẫn tsuguard: {e}"))?;
    let exe = std::fs::canonicalize(&exe).unwrap_or(exe);
    let s = exe.display().to_string();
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
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default()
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
fn active_install(target: &str) -> Result<Option<Value>, String> {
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

fn has_ours(v: &Value) -> bool {
    v.pointer("/hooks")
        .and_then(Value::as_object)
        .is_some_and(|h| {
            h.values().filter_map(Value::as_array).flatten().any(|g| {
                g.get("hooks")
                    .and_then(Value::as_array)
                    .is_some_and(|hs| hs.iter().any(is_ours))
            })
        })
}

/// Thêm mục hook của Tsu Guard (không đụng mục khác).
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
    for (event, matcher) in [
        ("PreToolUse", Some(CLAUDE_MATCHER)),
        ("UserPromptSubmit", None),
    ] {
        let list = hooks.entry(event).or_insert_with(|| json!([]));
        list.as_array_mut()
            .ok_or_else(|| format!("\"hooks.{event}\" không phải mảng"))?
            .push(entry(matcher));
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
    if has_ours(&v) {
        if active_install("claude")?.is_some() {
            return Ok(format!("Hook Claude Code: đã cài trong {fs} (giữ nguyên)."));
        }
        return Err(format!(
            "{fs} đã có hook tsuguard nhưng không có trong nhật ký cài đặt - không ghi đè."
        ));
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
        "Hook Claude Code: đã thêm PreToolUse ({CLAUDE_MATCHER}) + UserPromptSubmit vào {fs}; hook sẵn có (noleak-guard...) giữ nguyên. Mở lại phiên Claude Code để nạp."
    ))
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
    fn claude_hooks_roundtrip_keeps_others() -> Result<(), String> {
        let original = json!({
            "model": "x",
            "hooks": { "PreToolUse": [ { "matcher": "Bash", "hooks": [ { "type": "command", "command": "python3 noleak.py" } ] } ] }
        });
        let mut v = original.clone();
        add_claude_hooks(&mut v, "'/opt/tsuguard' hook claude")?;
        assert!(has_ours(&v));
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
