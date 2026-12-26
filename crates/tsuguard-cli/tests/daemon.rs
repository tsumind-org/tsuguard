//! Test đầu-cuối daemon P3: `tsuguard daemon` thật, PowerShell GIẢ (`TSUGUARD_POWERSHELL`: vừa trả DPAPI giả, vừa nhận
//! toast và ghi lại payload), repo git trong thư mục tạm, `TSUGUARD_HOME` tạm - không đụng máy thật.
//!
//! Kiểm: R4 (secret trong tệp không gitignore ⇒ báo; tệp đã gitignore ⇒ không báo), thông báo < 2 s, và **test grep**:
//! giá trị secret giả không xuất hiện trong payload thông báo, argv, stderr/stdout, SQLite, lịch sử, mốc neo, IPC.
//!
//! Chỉ Unix: daemon chạy trong WSL (ADR-0003, ADR-0011); PowerShell giả là script có quyền thực thi.

#![cfg(unix)]

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

mod common;

const ALNUM: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
const B62: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

/// Token GitHub GIẢ có checksum CRC32 hợp lệ, sinh lúc chạy (giống `tests/gate.rs`).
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

const FAKE_PS: &str = r#"#!/bin/sh
echo READY
while read op data; do
  case "$op" in
    protect) r=$({ printf FAKE; printf %s "$data" | base64 -d; } | base64 -w0); echo "OK $r" ;;
    unprotect) r=$(printf %s "$data" | base64 -d | tail -c +5 | base64 -w0); echo "OK $r" ;;
    *) printf '%s %s\n' "$op" "$data" >> "$0.log"; echo "OK 1" ;;
  esac
done
"#;

struct Daemon(Child);

impl Drop for Daemon {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

struct Env {
    root: PathBuf,
}

impl Env {
    fn new(name: &str) -> std::io::Result<Self> {
        let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("daemon-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for d in ["home", "tg", "bin", "projects/repo"] {
            std::fs::create_dir_all(root.join(d))?;
        }
        Ok(Self { root })
    }

    fn p(&self, rel: &str) -> PathBuf {
        self.root.join(rel)
    }

    fn command(&self, program: &Path) -> Command {
        let mut c = Command::new(program);
        c.env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", self.p("home"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", self.p("home/.gitconfig"))
            .env("TSUGUARD_HOME", self.p("tg"))
            .env("TSUGUARD_POWERSHELL", self.p("bin/fake-ps"));
        c
    }

    fn tsuguard(&self, args: &[&str]) -> std::io::Result<std::process::Output> {
        self.command(Path::new(env!("CARGO_BIN_EXE_tsuguard")))
            .args(args)
            .output()
    }
}

