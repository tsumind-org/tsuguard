//! Hồi quy R1, R2, R4, R5, R6 (PLAN mục 1) + đầu vào thù địch. Mọi secret là GIẢ, sinh lúc chạy test bằng PRNG cố định
//! (không có chuỗi giống secret nào nằm trong repo); xem `testdata/README.md`.

use std::path::PathBuf;
use std::process::Command;

use tsuguard_core::config::Config;
use tsuguard_core::finding::{Finding, Severity};
use tsuguard_core::rules::{Confidence, Engine};
use tsuguard_core::scan::{Report, Scanner};
use tsuguard_core::secret::FingerprintKey;

const ALNUM: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
const B62: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        // xorshift64*: đủ cho dữ liệu test, KHÔNG dùng cho mật mã.
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn pick(&mut self, set: &[u8], n: usize) -> String {
        (0..n)
            .map(|_| set[(self.next() % set.len() as u64) as usize] as char)
            .collect()
    }
}

/// Token GitHub giả có checksum CRC32 hợp lệ (đúng hình dạng thật, không phải token thật).
fn fake_github(rng: &mut Rng) -> String {
    let body = rng.pick(ALNUM, 30);
    let mut n = crc32fast::hash(body.as_bytes());
    let mut check = [b'0'; 6];
    for slot in check.iter_mut().rev() {
        *slot = B62[(n % 62) as usize];
        n /= 62;
    }
    ["ghp", "_", &body, &String::from_utf8_lossy(&check)].concat()
}

fn fake_stripe(rng: &mut Rng) -> String {
    ["sk", "_live_", &rng.pick(ALNUM, 24)].concat()
}

struct Tmp(PathBuf);

impl Tmp {
    fn new(name: &str) -> Self {
        let p = std::env::temp_dir().join(format!("tsuguard-reg-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).ok();
        Self(p)
    }

    fn write(&self, rel: &str, data: impl AsRef<[u8]>) {
        let p = self.0.join(rel);
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).ok();
        }
        std::fs::write(p, data).ok();
    }

    fn git(&self, args: &[&str]) {
        let ok = Command::new("git")
            .arg("-C")
            .arg(&self.0)
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.invalid",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
        assert!(ok, "git {args:?}");
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn scanner(config: Config) -> Scanner {
    let Ok((engine, errors)) = Engine::builtin() else {
        panic!("nạp luật lỗi")
    };
    assert!(errors.is_empty());
    Scanner::new(engine, FingerprintKey::from_bytes([9; 32]), config)
}

fn rules_at<'a>(r: &'a Report, path: &str) -> Vec<&'a Finding> {
    r.findings.iter().filter(|f| f.path == path).collect()
}

/// Báo cáo serialize (JSON) không được chứa bất kỳ secret nào.
fn assert_no_leak(r: &Report, secrets: &[&str]) {
    let json = serde_json::to_string(r).unwrap_or_default();
    assert!(!json.is_empty());
    for s in secrets {
        assert!(!json.contains(s), "báo cáo lộ giá trị secret");
        let tail = &s[s.len() - 12..];
        assert!(!json.contains(tail), "báo cáo lộ một phần secret");
    }
}

