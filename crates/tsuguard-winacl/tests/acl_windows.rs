//! Đọc DACL thật trên NTFS (chỉ Windows; chạy qua `scripts/test-windows.sh tsuguard_winacl acl_windows`).
//! Đặt ACL bằng `icacls` (chỉ trong test - sản phẩm không gọi `icacls`, ADR-0012).
#![cfg(windows)]

use std::path::{Path, PathBuf};
use std::process::Command;

use tsuguard_winacl::{Dacl, broad_readers_of, read_dacl};

fn icacls(path: &Path, args: &[&str]) {
    let out = Command::new("icacls").arg(path).args(args).output();
    assert!(
        out.as_ref().is_ok_and(|o| o.status.success()),
        "icacls {args:?}: {out:?}"
    );
}

struct Tmp(PathBuf);

impl Tmp {
    fn new(name: &str) -> Self {
        let p = std::env::temp_dir().join(format!("tsuguard-winacl-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).ok();
        Self(p)
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn me() -> String {
    format!("{}:F", std::env::var("USERNAME").unwrap_or_default())
}

#[test]
fn owner_only_then_everyone_then_deny() {
    let t = Tmp::new("file");
    let f = t.0.join(".env");
    std::fs::write(&f, "TEST_TOKEN=test-token-not-real\n").ok();

    icacls(&f, &["/inheritance:r", "/grant:r", &me()]);
    assert!(matches!(read_dacl(&f), Ok(Dacl::Entries(ref a)) if !a.is_empty()));
    assert_eq!(broad_readers_of(&f).ok(), Some(vec![]));

    icacls(&f, &["/grant", "*S-1-1-0:R"]);
    assert_eq!(broad_readers_of(&f).ok(), Some(vec!["Everyone"]));

    icacls(&f, &["/grant", "*S-1-5-32-545:(RX)"]);
    assert_eq!(broad_readers_of(&f).ok(), Some(vec!["Everyone", "Users"]));

    // icacls đặt ACE từ chối lên đầu (thứ tự chuẩn) ⇒ không nhóm nào đọc được.
    icacls(&f, &["/deny", "*S-1-1-0:(R)"]);
    assert_eq!(broad_readers_of(&f).ok(), Some(vec![]));
}

#[test]
fn directory_and_missing_path() {
    let t = Tmp::new("dir");
    let d = t.0.join(".ssh");
    std::fs::create_dir_all(&d).ok();
    icacls(&d, &["/inheritance:r", "/grant:r", &me()]);
    assert_eq!(broad_readers_of(&d).ok(), Some(vec![]));
    icacls(&d, &["/grant", "*S-1-5-11:(OI)(CI)(RX)"]);
    assert_eq!(broad_readers_of(&d).ok(), Some(vec!["Authenticated Users"]));

    assert!(read_dacl(&t.0.join("khong-ton-tai")).is_err());
}
