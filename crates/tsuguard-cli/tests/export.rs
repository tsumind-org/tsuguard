//! `tsuguard export` (ADR-0015 mục 2.4): xuất rồi nhập lại bằng chính khuôn `.tsubak` ⇒ khớp từng byte; sai mật khẩu
//! lỗi rõ; KHÔNG chứa khoá HMAC/DPAPI, mốc neo, bộ đệm cập nhật, bản sao cấu hình công cụ khác. Mật khẩu là giá trị
//! thử, rõ là giả. Mọi đường dẫn trong thư mục tạm.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

use tsuguard_tsubak as tsubak;

/// Chuỗi thử rõ là giả, dùng làm mật khẩu xuất.
const CHUOI_THU: &str = "chuoi-thu-xuat-NOT-REAL";

struct Env {
    root: PathBuf,
}

impl Env {
    fn new(name: &str) -> Result<Self, String> {
        // Bản dựng chéo chạy trên Windows gốc (`scripts/test-windows.sh`): `CARGO_TARGET_TMPDIR` là đường dẫn Linux.
        let base = if cfg!(windows) {
            std::env::temp_dir().join("tsuguard-test")
        } else {
            PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        };
        let root = base.join(format!("export-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for d in [
            "home",
            "data/reports",
            "data/update",
            "data/backups",
            "data/tmp",
            "data/anchors",
            "config/ioc",
        ] {
            std::fs::create_dir_all(root.join(d)).map_err(|e| e.to_string())?;
        }
        let env = Self { root };
        // Được xuất.
        env.put("data/history.jsonl", b"{\"seq\":1}\n{\"seq\":2}\n")?;
        env.put("data/history.jsonl.pre-rekey-1796199763", b"{\"seq\":0}\n")?;
        env.put(
            "data/history.jsonl.pre-rekey-1796199763.label.txt",
            "nhãn bản lưu\n".as_bytes(),
        )?;
        env.put("data/consent.json", b"{\"clipboard\":false}")?;
        env.put("data/bypass.jsonl", b"{\"fp\":\"EXAMPLE\"}\n")?;
        env.put("data/reports/audit-2026-12-02.md", "# Báo cáo\n".as_bytes())?;
        env.put("config/config.toml", b"[posture]\nproject_roots = []\n")?;
        env.put("config/ioc/them.toml", b"# ioc\n")?;
        // KHÔNG được xuất.
        for p in [
            "data/fingerprint.key",
            "data/fingerprint.key.pre-pn-1796212843",
            "data/history.key.dpapi",
            "data/history.key.dpapi.lost-1796199763",
            "data/history.anchor.json",
            "config/history.anchor.json",
            "data/anchors/a.json",
            "data/update/manifest.json",
            "data/backups/claude-1.bak",
            "data/tmp/x",
            "data/install-log.jsonl",
            "data/posture-baseline.json",
            "data/reports/khong-phai-md.txt",
            "config/ioc/khong-phai-toml.txt",
        ] {
            env.put(p, b"KHONG-DUOC-XUAT-NOT-REAL")?;
        }
        Ok(env)
    }

    fn put(&self, rel: &str, data: &[u8]) -> Result<(), String> {
        std::fs::write(self.root.join(rel), data).map_err(|e| e.to_string())
    }

    fn out(&self) -> PathBuf {
        self.root.join("ra.tsubak")
    }

    fn run(&self, args: &[&str], stdin: &[u8]) -> Result<Output, String> {
        let mut child = Command::new(std::env::var_os("CARGO_BIN_EXE_tsuguard").map_or_else(
            || PathBuf::from(env!("CARGO_BIN_EXE_tsuguard")),
            PathBuf::from,
        ))
        .args(args)
        .env_remove("TSUGUARD_HOME")
        .env("HOME", self.root.join("home"))
        .env("XDG_DATA_HOME", self.root.join("xdg-data"))
        .env("XDG_CONFIG_HOME", self.root.join("xdg-config"))
        .env("LOCALAPPDATA", self.root.join("xdg-data"))
        .env("APPDATA", self.root.join("xdg-config"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
        child
            .stdin
            .take()
            .ok_or("không có stdin")?
            .write_all(stdin)
            .map_err(|e| e.to_string())?;
        child.wait_with_output().map_err(|e| e.to_string())
    }

    /// Thư mục dữ liệu/cấu hình theo nền tảng (Linux: XDG + `tsuguard`, Windows: `TsuGuard`).
    fn link_dirs(&self) -> Result<(), String> {
        let name = if cfg!(windows) {
            "TsuGuard"
        } else {
            "tsuguard"
        };
        for (base, real) in [("xdg-data", "data"), ("xdg-config", "config")] {
            std::fs::create_dir_all(self.root.join(base)).map_err(|e| e.to_string())?;
            std::fs::rename(self.root.join(real), self.root.join(base).join(name))
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    fn data(&self, rel: &str) -> Result<Vec<u8>, String> {
        let name = if cfg!(windows) {
            "TsuGuard"
        } else {
            "tsuguard"
        };
        let (base, rest) = rel.split_once('/').ok_or("đường dẫn")?;
        let base = if base == "data" {
            "xdg-data"
        } else {
            "xdg-config"
        };
        std::fs::read(self.root.join(base).join(name).join(rest)).map_err(|e| e.to_string())
    }
}

impl Drop for Env {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn setup(name: &str) -> Result<Env, String> {
    let env = Env::new(name)?;
    env.link_dirs()?;
    Ok(env)
}

const EXPECTED: &[&str] = &[
    "config/config.toml",
    "config/ioc/them.toml",
    "data/bypass.jsonl",
    "data/consent.json",
    "data/history.jsonl",
    "data/history.jsonl.pre-rekey-1796199763",
    "data/history.jsonl.pre-rekey-1796199763.label.txt",
    "data/reports/audit-2026-12-02.md",
];

fn check_backup(env: &Env, b: &tsubak::Backup) -> Result<(), String> {
    let mut paths: Vec<_> = b.entries.iter().map(|e| e.path.as_str()).collect();
    paths.sort_unstable();
    assert_eq!(paths, EXPECTED);
    for e in &b.entries {
        assert_eq!(e.data, env.data(&e.path)?, "{} khác bản gốc", e.path);
        assert!(
            !e.data.windows(10).any(|w| w == b"KHONG-DUOC"),
            "{} chứa tệp bị loại",
            e.path
        );
    }
    assert_eq!(b.manifest.app, "tsuguard");
    assert_eq!(b.manifest.schema_version, 1);
    Ok(())
}

fn ok(o: &Output) {
    assert!(
        o.status.success(),
        "mã {:?}\nstdout: {}\nstderr: {}",
        o.status.code(),
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
}

#[cfg(unix)]
fn mode(p: &std::path::Path) -> Result<u32, String> {
    use std::os::unix::fs::PermissionsExt;
    Ok(std::fs::metadata(p)
        .map_err(|e| e.to_string())?
        .permissions()
        .mode()
        & 0o777)
}

#[test]
fn xuat_ma_hoa_roi_nhap_lai_khop_tung_byte() -> Result<(), String> {
    let env = setup("enc")?;
    let out = env.out();
    let o = env.run(
        &["export", "--out", out.to_str().ok_or("utf8")?, "--json"],
        format!("{CHUOI_THU}\n").as_bytes(),
    )?;
    ok(&o);
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).map_err(|e| e.to_string())?;
    assert_eq!(v["encrypted"], true);
    assert_eq!(v["files"].as_array().map(Vec::len), Some(EXPECTED.len()));
    #[cfg(unix)]
    assert_eq!(mode(&out)?, 0o600);
    let bytes = std::fs::read(&out).map_err(|e| e.to_string())?;
    // Không lộ tên tệp/nội dung ở zip ngoài khi mã hoá.
    assert!(!bytes.windows(13).any(|w| w == b"history.jsonl"));
    assert!(
        tsubak::inspect(&bytes)
            .map_err(|e| e.to_string())?
            .encrypted
    );
    assert_eq!(
        tsubak::import(&bytes, "tsuguard", Some("mat-khau-sai-NOT-REAL")).err(),
        Some(tsubak::Error::WrongPassword)
    );
    assert_eq!(
        tsubak::import(&bytes, "tsuguard", None).err(),
        Some(tsubak::Error::WrongPassword)
    );
    let b = tsubak::import(&bytes, "tsuguard", Some(CHUOI_THU)).map_err(|e| e.to_string())?;
    check_backup(&env, &b)?;
    // Đã có tệp ⇒ từ chối ghi đè, trừ khi --overwrite.
    let again = env.run(
        &["export", "--out", out.to_str().ok_or("utf8")?],
        CHUOI_THU.as_bytes(),
    )?;
    assert_eq!(again.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&again.stderr).contains("--overwrite"));
    ok(&env.run(
        &[
            "export",
            "--out",
            out.to_str().ok_or("utf8")?,
            "--overwrite",
        ],
        CHUOI_THU.as_bytes(),
    )?);
    Ok(())
}

#[test]
fn xuat_khong_ma_hoa_khi_chon_ro() -> Result<(), String> {
    let env = setup("plain")?;
    let out = env.out();
    ok(&env.run(
        &[
            "export",
            "--out",
            out.to_str().ok_or("utf8")?,
            "--no-encrypt",
        ],
        b"",
    )?);
    let bytes = std::fs::read(&out).map_err(|e| e.to_string())?;
    let b = tsubak::import(&bytes, "tsuguard", None).map_err(|e| e.to_string())?;
    assert!(!b.manifest.encrypted);
    check_backup(&env, &b)
}

#[test]
fn mat_khau_yeu_hoac_thieu_khong_ghi_tep() -> Result<(), String> {
    let env = setup("weak")?;
    let out = env.out();
    for input in [
        &b"ngan-qua"[..],
        b"",
        b"mot-dong-NOT-REAL\nhai-dong-NOT-REAL\n",
    ] {
        let o = env.run(&["export", "--out", out.to_str().ok_or("utf8")?], input)?;
        assert_eq!(
            o.status.code(),
            Some(2),
            "{}",
            String::from_utf8_lossy(&o.stderr)
        );
        assert!(!out.exists());
    }
    let o = env.run(
        &["export", "--out", out.to_str().ok_or("utf8")?],
        b"ngan-qua",
    )?;
    assert!(String::from_utf8_lossy(&o.stderr).contains("ít nhất 10 ký tự"));
    // Không để lại tệp tạm cạnh đích.
    let left: Vec<_> = std::fs::read_dir(&env.root)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
        .collect();
    assert!(left.is_empty());
    Ok(())
}