fn wait_until(limit: Duration, mut f: impl FnMut() -> bool) -> bool {
    let start = Instant::now();
    while start.elapsed() < limit {
        if f() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    false
}

fn contains(haystack: &[u8], needle: &str) -> bool {
    haystack
        .windows(needle.len())
        .any(|w| w == needle.as_bytes())
}

#[test]
fn r4_alert_latency_and_no_secret_anywhere() -> Result<(), Box<dyn std::error::Error>> {
    let env = Env::new("r4")?;
    common::ghi_thuc_thi(&env.p("bin/fake-ps"), FAKE_PS.as_bytes())?;
    std::fs::write(
        env.p("tg/config.toml"),
        format!(
            "[posture]\nproject_roots = [\"{}\"]\n",
            // HOME = <gốc>/home: buộc đi qua nhánh mở rộng `~/` (hồi quy: daemon theo dõi 0 thư mục).
            "~/projects"
        ),
    )?;
    let repo = env.p("home/projects/repo");
    std::fs::create_dir_all(&repo)?;
    let git = env
        .command(Path::new("git"))
        .args(["init", "-q"])
        .current_dir(&repo)
        .status()?;
    assert!(git.success());
    std::fs::write(repo.join(".gitignore"), "ignored.env\n")?;

    let mut child = env
        .command(Path::new(env!("CARGO_BIN_EXE_tsuguard")))
        .args(["daemon", "--no-posture", "--no-audit"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let pid = child.id();
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let daemon = Daemon(child);
    assert!(
        // IPC lên trước S4 (dựng bộ luật + đăng ký inotify): chờ S4 sẵn sàng, không chỉ chờ socket - máy tải nặng
        // thì ghi tệp sớm sẽ lỡ sự kiện.
        wait_until(Duration::from_secs(30), || env
            .tsuguard(&["agent", "status"])
            .ok()
            .filter(|o| o.status.success())
            .and_then(|o| serde_json::from_slice::<serde_json::Value>(&o.stdout).ok())
            .and_then(|v| v["watched_dirs"].as_u64())
            .is_some_and(|n| n > 0)),
        "daemon/S4 không lên"
    );

    let secret = fake_github(0x5EED_0003);
    let log = env.p("bin/fake-ps.log");
    // Tệp đã gitignore: KHÔNG được báo (R4).
    std::fs::write(repo.join("ignored.env"), format!("GITHUB_TOKEN={secret}\n"))?;
    std::thread::sleep(Duration::from_millis(1500));
    assert!(!log.exists(), "tệp đã gitignore không được sinh thông báo");
    // Tệp không gitignore: phải báo, < 2 s.
    let written = Instant::now();
    std::fs::write(
        repo.join("config.js"),
        format!("const token = \"{secret}\";\n"),
    )?;
    assert!(
        wait_until(Duration::from_secs(10), || std::fs::read_to_string(&log)
            .is_ok_and(|t| !t.is_empty())),
        "không có thông báo"
    );
    let latency = written.elapsed();
    println!(
        "ĐO P3 S4: ghi tệp ⇒ thông báo {} ms (gồm 300 ms chờ yên)",
        latency.as_millis()
    );
    assert!(latency < Duration::from_secs(2), "{latency:?}");

    let alerts = env.tsuguard(&["agent", "alerts", "--json"])?;
    let value: serde_json::Value = serde_json::from_slice(&alerts.stdout)?;
    let list = value["alerts"].as_array().cloned().unwrap_or_default();
    assert_eq!(list.len(), 1, "{value:#}");
    assert!(
        list[0]["location"]
            .as_str()
            .unwrap_or("")
            .contains("config.js")
    );
    assert_eq!(list[0]["delivery"], "toast");
    // Dữ liệu khay nhận (cùng hàm `revoke::for_ui` khay dùng): có hướng dẫn thu hồi đúng nhà cung cấp, không vân tay,
    // không đường dẫn thô, không secret.
    assert_eq!(
        list[0]["rule"].as_str().map(|r| r.starts_with("github")),
        Some(true),
        "{value:#}"
    );
    let tray_view = tsuguard_agent::revoke::for_ui(list[0].clone());
    assert_eq!(tray_view["guide"]["id"], "github", "{tray_view:#}");
    assert!(tray_view.get("key").is_none() && tray_view.get("path").is_none());
    assert!(!tray_view.to_string().contains(&secret[4..]));

    // --- PT1: cảnh báo tới agent đang sửa đúng repo này, một lần mỗi phiên, không giá trị/bản che ---
    let hook = |event: &str, session: &str, cwd: &Path| -> std::io::Result<String> {
        let input = serde_json::json!({"hook_event_name": event, "session_id": session, "cwd": cwd,
            "tool_name": "Bash", "tool_input": {"command": "true"}, "tool_response": {"stdout": ""}});
        let mut child = env
            .command(Path::new(env!("CARGO_BIN_EXE_tsuguard")))
            .args(["hook", "claude"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        if let Some(mut stdin) = child.stdin.take() {
            std::io::Write::write_all(&mut stdin, input.to_string().as_bytes())?;
        }
        let out = child.wait_with_output()?;
        assert!(out.status.success());
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    };
    let first = hook("PostToolUse", "a", &repo)?;
    let v: serde_json::Value = serde_json::from_str(&first)?;
    let context = v["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap_or_default();
    assert_eq!(v["hookSpecificOutput"]["hookEventName"], "PostToolUse");
    assert!(
        context.contains("config.js") && context.contains("github"),
        "{first}"
    );
    assert!(
        !first.contains(&secret[4..]) && !first.contains("ghp_"),
        "{first}"
    );
    assert_eq!(
        hook("PostToolUse", "a", &repo)?,
        "",
        "cùng phiên: không lặp"
    );
    assert!(hook("SessionStart", "a", &repo)?.contains("config.js"));
    let other = env.p("projects/repo");
    let git = env
        .command(Path::new("git"))
        .args(["init", "-q"])
        .current_dir(&other)
        .status()?;
    assert!(git.success());
    assert_eq!(
        hook("PostToolUse", "b", &other)?,
        "",
        "repo khác: không báo"
    );
    // Đã gỡ secret ⇒ không báo dù daemon còn giữ bản ghi; đặt lại thì báo.
    let content = std::fs::read(repo.join("config.js"))?;
    std::fs::write(repo.join("config.js"), "const token = env();\n")?;
    assert_eq!(hook("PostToolUse", "c", &repo)?, "", "đã gỡ: không báo");
    std::fs::write(repo.join("config.js"), content)?;
    assert!(hook("PostToolUse", "c", &repo)?.contains("config.js"));
    // Lệch dòng: cùng một secret, không báo lại; gỡ rồi đặt lại trong cùng phiên thì báo lại, đúng một mục.
    let shifted = format!("// a\n// b\nconst token = \"{secret}\";\n");
    std::fs::write(repo.join("config.js"), &shifted)?;
    std::thread::sleep(Duration::from_millis(1500));
    assert_eq!(hook("PostToolUse", "c", &repo)?, "", "chỉ lệch dòng");
    std::fs::write(repo.join("config.js"), "const token = env();\n")?;
    assert_eq!(hook("PostToolUse", "c", &repo)?, "");
    std::fs::write(repo.join("config.js"), &shifted)?;
    let back = hook("PostToolUse", "c", &repo)?;
    assert!(
        back.contains("1 phát hiện") && back.contains("dòng 3"),
        "{back}"
    );
    // Xoá tệp rồi tạo lại: báo lại.
    std::fs::remove_file(repo.join("config.js"))?;
    assert_eq!(hook("PostToolUse", "c", &repo)?, "");
    std::fs::write(repo.join("config.js"), &shifted)?;
    assert!(hook("PostToolUse", "c", &repo)?.contains("config.js"));
    // Không đọc được tạm thời khác với sạch: đọc lại được thì vẫn báo.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = |m| {
            std::fs::set_permissions(repo.join("config.js"), std::fs::Permissions::from_mode(m))
        };
        mode(0o000)?;
        if std::fs::read(repo.join("config.js")).is_err() {
            assert_eq!(hook("PostToolUse", "d", &repo)?, "");
            mode(0o644)?;
            assert!(hook("PostToolUse", "d", &repo)?.contains("config.js"));
        }
        mode(0o644)?;
    }
    // Git lỗi tạm thời (chỉ mục hỏng) khác với sạch: git chạy lại được thì vẫn báo.
    let index = repo.join(".git/index");
    let saved = std::fs::read(&index).ok();
    std::fs::write(&index, "hỏng")?;
    assert_eq!(hook("PostToolUse", "f", &repo)?, "");
    match saved {
        Some(data) => std::fs::write(&index, data)?,
        None => std::fs::remove_file(&index)?,
    }
    assert!(
        hook("PostToolUse", "f", &repo)?.contains("config.js"),
        "git lỗi một lần làm mất cảnh báo"
    );
    // Nhiều cảnh báo cũ đã gỡ không được làm chậm các lần gọi sau.
    const OLD: usize = 20;
    for i in 0..OLD {
        std::fs::write(
            repo.join(format!("cu{i}.js")),
            format!("const t = \"{}\";\n", fake_github(9_000 + i as u64 * 31)),
        )?;
    }
    assert!(
        wait_until(Duration::from_secs(20), || env
            .tsuguard(&["agent", "alerts", "--json", "--limit", "500"])
            .is_ok_and(|o| {
                let list = String::from_utf8_lossy(&o.stdout);
                (0..OLD).all(|i| list.contains(&format!("cu{i}.js")))
            })),
        "daemon chưa thấy đủ tệp cũ"
    );
    for i in 0..OLD {
        std::fs::write(repo.join(format!("cu{i}.js")), "const t = env();\n")?;
    }
    for _ in 0..OLD {
        assert_eq!(hook("PostToolUse", "c", &repo)?, "", "tệp cũ đã sạch");
    }
    let marks = || -> std::io::Result<Vec<Vec<u8>>> {
        walk(&env.p("tg/agent-feed"))?
            .iter()
            .map(std::fs::read)
            .collect()
    };
    let before = marks()?;
    assert_eq!(hook("PostToolUse", "c", &repo)?, "");
    assert_eq!(marks()?, before, "mọi tệp cũ đã kiểm xong, không quét lại");
    // Tệp cũ mất quyền đọc không được chiếm hết hạn quét của tệp có secret thật.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = |m| -> std::io::Result<()> {
            (0..OLD).try_for_each(|i| {
                std::fs::set_permissions(
                    repo.join(format!("cu{i}.js")),
                    std::fs::Permissions::from_mode(m),
                )
            })
        };
        mode(0o000)?;
        let mut told = false;
        for _ in 0..OLD {
            told |= hook("PostToolUse", "e", &repo)?.contains("config.js");
        }
        mode(0o644)?;
        assert!(told, "tệp không đọc được bỏ đói cảnh báo thật");
    }
    for i in 0..OLD {
        std::fs::remove_file(repo.join(format!("cu{i}.js")))?;
    }

    // --- P4a: xử lý cảnh báo qua IPC (khay dùng đúng các lệnh này) ---
    let id = list[0]["id"]
        .as_i64()
        .ok_or("cảnh báo thiếu id")?
        .to_string();
    let added = env.tsuguard(&["agent", "gitignore", &id])?;
    assert!(
        added.status.success(),
        "{}",
        String::from_utf8_lossy(&added.stderr)
    );
    let gitignore = std::fs::read_to_string(repo.join(".gitignore"))?;
    assert!(gitignore.starts_with("ignored.env\n"), "{gitignore}");
    assert!(gitignore.ends_with("/config.js\n"), "{gitignore}");
    let again = env.tsuguard(&["agent", "gitignore", &id])?;
    assert!(String::from_utf8_lossy(&again.stdout).contains("Đã có sẵn"));
    // Cảnh báo thứ hai ⇒ dương tính giả.
    std::fs::write(repo.join("notes.md"), format!("token mẫu: {secret}\n"))?;
    let mut second = None;
    assert!(
        wait_until(Duration::from_secs(10), || {
            let reply = env.tsuguard(&["agent", "alerts", "--json"]).ok();
            let value: Option<serde_json::Value> =
                reply.and_then(|o| serde_json::from_slice(&o.stdout).ok());
            second = value.and_then(|v| {
                v["alerts"].as_array()?.iter().find_map(|a| {
                    a["location"]
                        .as_str()?
                        .contains("notes.md")
                        .then(|| a["id"].as_i64())
                        .flatten()
                })
            });
            second.is_some()
        }),
        "không có cảnh báo notes.md"
    );
    let second = second.ok_or("thiếu id")?.to_string();
    let marked = env.tsuguard(&["agent", "false-positive", &second])?;
    assert!(
        marked.status.success(),
        "{}",
        String::from_utf8_lossy(&marked.stderr)
    );
    let allow = std::fs::read_to_string(repo.join(".tsuguard.toml"))?;
    assert!(
        allow.contains("[[allow]]") && allow.contains("fingerprint = \""),
        "{allow}"
    );
    // id không tồn tại ⇒ lỗi có kiểm soát.
    let missing = env.tsuguard(&["agent", "gitignore", "999999"])?;
    assert!(!missing.status.success());
    let resolved = env.tsuguard(&["agent", "alerts", "--json", "--limit", "500"])?;
    let resolved: serde_json::Value = serde_json::from_slice(&resolved.stdout)?;
    let resolutions: Vec<&str> = resolved["alerts"]
        .as_array()
        .map(|a| a.iter().filter_map(|x| x["resolution"].as_str()).collect())
        .unwrap_or_default();
    assert!(resolutions.contains(&"gitignored") && resolutions.contains(&"false_positive"));

    let history = env.tsuguard(&["history", "--all"])?;
    let history_text = String::from_utf8_lossy(&history.stdout).into_owned();
    assert!(history_text.contains("CẢNH BÁO"), "{history_text}");
    assert!(history_text.contains("Lịch sử toàn vẹn"), "{history_text}");
    assert!(
        history_text.contains("THAO TÁC   add_gitignore"),
        "{history_text}"
    );
    assert!(
        history_text.contains("THAO TÁC   mark_false_positive"),
        "{history_text}"
    );

    // --- Test grep: giá trị secret không ở đâu ngoài hai tệp nguồn ---
    let cmdline = std::fs::read(format!("/proc/{pid}/cmdline"))?;
    drop(daemon);
    let mut out = Vec::new();
    if let Some(mut s) = stdout {
        s.read_to_end(&mut out)?;
    }
    if let Some(mut s) = stderr {
        s.read_to_end(&mut out)?;
    }
    let mut checked = vec![
        ("argv daemon".to_owned(), cmdline),
        ("stdout/stderr daemon".to_owned(), out),
        ("IPC alerts".to_owned(), alerts.stdout),
        ("history CLI".to_owned(), history.stdout),
    ];
    for entry in walk(&env.p("tg"))?.into_iter().chain([log.clone()]) {
        checked.push((entry.display().to_string(), std::fs::read(&entry)?));
    }
    let names: Vec<&str> = checked.iter().map(|(n, _)| n.as_str()).collect();
    for required in [
        "agent.sqlite",
        "history.jsonl",
        "history.anchor.json",
        "fake-ps.log",
    ] {
        assert!(
            names.iter().any(|n| n.ends_with(required)),
            "thiếu {required} trong {names:?}"
        );
    }
    for (name, bytes) in &checked {
        assert!(!contains(bytes, &secret), "GIÁ TRỊ SECRET LỘ trong {name}");
        // Kể cả phần thân sau tiền tố công khai.
        assert!(
            !contains(bytes, &secret[4..]),
            "phần thân secret lộ trong {name}"
        );
    }
    let payload = std::fs::read_to_string(&log)?;
    assert!(
        payload.contains("ghp_…[40]"),
        "bản che phải có mặt: {payload}"
    );
    Ok(())
}

fn walk(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            out.extend(walk(&path)?);
        } else if path.is_file() {
            out.push(path);
        }
    }
    Ok(out)
}

