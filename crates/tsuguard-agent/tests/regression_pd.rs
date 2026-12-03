//! Phase PD (a) - nghiệm thu phiếu WR1-GUARD: chép `.env` ra ổ rời thì có cảnh báo; bản nén chứa bí mật không mã hoá
//! bị báo; bản đã mã hoá (`.age`, mục ZIP mã hoá) thì không. Ổ rời giả lập bằng thư mục tạm khai làm `Mount`.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use tsuguard_agent::audit::AuditKind;
use tsuguard_agent::exposure::{self, Mount};
use tsuguard_agent::watch::FileWatch;
use tsuguard_core::ioc::Severity;

fn tmp(name: &str) -> PathBuf {
    // Windows: `%TEMP%` - `CARGO_TARGET_TMPDIR` nhúng lúc dựng chéo (cargo xwin) là đường dẫn Linux.
    let root = if cfg!(windows) {
        std::env::temp_dir().join("tsuguard-test")
    } else {
        PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
    };
    let d = root.join(format!("pd-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).ok();
    d
}

/// ZIP tối thiểu: (tên, cờ). Cờ bit 0 = mục mã hoá.
fn zip(entries: &[(&str, u16)]) -> Vec<u8> {
    let mut out = b"PK\x03\x04".to_vec();
    let start = out.len();
    for (name, flags) in entries {
        out.extend(b"PK\x01\x02");
        out.extend([0u8; 4]);
        out.extend(flags.to_le_bytes());
        out.extend(8u16.to_le_bytes());
        out.extend([0u8; 16]);
        out.extend((name.len() as u16).to_le_bytes());
        out.extend([0u8; 16]);
        out.extend(name.as_bytes());
    }
    let size = (out.len() - start) as u32;
    out.extend(b"PK\x05\x06");
    out.extend([0u8; 4]);
    out.extend((entries.len() as u16).to_le_bytes());
    out.extend((entries.len() as u16).to_le_bytes());
    out.extend(size.to_le_bytes());
    out.extend((start as u32).to_le_bytes());
    out.extend([0u8; 2]);
    out
}

fn write(p: &Path, data: impl AsRef<[u8]>) {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).ok();
    }
    std::fs::write(p, data).ok();
}

#[test]
fn pd_env_copied_to_removable_drive_is_reported() {
    let usb = tmp("usb");
    let mounts = vec![Mount {
        path: usb.clone(),
        fstype: "exfat".into(),
    }];
    write(
        &usb.join("sao-luu/app/.env"),
        "API_TOKEN=test-token-not-real\n",
    );
    write(&usb.join("sao-luu/app/.env.example"), "API_TOKEN=\n");
    write(&usb.join("ghi-chu.txt"), "không có gì\n");
    write(
        &usb.join("keys.zip"),
        zip(&[("android/release.jks", 0), ("README.md", 0)]),
    );
    write(&usb.join("safe.zip"), zip(&[("android/release.jks", 1)]));
    write(&usb.join("backup.tar.zst.age"), "age-encryption.org/v1\n");
    write(
        &usb.join("backup.tar.zst"),
        [0x28u8, 0xb5, 0x2f, 0xfd, 0, 0],
    );
    write(&usb.join("System Volume Information/.env"), "X=1\n");

    let (mut items, mut errors, mut cloud) = (Vec::new(), Vec::new(), Vec::new());
    exposure::scan_mounts(&mounts, &mut items, &mut errors, &mut cloud);
    assert!(errors.is_empty(), "{errors:?}");
    assert!(cloud.is_empty(), "{cloud:?}");
    items.sort_by(|a, b| a.subject.cmp(&b.subject));
    let got: Vec<(String, Severity)> = items
        .iter()
        .map(|i| {
            assert_eq!(i.kind, AuditKind::UnencryptedCopy);
            assert!(
                !i.detail.contains("test-token-not-real"),
                "lộ nội dung: {}",
                i.detail
            );
            let rel = Path::new(&i.subject)
                .strip_prefix(&usb)
                .map(|p| p.display().to_string().replace('\\', "/"));
            (rel.unwrap_or_default(), i.severity)
        })
        .collect();
    assert_eq!(
        got,
        vec![
            ("backup.tar.zst".into(), Severity::Low),
            ("keys.zip".into(), Severity::High),
            ("sao-luu/app/.env".into(), Severity::High),
        ]
    );
    assert!(
        items[1].detail.contains("android/release.jks"),
        "{}",
        items[1].detail
    );
    let _ = std::fs::remove_dir_all(&usb);
}

