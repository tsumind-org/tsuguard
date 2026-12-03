//! Test tích hợp S3 (dòng lệnh shell) + S5 (lệnh phát hành), Phase P5: binary `tsuguard` thật, shell thật, mọi cấu hình
//! trong thư mục tạm (`HOME`, `HISTFILE`, `TSUGUARD_HOME`) - không đụng profile thật. Secret là GIẢ, sinh lúc chạy.
//!
//! zsh / PowerShell: chạy khi có trên máy (`zsh`, `pwsh` hoặc `powershell.exe` của WSL); không có thì in rõ lý do bỏ qua.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const ALNUM: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
const B62: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

/// Token GitHub giả có checksum CRC32 hợp lệ (như `tests/gate.rs`).
fn fake_github(seed: u64) -> String {
    let mut x = seed | 1;
    let body: String = (0..30)
        .map(|_| {
            x ^= x >> 12;
            x ^= x << 25;
            x ^= x >> 27;
            ALNUM[(x.wrapping_mul(0x2545_F491_4F6C_DD1D) % 62) as usize] as char
        })
        .collect();
    let mut n = crc32fast::hash(body.as_bytes());
    let mut check = [b'0'; 6];
    for slot in check.iter_mut().rev() {
        *slot = B62[(n % 62) as usize];
        n /= 62;
    }
    ["ghp", "_", &body, &String::from_utf8_lossy(&check)].concat()
}

/// Binary `tsuguard` đang test; biến lúc chạy thắng hằng lúc dựng (chạy `.exe` dựng chéo từ WSL - xem `tests/gate.rs`).
fn bin() -> String {
    std::env::var("CARGO_BIN_EXE_tsuguard")
        .unwrap_or_else(|_| env!("CARGO_BIN_EXE_tsuguard").to_owned())
}

/// Gốc thư mục tạm: Windows `%TEMP%` (xem `tests/gate.rs`).
fn tmp_root() -> PathBuf {
    if cfg!(windows) {
        std::env::temp_dir().join("tsuguard-test")
    } else {
        PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
    }
}

struct Env {
    root: PathBuf,
}

impl Env {
    fn new(name: &str) -> Self {
        let root = tmp_root().join(format!("shell-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("home")).ok();
        std::fs::create_dir_all(root.join("work")).ok();
        Self { root }
    }

    fn p(&self, rel: &str) -> PathBuf {
        self.root.join(rel)
    }

    fn write(&self, rel: &str, data: impl AsRef<[u8]>) {
        let p = self.p(rel);
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).ok();
        }
        std::fs::write(p, data).ok();
    }

    fn command(&self, prog: &str) -> Command {
        let mut c = Command::new(prog);
        c.current_dir(self.p("work"))
            .env("HOME", self.p("home"))
            .env("TSUGUARD_HOME", self.p("tg"))
            .env("HISTFILE", self.p("home/hist"))
            .env("ZDOTDIR", self.p("home"))
            .env_remove("TSUGUARD_ALLOW")
            .env_remove("TSUGUARD_SHELL")
            .env_remove("PROMPT_COMMAND");
        c
    }

    fn run_stdin(&self, mut c: Command, stdin: &str) -> Output {
        c.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = c.spawn().unwrap_or_else(|e| panic!("không chạy được: {e}"));
        if let Some(mut i) = child.stdin.take() {
            let _ = i.write_all(stdin.as_bytes());
        }
        child.wait_with_output().unwrap_or_else(|e| panic!("{e}"))
    }