/// S6 (P5): clipboard KHÔNG được đọc khi chưa đồng ý; bật chỉ qua IPC kèm đúng phiên bản văn bản; CLI chỉ tắt được;
/// mọi lần đổi có trong nhật ký kiểm toán; cảnh báo không chứa giá trị. Nguồn clipboard giả (`TSUGUARD_CLIPBOARD_CMD`).
#[test]
fn s6_clipboard_needs_consent() -> Result<(), Box<dyn std::error::Error>> {
    use std::os::unix::fs::PermissionsExt;
    use tsuguard_agent::consent::PRIVACY_VERSION;
    use tsuguard_agent::ipc::{self, Request};
    let env = Env::new("s6")?;
    common::ghi_thuc_thi(&env.p("bin/fake-ps"), FAKE_PS.as_bytes())?;
    let reads = env.p("home/clip-reads");
    common::ghi_thuc_thi(
        &env.p("bin/fake-clip"),
        format!(
            "#!/bin/sh\necho x >> '{}'\ncat '{}'\n",
            reads.display(),
            env.p("home/clip.txt").display()
        )
        .as_bytes(),
    )?;
    let secret = fake_github(0x5EED_0006);
    std::fs::write(env.p("home/clip.txt"), format!("token {secret}\n"))?;
    let child = env
        .command(Path::new(env!("CARGO_BIN_EXE_tsuguard")))
        .env("TSUGUARD_CLIPBOARD_CMD", env.p("bin/fake-clip"))
        .args(["daemon", "--no-posture", "--no-audit"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    let _daemon = Daemon(child);
    let status = || {
        env.tsuguard(&["agent", "status"])
            .ok()
            .filter(|o| o.status.success())
            .and_then(|o| serde_json::from_slice::<serde_json::Value>(&o.stdout).ok())
    };
    assert!(
        wait_until(Duration::from_secs(30), || status().is_some()),
        "daemon không lên"
    );
    assert_eq!(
        status().map(|s| s["clipboard"].clone()),
        Some(serde_json::json!("tắt (chưa đồng ý)"))
    );
    std::thread::sleep(Duration::from_millis(2500));
    assert!(!reads.exists(), "chưa đồng ý mà đã đọc clipboard");

    let socket = env.p("tg/agent.sock");
    let grant = |v: Option<u32>| {
        ipc::request(
            &socket,
            &Request::SetConsent {
                sensor: "clipboard".into(),
                granted: true,
                privacy_version: v,
            },
        )
    };
    assert!(
        grant(Some(PRIVACY_VERSION + 1))?["error"].is_string(),
        "văn bản sai phiên bản phải bị từ chối"
    );
    assert!(grant(None)?["error"].is_string());
    assert!(!reads.exists());
    let ok = grant(Some(PRIVACY_VERSION))?;
    assert_eq!(ok["ok"], true, "{ok}");
    assert_eq!(ok["clipboard"]["active"], true);
    let mode = std::fs::metadata(env.p("tg/consent.json"))?
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600);
    let alerts = || {
        env.tsuguard(&["agent", "alerts", "--json"])
            .ok()
            .map(|o| o.stdout)
            .unwrap_or_default()
    };
    assert!(
        wait_until(Duration::from_secs(15), || contains(&alerts(), "\"S6\"")),
        "không có cảnh báo S6"
    );
    let all = alerts();
    assert!(!contains(&all, &secret), "cảnh báo chứa giá trị secret");

    let off = env.tsuguard(&["agent", "consent", "revoke", "clipboard"])?;
    assert!(
        off.status.success(),
        "{}",
        String::from_utf8_lossy(&off.stderr)
    );
    let shown = env.tsuguard(&["agent", "consent"])?;
    assert!(
        contains(&shown.stdout, "S6 clipboard: tắt"),
        "{}",
        String::from_utf8_lossy(&shown.stdout)
    );
    std::thread::sleep(Duration::from_millis(2500));
    let n1 = std::fs::read_to_string(&reads)?.lines().count();
    std::thread::sleep(Duration::from_millis(4500));
    let n2 = std::fs::read_to_string(&reads)?.lines().count();
    assert_eq!(n1, n2, "đã tắt mà còn đọc clipboard");

    let history = std::fs::read(env.p("tg/history.jsonl"))?;
    assert!(
        contains(&history, "\"consent\""),
        "thiếu nhật ký kiểm toán đồng ý"
    );
    assert!(
        contains(&history, "từ chối"),
        "lần bật sai phiên bản cũng phải được ghi"
    );
    for f in walk(&env.p("tg"))? {
        assert!(
            !contains(&std::fs::read(&f).unwrap_or_default(), &secret),
            "secret nằm trong {}",
            f.display()
        );
    }
    Ok(())
}
