//! `tsuguard install --daemon` + `install --status` (ADR-0011: `tsuguard.exe wsl install` gọi trong từng bản WSL).
//! Không bao giờ gọi `systemctl` thật: chỉ chạy nhánh `--dry-run`, nhánh từ chối ghi đè và `--status`. Mọi đường dẫn
//! trong thư mục tạm (`HOME`, `XDG_CONFIG_HOME`, `TSUGUARD_HOME`).
#![cfg(target_os = "linux")]

use std::path::PathBuf;
use std::process::{Command, Output};

struct Env {
    root: PathBuf,
}

impl Env {
    fn new(name: &str) -> Result<Self, String> {
        let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("install-daemon-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("home")).map_err(|e| e.to_string())?;
        Ok(Self { root })
    }

    fn unit(&self) -> PathBuf {
        self.root.join("config/systemd/user/tsuguard.service")
    }

    fn run(&self, args: &[&str]) -> Result<Output, String> {
        Command::new(env!("CARGO_BIN_EXE_tsuguard"))
            .args(args)
            .env("HOME", self.root.join("home"))
            .env("XDG_CONFIG_HOME", self.root.join("config"))
            .env("TSUGUARD_HOME", self.root.join("data"))
            .output()
            .map_err(|e| e.to_string())
    }
}

impl Drop for Env {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn daemon_dry_run_prints_unit_and_writes_nothing() -> Result<(), String> {
    let e = Env::new("dry")?;
    let o = e.run(&["install", "--daemon", "--dry-run"])?;
    assert!(o.status.success(), "{o:?}");
    let out = stdout(&o);
    assert!(out.contains("[dry-run] sẽ ghi"), "{out}");
    assert!(out.contains(" daemon\n"), "{out}");
    assert!(out.contains("UMask=0077"), "{out}");
    assert!(!e.unit().exists());
    Ok(())
}

#[test]
fn daemon_refuses_to_overwrite_foreign_unit() -> Result<(), String> {
    let e = Env::new("foreign")?;
    let unit = e.unit();
    std::fs::create_dir_all(unit.parent().ok_or("không có thư mục cha")?)
        .map_err(|err| err.to_string())?;
    std::fs::write(&unit, "[Service]\nExecStart=/tu/viet\n").map_err(|err| err.to_string())?;
    let o = e.run(&["install", "--daemon"])?;
    assert_eq!(o.status.code(), Some(2), "{o:?}");
    assert!(String::from_utf8_lossy(&o.stderr).contains("không ghi đè"));
    assert_eq!(
        std::fs::read_to_string(&unit).map_err(|err| err.to_string())?,
        "[Service]\nExecStart=/tu/viet\n"
    );
    // Gỡ không cờ khi daemon chưa cài qua Tsu Guard ⇒ không đụng unit tự viết.
    assert!(e.run(&["uninstall", "--daemon"])?.status.success());
    assert!(unit.exists());
    Ok(())
}

#[test]
fn status_lists_active_targets() -> Result<(), String> {
    let e = Env::new("status")?;
    let o = e.run(&["install", "--status", "--json"])?;
    assert!(o.status.success(), "{o:?}");
    assert_eq!(stdout(&o).trim(), r#"{"active":[]}"#);
    // Nhật ký có mục claude đang cài ⇒ báo; mục đã gỡ ⇒ không báo.
    let log = e.root.join("data/install-log.jsonl");
    std::fs::create_dir_all(e.root.join("data")).map_err(|err| err.to_string())?;
    std::fs::write(
        &log,
        concat!(
            r#"{"action":"install","target":"claude","file":"/x/settings.json"}"#,
            "\n",
            r#"{"action":"install","target":"git","file":"/x/.gitconfig"}"#,
            "\n",
            r#"{"action":"uninstall","target":"git","file":"/x/.gitconfig"}"#,
            "\n"
        ),
    )
    .map_err(|err| err.to_string())?;
    let o = e.run(&["install", "--status", "--json"])?;
    assert_eq!(stdout(&o).trim(), r#"{"active":["claude"]}"#);
    assert!(e.run(&["install", "--status", "--rác"])?.status.code() == Some(2));
    Ok(())
}