    fn tsuguard(&self, args: &[&str], stdin: &str) -> Output {
        let mut c = self.command(&bin());
        c.args(args);
        self.run_stdin(c, stdin)
    }
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

/// Bản in ra khi test hỏng: thay token giả bằng nhãn (bash -i lặp lại dòng lệnh trên stderr; không in chuỗi giống
/// secret ra log test).
fn shown(s: &str, token: &str) -> String {
    s.replace(token, "<TOKEN-GIẢ>")
}

/// Các dòng do Tsu Guard in (bỏ phần bash -i lặp lại dòng lệnh đã gõ).
#[cfg(unix)]
fn ours(stderr: &str) -> String {
    stderr
        .lines()
        .filter(|l| !l.starts_with("bash-") && !l.starts_with("bash:"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn have(prog: &str) -> bool {
    Command::new(prog)
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok()
}

#[test]
fn hook_shell_exit_codes_and_no_value_leak() {
    let env = Env::new("hook");
    let token = fake_github(11);
    let o = env.tsuguard(&["hook", "shell", "--shell", "bash"], "ls -la\n");
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    assert!(o.stderr.is_empty());
    let o = env.tsuguard(
        &["hook", "shell"],
        &format!("curl -H 'Authorization: token {token}' x"),
    );
    assert_eq!(o.status.code(), Some(1), "{}", text(&o.stderr));
    let err = text(&o.stderr);
    assert!(err.contains("KHÔNG ghi vào lịch sử"), "{err}");
    assert!(!err.contains(&token), "lộ giá trị: {err}");
    assert!(o.stdout.is_empty());
    // Không ghi dòng lệnh ra đĩa (chỉ có thể có khoá vân tay).
    for e in std::fs::read_dir(env.p("tg"))
        .into_iter()
        .flatten()
        .flatten()
    {
        let data = std::fs::read(e.path()).unwrap_or_default();
        assert!(!text(&data).contains("Authorization"), "{:?}", e.path());
    }
}

// Windows gốc: `bash` trên PATH là `bash.exe` của WSL (chạy trong Linux, không phải môi trường đang test) ⇒ chỉ Unix.
#[cfg(unix)]
#[test]
fn bash_keeps_secret_line_out_of_history() {
    let env = Env::new("bash");
    let token = fake_github(21);
    let init = env.tsuguard(&["shell", "init", "bash", "--bin", &bin()], "");
    assert_eq!(init.status.code(), Some(0));
    env.write("home/rc.bash", &init.stdout);
    // Bẫy DEBUG có sẵn của người dùng phải còn chạy.
    let script = format!(
        "trap 'printf x >> \"$HOME/debug-count\"' DEBUG\n. \"$HOME/rc.bash\"\necho sach-mot\necho token={token}\nfalse\necho \"rc=$?\"\n echo bi-an-space\necho sach-hai\nhistory -w\nexit 0\n"
    );
    let mut c = env.command("bash");
    c.args(["--norc", "--noprofile", "-i"])
        .env("HISTCONTROL", "ignorespace");
    let o = env.run_stdin(c, &script);
    let out = text(&o.stdout);
    let err = shown(&text(&o.stderr), &token);
    assert!(
        out.contains("rc=1"),
        "$? phải giữ nguyên qua bẫy DEBUG: {out}\n{err}"
    );
    assert!(err.contains("KHÔNG ghi vào lịch sử"), "{err}");
    assert!(
        !ours(&text(&o.stderr)).contains(&token),
        "lộ giá trị: {}",
        ours(&err)
    );
    let hist = std::fs::read_to_string(env.p("home/hist")).unwrap_or_default();
    assert!(
        hist.contains("echo sach-mot") && hist.contains("echo sach-hai"),
        "{}",
        shown(&hist, &token)
    );
    assert!(
        !hist.contains(&token),
        "secret còn trong lịch sử: {}",
        shown(&hist, &token)
    );
    assert!(hist.contains("false"), "{hist}");
    let debug_count = std::fs::read_to_string(env.p("home/debug-count")).unwrap_or_default();
    assert!(
        debug_count.len() >= 4,
        "bẫy DEBUG cũ bị mất: {debug_count:?}"
    );
}

// Windows gốc: `bash` trên PATH là `bash.exe` của WSL (chạy trong Linux, không phải môi trường đang test) ⇒ chỉ Unix.
#[cfg(unix)]
#[test]
fn zsh_keeps_secret_line_out_of_history() {
    if !have("zsh") {
        eprintln!("BỎ QUA: không có zsh trên máy (cài zsh để chạy test này)");
        return;
    }
    let env = Env::new("zsh");
    let token = fake_github(31);
    let init = env.tsuguard(&["shell", "init", "zsh", "--bin", &bin()], "");
    env.write(
        "home/.zshrc",
        [
            &init.stdout[..],
            b"SAVEHIST=100\nHISTSIZE=100\nsetopt INC_APPEND_HISTORY\n",
        ]
        .concat(),
    );
    let script = format!("echo sach-mot\necho token={token}\necho sach-hai\nexit 0\n");
    let mut c = env.command("zsh");
    c.args(["-i"]);
    let o = env.run_stdin(c, &script);
    let err = shown(&text(&o.stderr), &token);
    assert!(err.contains("KHÔNG ghi vào lịch sử"), "{err}");
    let hist = shown(
        &std::fs::read_to_string(env.p("home/hist")).unwrap_or_default(),
        &token,
    );
    assert!(
        hist.contains("echo sach-mot") && hist.contains("echo sach-hai"),
        "{hist}\n{err}"
    );
    assert!(
        !hist.contains("<TOKEN-GIẢ>"),
        "secret còn trong lịch sử: {hist}"
    );
}

// Windows gốc: `bash` trên PATH là `bash.exe` của WSL (chạy trong Linux, không phải môi trường đang test) ⇒ chỉ Unix.
#[cfg(unix)]
#[test]
fn bash_publish_wrapper_blocks_tarball_with_secret() {
    if !have("tar") {
        eprintln!("BỎ QUA: không có tar");
        return;
    }
    let env = Env::new("publish");
    let token = fake_github(41);
    // Gói npm giả đã đóng sẵn: `npm publish <tarball>` không cần npm để đóng gói.
    env.write(
        "pkgsrc/package/package.json",
        "{\"name\":\"tg-test\",\"version\":\"0.0.0\"}\n",
    );
    env.write(
        "pkgsrc/package/lib/config.js",
        format!("module.exports = {{ token: \"{token}\" }};\n"),
    );
    let tar = Command::new("tar")
        .args(["-czf"])
        .arg(env.p("work/tg-test-0.0.0.tgz"))
        .arg("-C")
        .arg(env.p("pkgsrc"))
        .arg("package")
        .status();
    assert!(tar.is_ok_and(|s| s.success()));
    // `npm` giả: chỉ ghi lại là đã được gọi (lệnh gốc KHÔNG được chạy khi bị chặn).
    env.write(
        "bin/npm",
        "#!/bin/sh\necho \"npm-that-da-chay $*\" >> \"$HOME/npm-called\"\n",
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(env.p("bin/npm"), std::fs::Permissions::from_mode(0o755));
    }
    let init = env.tsuguard(&["shell", "init", "bash", "--bin", &bin()], "");
    env.write("home/rc.bash", &init.stdout);
    let path = format!(
        "{}:{}",
        env.p("bin").display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let script = ". \"$HOME/rc.bash\"\nnpm publish tg-test-0.0.0.tgz\necho \"publish-rc=$?\"\nnpm --version\nexit 0\n";
    let mut c = env.command("bash");
    c.args(["--norc", "--noprofile", "-i"]).env("PATH", &path);
    let o = env.run_stdin(c, script);
    let out = text(&o.stdout);
    let err = text(&o.stderr);
    assert!(!err.contains(&token), "lộ giá trị: {}", shown(&err, &token));
    assert!(out.contains("publish-rc=1"), "{out}\n{err}");
    assert!(err.contains("ĐÃ CHẶN PHÁT HÀNH"), "{err}");
    assert!(err.contains("package/lib/config.js"), "{err}");
    let called = std::fs::read_to_string(env.p("home/npm-called")).unwrap_or_default();
    assert!(
        !called.contains("publish"),
        "npm publish vẫn chạy: {called}"
    );
    assert!(
        called.contains("--version"),
        "lệnh không phát hành phải chạy bình thường: {called}"
    );
    // Thư mục tạm đã dọn.
    let leftovers: Vec<_> = std::fs::read_dir(env.p("tg/tmp"))
        .into_iter()
        .flatten()
        .flatten()
        .collect();
    assert!(leftovers.is_empty(), "{leftovers:?}");
    // Vượt có ghi nhật ký.
    let fp = err
        .split_whitespace()
        .find_map(|w| w.strip_prefix("TSUGUARD_ALLOW="))
        .unwrap_or_default()
        .to_owned();
    let o = env.run_stdin(
        {
            let mut c = env.command("bash");
            c.args(["--norc", "--noprofile", "-i"])
                .env("PATH", &path)
                .env("TSUGUARD_ALLOW", &fp);
            c
        },
        script,
    );
    assert!(
        text(&o.stdout).contains("publish-rc=0"),
        "{}",
        text(&o.stderr)
    );
    let bypass = std::fs::read_to_string(env.p("tg/bypass.jsonl")).unwrap_or_default();
    assert!(bypass.contains("\"gate\":\"publish\""), "{bypass}");
}

#[test]
fn hook_publish_gh_release_scans_assets_and_notes() {
    let env = Env::new("gh");
    let token = fake_github(51);
    env.write("work/dist/app.env", format!("GITHUB_TOKEN={token}\n"));
    let o = env.tsuguard(
        &[
            "hook",
            "publish",
            "--",
            "gh",
            "release",
            "upload",
            "v1",
            "dist/app.env#Cấu hình",
        ],
        "",
    );
    assert_eq!(
        o.status.code(),
        Some(1),
        "{}",
        shown(&text(&o.stderr), &token)
    );
    let o = env.tsuguard(
        &[
            "hook",
            "publish",
            "--",
            "gh",
            "release",
            "create",
            "v1",
            "-n",
            &format!("token {token}"),
        ],
        "",
    );
    assert_eq!(
        o.status.code(),
        Some(1),
        "{}",
        shown(&text(&o.stderr), &token)
    );
    assert!(!text(&o.stderr).contains(&token));
    let o = env.tsuguard(&["hook", "publish", "--", "gh", "release", "list"], "");
    assert_eq!(o.status.code(), Some(0));
    assert!(
        o.stderr.is_empty(),
        "lệnh không phát hành không được in gì: {}",
        text(&o.stderr)
    );
}

/// `CARGO_HOME` thật của máy (test đổi `HOME` sang thư mục tạm). Windows: `%USERPROFILE%\.cargo`.
fn cargo_home() -> String {
    std::env::var("CARGO_HOME").unwrap_or_else(|_| {
        let home = std::env::var("HOME")
            .or_else(|_| std::env::var("USERPROFILE"))
            .unwrap_or_default();
        Path::new(&home).join(".cargo").display().to_string()
    })
}

#[test]
fn hook_publish_cargo_lists_package_files_only() {
    if !have("cargo") {
        eprintln!("BỎ QUA: không có cargo");
        return;
    }
    let env = Env::new("cargo");
    let token = fake_github(61);
    env.write(
        "work/Cargo.toml",
        "[package]\nname = \"tg-test\"\nversion = \"0.0.0\"\nedition = \"2021\"\nexclude = [\"secret-local.txt\"]\n\n[workspace]\n",
    );
    env.write("work/src/lib.rs", "pub fn f() {}\n");
    // Bị loại khỏi gói ⇒ không chặn.
    env.write("work/secret-local.txt", format!("token = \"{token}\"\n"));
    let mut c = env.command(&bin());
    c.args(["hook", "publish", "--", "cargo", "publish"])
        .env("CARGO_HOME", cargo_home());
    let o = env.run_stdin(c, "");
    let err = shown(&text(&o.stderr), &token);
    assert_eq!(o.status.code(), Some(0), "{err}");
    assert!(!err.contains("phát hiện trong nội dung"), "{err}");
    // Có trong gói ⇒ chặn.
    env.write(
        "work/src/lib.rs",
        format!("pub const T: &str = \"{token}\";\n"),
    );
    let mut c = env.command(&bin());
    c.args(["hook", "publish", "--", "cargo", "publish"])
        .env("CARGO_HOME", cargo_home());
    let o = env.run_stdin(c, "");
    let err = shown(&text(&o.stderr), &token);
    assert_eq!(o.status.code(), Some(1), "{err}");
    assert!(err.contains("tg-test/src/lib.rs"), "{err}");
}

#[test]
fn install_shell_roundtrip_restores_bytes() {
    let env = Env::new("install");
    let original = "# bashrc của người dùng\nexport A=1\n";
    env.write("home/.bashrc", original);
    let o = env.tsuguard(&["install", "--shell", "bash"], "");
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    let installed = std::fs::read_to_string(env.p("home/.bashrc")).unwrap_or_default();
    assert!(
        installed.starts_with(original) && installed.contains("shell init bash"),
        "{installed}"
    );
    // Không cờ: không cài shell (cảm biến xâm phạm riêng tư phải chọn rõ).
    let o = env.tsuguard(&["install", "--claude"], "");
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    let o = env.tsuguard(&["uninstall"], "");
    assert_eq!(
        o.status.code(),
        Some(0),
        "{}{}",
        text(&o.stdout),
        text(&o.stderr)
    );
    assert_eq!(
        std::fs::read_to_string(env.p("home/.bashrc")).unwrap_or_default(),
        original
    );
    // Người dùng sửa sau khi cài ⇒ chỉ gỡ khối của Tsu Guard.
    let o = env.tsuguard(&["install", "--shell", "bash"], "");
    assert_eq!(o.status.code(), Some(0));
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .open(env.p("home/.bashrc"))
        .ok();
    if let Some(f) = f.as_mut() {
        let _ = f.write_all(b"alias ll='ls -l'\n");
    }
    let o = env.tsuguard(&["uninstall", "--shell", "bash"], "");
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    assert_eq!(
        std::fs::read_to_string(env.p("home/.bashrc")).unwrap_or_default(),
        format!("{original}alias ll='ls -l'\n")
    );
}

/// PowerShell: kiểm logic của AddToHistoryHandler + chuỗi handler cũ bằng một "tsuguard" giả (.cmd/.sh) trả mã 1 khi
/// dòng có chuỗi đánh dấu. Phần quét thật đã có test bash ở trên.
#[test]
fn pwsh_history_handler_logic() {
    let env = Env::new("pwsh");
    // `via_wsl`: chạy từ WSL bằng powershell.exe của Windows ⇒ đường dẫn phải đổi sang dạng Windows (`wslpath -w`).
    let ps = if have("pwsh") {
        Some(("pwsh".to_owned(), false))
    } else if cfg!(windows) {
        have("powershell").then(|| ("powershell".to_owned(), false))
    } else {
        let win = Path::new("/mnt/c/Windows/System32/WindowsPowerShell/v1.0/powershell.exe");
        win.exists().then(|| (win.display().to_string(), true))
    };
    let Some((ps, via_wsl)) = ps else {
        eprintln!("BỎ QUA: không có pwsh/powershell.exe");
        return;
    };
    let to_ps_path = |p: PathBuf| {
        if via_wsl {
            let o = Command::new("wslpath").arg("-w").arg(&p).output();
            o.map(|o| text(&o.stdout).trim().to_owned())
                .unwrap_or_default()
        } else {
            p.display().to_string()
        }
    };
    let fake_bin = if via_wsl || cfg!(windows) {
        // powershell.exe chạy được .cmd qua đường dẫn UNC \\wsl.localhost\... (cmd.exe chỉ cảnh báo thư mục hiện tại).
        env.write("bin/fake-tsuguard.cmd", "@echo off\r\nfindstr /C:\"DANH-DAU-NOT-REAL\" >nul\r\nif %errorlevel%==0 (echo canh bao gia 1>&2 & exit /b 1)\r\nexit /b 0\r\n");
        to_ps_path(env.p("bin/fake-tsuguard.cmd"))
    } else {
        env.write("bin/fake-tsuguard", "#!/bin/sh\nif grep -q DANH-DAU-NOT-REAL; then echo 'canh bao gia' >&2; exit 1; fi\nexit 0\n");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(
                env.p("bin/fake-tsuguard"),
                std::fs::Permissions::from_mode(0o755),
            );
        }
        env.p("bin/fake-tsuguard").display().to_string()
    };
    let init = env.tsuguard(&["shell", "init", "pwsh", "--bin", &fake_bin], "");
    let script = format!(
        "$ErrorActionPreference='Stop'\nImport-Module PSReadLine\nSet-PSReadLineOption -AddToHistoryHandler {{ param($l) if ($l -match 'cu-tu-choi') {{ return $false }}; return $true }}\n{}\n$h=(Get-PSReadLineOption).AddToHistoryHandler\n'sach=' + $h.Invoke('Get-ChildItem')\n'bimat=' + $h.Invoke('echo DANH-DAU-NOT-REAL')\n'cu=' + $h.Invoke('echo cu-tu-choi')\n'npm=' + [bool](Get-Command npm -CommandType Function -ErrorAction SilentlyContinue)\n",
        text(&init.stdout)
    );
    env.write("work/t.ps1", script.as_bytes());
    let script_path = to_ps_path(env.p("work/t.ps1"));
    let launch = || {
        Command::new(&ps)
            .args([
                "-NoLogo",
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
                &script_path,
            ])
            .stdin(Stdio::null())
            .output()
    };
    // Interop WSL đôi khi hết giờ khi nhiều test chạy song song (`UtilAcceptVsock ... 110`): thử lại một lần.
    let interop_failed =
        |o: &Output| o.stdout.is_empty() && text(&o.stderr).contains("UtilAcceptVsock");
    let o = match launch() {
        Ok(o) if interop_failed(&o) => launch(),
        r => r,
    };
    let o = match o {
        Ok(o) if !interop_failed(&o) => o,
        _ => {
            eprintln!("BỎ QUA: không khởi chạy được {ps} (interop WSL)");
            return;
        }
    };
    let out = text(&o.stdout);
    assert!(out.contains("sach=True"), "{out}\n{}", text(&o.stderr));
    assert!(out.contains("bimat=False"), "{out}\n{}", text(&o.stderr));
    assert!(
        out.contains("cu=False"),
        "handler cũ phải còn hiệu lực: {out}"
    );
    assert!(out.contains("npm=True"), "{out}");
}

/// S5 qua S2: lệnh Bash của Claude Code có lệnh phát hành ⇒ quét nội dung phát hành, chặn mã 2, không in giá trị/bản che.
#[test]
fn claude_hook_checks_publish_content() {
    let env = Env::new("claude");
    let token = fake_github(71);
    env.write("work/sub/dist/app.env", format!("GITHUB_TOKEN={token}\n"));
    let input = serde_json::json!({
        "hook_event_name": "PreToolUse",
        "tool_name": "Bash",
        "cwd": env.p("work").display().to_string(),
        "tool_input": { "command": "cd sub && gh release upload v1 dist/app.env --clobber" }
    });
    let o = env.tsuguard(&["hook", "claude"], &input.to_string());
    let err = text(&o.stderr);
    assert_eq!(o.status.code(), Some(2), "{}", shown(&err, &token));
    assert!(err.contains("app.env"), "{}", shown(&err, &token));
    assert!(
        !err.contains(&token) && !err.contains("ghp_"),
        "lộ giá trị/bản che: {}",
        shown(&err, &token)
    );
    let clean = serde_json::json!({
        "hook_event_name": "PreToolUse",
        "tool_name": "Bash",
        "cwd": env.p("work").display().to_string(),
        "tool_input": { "command": "gh release list" }
    });
    let o = env.tsuguard(&["hook", "claude"], &clean.to_string());
    assert_eq!(o.status.code(), Some(0));
    assert!(o.stdout.is_empty() && o.stderr.is_empty());
}
