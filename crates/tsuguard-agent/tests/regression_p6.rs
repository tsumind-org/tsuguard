//! Hồi quy R3 (khoá ký rải rác trong `~`), R5 qua S7 (dump CSDL), R7 (thư mục build lớn) - PLAN mục 1, Phase P6.
//! Mọi "khoá" là GIẢ, ghép lúc chạy (không có chuỗi giống khoá nào nằm trong repo), ghi vào thư mục tạm và xoá khi xong.
//! R6 (proxyware + autorun mới + Defender tắt) là hàm thuần: `crates/tsuguard-core/tests/regression.rs`.

use std::path::{Path, PathBuf};
use std::process::Command;

use tsuguard_agent::audit::{self, AuditKind, AuditOptions};
use tsuguard_agent::hygiene;
use tsuguard_core::ioc::Severity;

struct Tmp(PathBuf);

impl Tmp {
    fn new(name: &str) -> Self {
        let p = std::env::temp_dir().join(format!("tsuguard-p6-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).ok();
        Self(p)
    }

    fn write(&self, rel: &str, data: impl AsRef<[u8]>, mode: u32) -> PathBuf {
        let p = self.0.join(rel);
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).ok();
        }
        std::fs::write(&p, data).ok();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(mode)).ok();
        }
        // Windows: `mode` rộng (nhóm/người khác) ⇒ cấp Everyone đọc qua ACL (S7 đọc DACL - ADR-0012); %TEMP% mặc định
        // chỉ chủ sở hữu.
        #[cfg(windows)]
        if mode & 0o077 != 0 {
            let ok = Command::new("icacls")
                .arg(&p)
                .args(["/grant", "*S-1-1-0:R"])
                .output()
                .is_ok_and(|o| o.status.success());
            assert!(ok, "icacls {}", p.display());
        }
        #[cfg(not(any(unix, windows)))]
        let _ = mode;
        p
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn git(dir: &Path, args: &[&str]) {
    let ok = Command::new("git")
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
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    assert!(ok, "git {args:?}");
}

/// Văn bản PEM giả: phần thân rõ là giả, đầu/cuối ghép lúc chạy.
fn fake_pem(label: &str) -> String {
    let dash = "-".repeat(5);
    format!(
        "{dash}BEGIN {label} PRIVATE KEY{dash}\nTSUGUARD-TEST-NOT-REAL-KEY-MATERIAL\n{dash}END {label} PRIVATE KEY{dash}\n"
    )
}

/// So theo `Path` (Windows: `a\\b` == `a/b`), không theo chuỗi.
fn items_for<'a>(items: &'a [audit::AuditItem], path: &Path) -> Vec<&'a audit::AuditItem> {
    items
        .iter()
        .filter(|i| Path::new(&i.subject) == path)
        .collect()
}

#[test]
fn r3_signing_keys_scattered_in_home() {
    let home = Tmp::new("r3");
    let h = &home.0;
    // Kho an toàn đúng quyền: KHÔNG báo.
    let safe_ssh = home.write(".ssh/id_ed25519", fake_pem("OPENSSH"), 0o600);
    // Khoá SSH trong kho an toàn nhưng quyền rộng: báo quyền.
    let loose_ssh = home.write(".ssh/id_rsa", fake_pem("RSA"), 0o644);
    // Khoá updater Tauri (base64 văn bản minisign) ở Downloads: ngoài kho an toàn.
    let updater = home.write(
        "Downloads/app/updater.key",
        [
            "dW50cnVzdGVkIGNvbW1lbnQ6",
            "IHJzaWduIGVuY3J5cHRlZCBzZWNyZXQga2V5Cg==",
        ]
        .concat(),
        0o600,
    );
    // Kho khoá Android release trong một repo, ĐÃ commit: nghiêm trọng.
    let repo = h.join("projects/app");
    let jks = home.write(
        "projects/app/android/release.jks",
        b"\xfe\xed\xfe\xedNOT-REAL",
        0o600,
    );
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "-m", "init"]);
    // GPG riêng xuất ra tệp .asc trong Desktop; tệp .pem chỉ có chứng thư công khai: không phải khoá.
    let gpg = home.write(
        "Desktop/packaging.asc",
        fake_pem("PGP").replace("PGP PRIVATE KEY", "PGP PRIVATE KEY BLOCK"),
        0o600,
    );
    let cert = home.write(
        "Desktop/public.pem",
        "-----BEGIN CERTIFICATE-----\nNOT-REAL\n",
        0o644,
    );
    // Khoá debug Android công khai: bỏ qua. Khoá trong kho an toàn tự khai: không báo vị trí.
    let debug = home.write(".android/debug.keystore", b"NOT-REAL", 0o644);
    let vault = home.write("vault/signing/tsu.p12", b"NOT-REAL", 0o600);

    let opts = AuditOptions {
        home: h.clone(),
        roots: vec![h.join("projects")],
        safe_dirs: vec![h.join("vault")],
        history: false,
        mounts: Vec::new(),
    };
    let report = audit::run(&opts);
    let items = &report.items;

    assert!(items_for(items, &safe_ssh).is_empty(), "{items:#?}");
    assert!(items_for(items, &cert).is_empty());
    assert!(items_for(items, &debug).is_empty());
    assert!(items_for(items, &vault).is_empty());

    // Unix: mode 644; Windows: ACL cho Everyone đọc (`Tmp::write`).
    let loose = items_for(items, &loose_ssh);
    assert_eq!(loose.len(), 1, "{loose:#?}");
    assert_eq!(loose[0].kind, AuditKind::SecretPermissions);
    if cfg!(windows) {
        assert!(loose[0].detail.contains("Everyone"), "{loose:#?}");
    }

    let up = items_for(items, &updater);
    assert!(
        up.iter().any(|i| i.kind == AuditKind::SigningKey
            && i.severity == Severity::High
            && i.detail.contains("ngoài kho an toàn")),
        "{up:#?}"
    );

    let j = items_for(items, &jks);
    assert!(
        j.iter()
            .any(|i| i.severity == Severity::Critical && i.detail.contains("GIT THEO DÕI")),
        "{j:#?}"
    );

    let g = items_for(items, &gpg);
    assert!(g.iter().any(|i| i.detail.contains("GPG")), "{g:#?}");

    // Báo cáo không chứa nội dung khoá.
    let md = audit::render_markdown(
        &audit::Weekly {
            audit: report,
            ..Default::default()
        },
        "2026-12-02",
    );
    assert!(
        !md.contains("NOT-REAL") && !md.contains("dW50cnVzdGVk"),
        "{md}"
    );
    assert!(md.contains("release.jks"));
}