#[test]
fn pd_archive_in_home_is_medium_secret_file_in_home_is_not_copy() -> Result<(), String> {
    let home = tmp("home");
    let a = home.join("Downloads/du-an.zip");
    write(&a, zip(&[("du-an/.env.production", 0)]));
    let item = exposure::check_file(&a, false)?.ok_or("thiếu cảnh báo bản nén")?;
    assert_eq!(item.severity, Severity::Medium);
    // `.env` trong máy không phải "chép ra ngoài" (S7 xét quyền riêng).
    let env = home.join("proj/.env");
    write(&env, "A=test-token-not-real\n");
    assert!(exposure::check_file(&env, false)?.is_none());
    let _ = std::fs::remove_dir_all(&home);
    Ok(())
}

/// S4: chép `.env` vào ổ rời đang theo dõi ⇒ sự kiện tới, `check_file` báo cao.
#[test]
fn pd_watch_sees_copy_to_removable_drive() -> Result<(), String> {
    let usb = tmp("usb-watch");
    let mounts = vec![Mount {
        path: usb.clone(),
        fstype: "vfat".into(),
    }];
    let mut watch = FileWatch::new(std::slice::from_ref(&usb), Duration::from_millis(100))?;
    let file = usb.join(".env");
    write(&file, "API_TOKEN=test-token-not-real\n");
    let started = Instant::now();
    let mut ready = Vec::new();
    while ready.is_empty() && started.elapsed() < Duration::from_secs(5) {
        ready.extend(watch.poll(Duration::from_millis(100)));
    }
    assert_eq!(ready, vec![file.clone()]);
    assert!(exposure::on_mount(&mounts, &file).is_some());
    let item = exposure::check_file(&file, true)?.ok_or("thiếu cảnh báo")?;
    assert_eq!(item.severity, Severity::High);
    let _ = std::fs::remove_dir_all(&usb);
    Ok(())
}

const ALNUM: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
const B62: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

/// Token GitHub GIẢ có checksum hợp lệ, sinh lúc chạy (như `tsuguard-cli/tests/gate.rs`).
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

fn git(dir: &Path, args: &[&str]) {
    let ok = std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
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
        .status()
        .is_ok_and(|s| s.success());
    assert!(ok, "git {args:?}");
}

/// (b) Token dán vào tài liệu của worktree PHỤ nằm ngoài `project_roots` vẫn bị S7 tìm ra; tệp gitignore thì không.
#[test]
fn pd_audit_finds_token_in_linked_worktree_docs() -> Result<(), String> {
    use tsuguard_agent::audit::{self, AuditOptions};
    let base = tmp("wt");
    let repo = base.join("projects/app");
    std::fs::create_dir_all(&repo).map_err(|e| e.to_string())?;
    git(&repo, &["init", "-q", "-b", "main"]);
    write(&repo.join(".gitignore"), "secret-local.txt\n");
    write(&repo.join("README.md"), "demo\n");
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "-m", "init"]);
    let wt = base.join("ngoai/app-wt-thu");
    git(
        &repo,
        &[
            "worktree",
            "add",
            "-q",
            wt.to_str().unwrap_or_default(),
            "-b",
            "thu",
        ],
    );
    let token = fake_github(0xBEEF);
    write(&wt.join("docs/PHASE_2.md"), format!("token thử: {token}\n"));
    write(
        &wt.join("secret-local.txt"),
        format!("{}\n", fake_github(7)),
    );

    let (engine, _) = tsuguard_core::rules::Engine::builtin()?;
    let key = tsuguard_core::secret::FingerprintKey::from_bytes([7u8; 32]);
    let mut scanner =
        tsuguard_core::scan::Scanner::new(engine, key, tsuguard_core::config::Config::default());
    let opts = AuditOptions {
        home: base.join("home"),
        roots: vec![base.join("projects")],
        safe_dirs: Vec::new(),
        history: false,
        mounts: Vec::new(),
    };
    let w = audit::weekly(&opts, u64::MAX, Some(&mut scanner));
    let items: Vec<_> = w
        .audit
        .items
        .iter()
        .filter(|i| i.kind == AuditKind::WorktreeFile)
        .collect();
    assert_eq!(items.len(), 1, "{:#?}", w.audit.items);
    let it = items[0];
    // So trên bản chuẩn hoá: Windows %TEMP% có thể là tên ngắn 8.3 (`RUNNER~1`), git trả tên dài + dấu `/`.
    let canon = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    assert_eq!(canon(Path::new(&it.subject)), canon(&wt));
    assert!(
        it.detail.contains("docs/PHASE_2.md") && it.detail.contains("1 trong tài liệu/test"),
        "{}",
        it.detail
    );
    assert!(
        !it.detail.contains("secret-local.txt"),
        "tệp gitignore không được báo: {}",
        it.detail
    );
    assert!(!it.detail.contains(&token), "lộ giá trị: {}", it.detail);
    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}