#[test]
fn r1_github_pat_in_markdown_dir_staged_history() {
    let mut rng = Rng(20261126);
    let token = fake_github(&mut rng);
    let t = Tmp::new("r1");
    t.git(&["init", "-q"]);
    let doc = format!(
        "# Phase 4 - GitHub security\n\nCấu hình:\n\n```bash\nexport GH_TOKEN={token}\n```\n"
    );
    t.write("docs/PHASE_4_GITHUB_SECURITY_IMPLEMENTATION.md", &doc);
    let s = scanner(Config::default());

    let dir = s.scan_dir(&t.0);
    let hits = rules_at(&dir, "docs/PHASE_4_GITHUB_SECURITY_IMPLEMENTATION.md");
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert_eq!(hits[0].rule, "github-pat");
    assert_eq!(
        hits[0].confidence,
        Confidence::High,
        "checksum hợp lệ ⇒ cao"
    );
    assert_eq!((hits[0].line, hits[0].severity), (6, Severity::High));
    assert_eq!(hits[0].context.tracked, Some(false));
    assert_eq!(hits[0].context.ignored, Some(false));
    assert_no_leak(&dir, &[&token]);

    t.git(&["add", "-A"]);
    let staged = s.scan_staged(&t.0).unwrap_or_default();
    assert_eq!(staged.findings.len(), 1);
    let mut excl = Config::default();
    assert!(
        excl.merge_toml("[scan]\nexclude = ['^docs/']\n", "t")
            .is_ok()
    );
    let excluded = scanner(excl).scan_staged(&t.0).unwrap_or_default();
    assert!(excluded.findings.is_empty(), "exclude áp cả cho staged");
    assert_eq!(staged.findings[0].line, 6);
    assert_no_leak(&staged, &[&token]);

    t.git(&["commit", "-q", "-m", "docs"]);
    t.write(
        "docs/PHASE_4_GITHUB_SECURITY_IMPLEMENTATION.md",
        "# đã xoá token\n",
    );
    t.git(&["commit", "-q", "-am", "xoá"]);
    let hist = s.scan_history(&t.0, false).unwrap_or_default();
    assert_eq!(hist.findings.len(), 1, "token đã xoá vẫn còn trong lịch sử");
    assert!(hist.findings[0].commit.is_some());
    assert_eq!(hist.stats.commits, 2);
    assert_no_leak(&hist, &[&token]);
    // Cùng secret, cùng khoá ⇒ cùng vân tay ở mọi chế độ quét.
    assert_eq!(hist.findings[0].fingerprint, dir.findings[0].fingerprint);
}

#[test]
fn r2_browser_profile_committed_by_lighthouse() {
    let t = Tmp::new("r2");
    let base = "lighthouse/.chrome-profile";
    t.write(&format!("{base}/Local State"), "{\"os_crypt\":{}}");
    t.write(
        &format!("{base}/Default/Cookies"),
        b"SQLite format 3\0\0\x01",
    );
    t.write(
        &format!("{base}/Default/Login Data"),
        b"SQLite format 3\0\0\x02",
    );
    t.write(
        &format!("{base}/Default/Network/Cookies"),
        b"SQLite format 3\0",
    );
    for i in 0..50 {
        t.write(
            &format!("{base}/Default/Cache/Cache_Data/f_{i:06x}"),
            b"\0cache",
        );
    }
    let r = scanner(Config::default()).scan_dir(&t.0);
    let profile: Vec<_> = r
        .findings
        .iter()
        .filter(|f| f.rule == "tsuguard-browser-profile")
        .collect();
    assert_eq!(profile.len(), 4, "{profile:?}");
    assert!(
        profile
            .iter()
            .all(|f| f.severity == Severity::High && f.masked.is_none())
    );
    assert_eq!(r.stats.binary, 53);
}

#[test]
fn r4_env_not_gitignored_vs_ignored() {
    let mut rng = Rng(4);
    let stripe = fake_stripe(&mut rng);
    let pw = rng.pick(ALNUM, 20);
    let t = Tmp::new("r4");
    t.git(&["init", "-q"]);
    t.write(".gitignore", "secret-dir/\n.env.local\n");
    let env = format!("STRIPE_KEY={stripe}\nDB_PASSWORD={pw}\nAPI_URL=https://example.invalid\n");
    t.write("app/.env", &env);
    t.write(".env.local", &env);
    t.write("secret-dir/.env", &env);
    let r = scanner(Config::default()).scan_dir(&t.0);
    let exposed = rules_at(&r, "app/.env");
    assert_eq!(exposed.len(), 2, "{exposed:?}");
    assert!(
        exposed
            .iter()
            .any(|f| f.rule == "stripe-access-token" && f.severity == Severity::High)
    );
    assert!(
        exposed
            .iter()
            .any(|f| f.rule == "tsuguard-env-password" && f.severity == Severity::Medium)
    );
    for p in [".env.local", "secret-dir/.env"] {
        let local = rules_at(&r, p);
        assert_eq!(local.len(), 2, "{p}");
        assert!(
            local
                .iter()
                .all(|f| f.severity == Severity::Low && f.context.ignored == Some(true)),
            "{p}"
        );
    }
    assert_no_leak(&r, &[&stripe, &pw]);
}