#[test]
fn r5_dumps_and_secret_permissions_and_gitignore_gaps() {
    let home = Tmp::new("r5");
    let h = &home.0;
    let dump = home.write(
        "backup/tsudev-truoc-drop.sql",
        "-- PostgreSQL database dump\nCOPY public.users (id) FROM stdin;\n1\n",
        0o644,
    );
    let migration = home.write(
        "projects/web/migrations/001.sql",
        "CREATE TABLE a (id int);\n",
        0o644,
    );
    let gz = home.write("old/prod.sql.gz", b"\x1f\x8bNOT-REAL", 0o600);
    let env = home.write(
        ".config/tsumind/cloudflare-x.env",
        "TEST_TOKEN=test-token-not-real\n",
        0o644,
    );
    let repo = h.join("projects/web");
    home.write("projects/web/.gitignore", "node_modules/\n", 0o644);
    git(&repo, &["init", "-q"]);

    let opts = AuditOptions {
        home: h.clone(),
        roots: vec![h.join("projects")],
        safe_dirs: vec![],
        history: false,
        mounts: Vec::new(),
    };
    let report = audit::run(&opts);
    let items = &report.items;
    assert!(
        items_for(items, &dump)
            .iter()
            .any(|i| i.kind == AuditKind::DatabaseDump),
        "{items:#?}"
    );
    assert!(
        items_for(items, &dump)
            .iter()
            .any(|i| i.kind == AuditKind::SecretPermissions)
    );
    assert!(
        items_for(items, &migration).is_empty(),
        "migration chỉ có schema không phải dump"
    );
    assert!(
        items_for(items, &gz)
            .iter()
            .any(|i| i.kind == AuditKind::DatabaseDump)
    );
    let e = items_for(items, &env);
    assert!(
        e.iter()
            .any(|i| i.kind == AuditKind::SecretPermissions && i.severity == Severity::High),
        "{e:#?}"
    );
    let gap = items_for(items, &repo);
    assert!(
        gap.iter()
            .any(|i| i.kind == AuditKind::GitignoreGap && i.detail.contains(".env")),
        "{gap:#?}"
    );
    let repos: Vec<&Path> = report.repos.iter().map(Path::new).collect();
    assert_eq!(repos, vec![repo.as_path()]);
}

#[test]
fn r7_build_dirs_over_threshold_are_reported_not_deleted() {
    let home = Tmp::new("r7");
    home.write("p/rust/Cargo.toml", "[package]\nname='x'\n", 0o644);
    let big = home.write("p/rust/target/debug/big.bin", vec![7u8; 256 * 1024], 0o644);
    home.write("p/web/node_modules/a/index.js", "x", 0o644);
    // `build/` không có pubspec/gradle cạnh bên = mã nguồn, không phải thư mục build.
    home.write("p/docs/build/notes.md", vec![b'x'; 256 * 1024], 0o644);

    let (items, total) = hygiene::build_dirs(&[home.0.join("p")], 128 * 1024);
    assert_eq!(items.len(), 1, "{items:#?}");
    assert_eq!(items[0].kind, AuditKind::BuildDir);
    assert!(Path::new(&items[0].subject).ends_with("rust/target"));
    assert!(
        items[0]
            .suggestion
            .as_deref()
            .is_some_and(|s| s.starts_with("cargo clean --manifest-path"))
    );
    assert!(total >= 256 * 1024);
    assert!(big.exists(), "S9 chỉ báo, không bao giờ xoá");
}