#[test]
fn r5_database_dumps() {
    let mut rng = Rng(5);
    let t = Tmp::new("r5");
    let mut dump = String::from(
        "--\n-- PostgreSQL database dump\n--\n\nCOPY public.users (id, email) FROM stdin;\n",
    );
    for i in 0..200 {
        dump.push_str(&format!("{i}\t{}@example.invalid\n", rng.pick(ALNUM, 8)));
    }
    dump.push_str("\\.\n\nCOPY public.orders (id) FROM stdin;\n1\n\\.\n");
    t.write("backup/tsudev-truoc-drop.sql", &dump);
    t.write("data/prod.dump", b"PGDMP\x01\x0e\0binary");
    t.write("schema.sql", "CREATE TABLE users (id int);\n");
    let r = scanner(Config::default()).scan_dir(&t.0);
    let at = |p| {
        rules_at(&r, p)
            .iter()
            .map(|f| f.rule.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        at("backup/tsudev-truoc-drop.sql"),
        ["tsuguard-db-dump-file", "tsuguard-sql-dump"]
    );
    assert_eq!(at("data/prod.dump"), ["tsuguard-db-dump-file"]);
    assert!(at("schema.sql").is_empty());
}

#[test]
fn allowlist_and_gitleaksignore_suppress() {
    let mut rng = Rng(6);
    let token = fake_github(&mut rng);
    let t = Tmp::new("allow");
    t.write("a.txt", format!("x = {token}\n"));
    let first = scanner(Config::default()).scan_dir(&t.0);
    assert_eq!(first.findings.len(), 1);
    let mut c = Config::default();
    let fp = first.findings[0].fingerprint.to_string();
    let toml = format!("[[allow]]\nfingerprint = \"{fp}\"\nreason = \"test\"\n");
    assert!(c.merge_toml(&toml, "t").is_ok());
    let second = scanner(c).scan_dir(&t.0);
    assert!(second.findings.is_empty());
    assert_eq!(second.stats.allowed, 1);
    t.write(".gitleaksignore", "a.txt:github-pat:1\n");
    let mut c = Config::default();
    c.merge_gitleaksignore(&t.0.join(".gitleaksignore"));
    assert!(scanner(c).scan_dir(&t.0).findings.is_empty());
}

#[test]
fn hostile_inputs_do_not_hang_crash_or_leak() {
    let mut rng = Rng(7);
    let token = fake_github(&mut rng);
    let t = Tmp::new("hostile");
    // Tệp vượt giới hạn: bỏ nội dung, ghi nhận.
    t.write("huge.txt", format!("{}\n{token}\n", "a".repeat(4096)));
    // Nhị phân có secret: không quét nội dung.
    t.write("blob.bin", format!("\0\0{token}"));
    // UTF-16 LE có BOM: phải bắt.
    let mut u16 = vec![0xFF, 0xFE];
    for u in format!("token = {token}\n").encode_utf16() {
        u16.extend(u.to_le_bytes());
    }
    t.write("utf16.txt", u16);
    // Dòng 1 MB, secret ở cuối.
    t.write(
        "long.min.js",
        format!("var a=\"{}\";t=\"{token}\"\n", "x".repeat(1 << 20)),
    );
    // Tên tệp có mã điều khiển terminal.
    t.write("evil\x1b[31mname.txt", format!("{token}\n"));
    #[cfg(unix)]
    {
        // Symlink vòng + symlink trỏ ra ngoài + FIFO.
        let _ = std::os::unix::fs::symlink(&t.0, t.0.join("loop"));
        let _ = std::os::unix::fs::symlink("/etc/passwd", t.0.join("outside"));
        let _ = Command::new("mkfifo").arg(t.0.join("pipe")).status();
    }
    let mut c = Config::default();
    assert!(
        c.merge_toml("[scan]\nmax_file_bytes = 3000000\n", "t")
            .is_ok()
    );
    let mut c2 = Config::default();
    assert!(
        c2.merge_toml("[scan]\nmax_file_bytes = 2000\n", "t")
            .is_ok()
    );

    let r = scanner(c).scan_dir(&t.0);
    let paths: Vec<&str> = r.findings.iter().map(|f| f.path.as_str()).collect();
    assert!(paths.contains(&"utf16.txt"), "{paths:?}");
    assert!(paths.contains(&"long.min.js"), "{paths:?}");
    // Windows (NTFS/Win32) cấm mã 1-31 trong tên tệp ⇒ tệp không tạo được, chỉ kiểm trên Unix.
    #[cfg(unix)]
    assert!(paths.contains(&"evil\x1b[31mname.txt"));
    assert!(!paths.contains(&"blob.bin"));
    assert!(
        !paths
            .iter()
            .any(|p| p.starts_with("loop") || *p == "outside" || *p == "pipe")
    );
    assert_no_leak(&r, &[&token]);

    let small = scanner(c2).scan_dir(&t.0);
    assert!(small.too_large.contains(&"huge.txt".to_owned()));
    assert!(!small.findings.iter().any(|f| f.path == "huge.txt"));
}

#[test]
fn scan_dir_accepts_single_file_and_non_repo() {
    let mut rng = Rng(8);
    let token = fake_stripe(&mut rng);
    let t = Tmp::new("single");
    t.write("one.py", format!("stripe.api_key = \"{token}\"\n"));
    let r = scanner(Config::default()).scan_dir(&t.0.join("one.py"));
    assert_eq!(r.findings.len(), 1);
    assert_eq!(r.findings[0].path, "one.py");
    assert!(!r.findings[0].context.in_repo || r.findings[0].context.tracked == Some(false));
}

/// R6: proxyware chạy suốt nhiều tháng không ai biết. Ảnh chụp máy giả: autorun proxyware mới + task lạ mới + Defender bị
/// chính sách tắt ⇒ cả ba được báo; sau khi chấp nhận mốc chỉ còn dấu hiệu IOC + Defender (không bao giờ tự "quen" với IOC).
#[test]
fn r6_proxyware_new_autorun_and_defender_off() {
    use tsuguard_core::ioc::builtin_ioc_sets;
    use tsuguard_core::posture::{Baseline, FindingKind, defender_findings, evaluate};
    use tsuguard_core::snapshot::{DefenderStatus, HostSnapshot, TaskInfo};

    let Ok(sets) = builtin_ioc_sets() else {
        panic!("bộ IOC dựng sẵn lỗi")
    };
    let mut before = HostSnapshot::default();
    before.tasks.push(TaskInfo {
        name: "\\Microsoft\\Windows\\Defrag\\ScheduledDefrag".into(),
        command: "%windir%\\system32\\defrag.exe -c".into(),
        status: "Ready".into(),
    });
    let mut base = Baseline::from_snapshot(&before);

    let mut after = before.clone();
    after
        .autoruns
        .push("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run: HoneygainApp    REG_SZ    C:\\Users\\a\\AppData\\Local\\Honeygain\\Honeygain.exe -tray".into());
    after.tasks.push(TaskInfo {
        name: "\\OneDrive Sync Helper".into(),
        command: "C:\\ProgramData\\x\\helper.exe".into(),
        status: "Ready".into(),
    });
    after.defender = Some(DefenderStatus {
        service_running: true,
        service_state: "RUNNING".into(),
        disabled_by: vec!["DisableRealtimeMonitoring = 1".into()],
    });

    let ioc = evaluate(&sets, &after);
    assert!(
        ioc.iter()
            .any(|f| f.ioc_id == "proxyware-pup" && f.kind == FindingKind::Autorun),
        "{ioc:#?}"
    );
    let new_items = base.new_items(&after, true);
    let kinds: Vec<_> = new_items.iter().map(|f| f.kind).collect();
    assert!(kinds.contains(&FindingKind::NewAutorun) && kinds.contains(&FindingKind::NewTask));
    let defender = after
        .defender
        .as_ref()
        .map(defender_findings)
        .unwrap_or_default();
    assert_eq!(defender.len(), 1);

    base.accept(&after);
    assert!(base.new_items(&after, true).is_empty());
    assert!(
        !evaluate(&sets, &after).is_empty(),
        "chấp nhận mốc không làm mất dấu hiệu IOC"
    );
}
