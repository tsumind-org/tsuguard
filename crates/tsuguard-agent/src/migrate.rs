//! Chép một lần chỗ cũ ⇒ chỗ mới (`INSTALL_LOCATIONS.md` mục 6, Phase DP-0003, `docs/ARCHITECTURE.md` mục 8).
//!
//! - Chỉ chạy khi chỗ mới trống (không có hoặc thư mục rỗng) và chỗ cũ có dữ liệu. CHÉP, không chuyển: chỗ cũ giữ
//!   nguyên từng byte (giữ ít nhất tới TM11 của bộ quy ước).
//! - Chép vào thư mục tạm cạnh chỗ mới, kiểm sha256 + độ dài từng tệp, ghi dấu `migrated-from.json`, rồi đổi tên
//!   nguyên tử thành chỗ mới ⇒ chép dở (mất điện, bị giết) không bao giờ để lại chỗ mới thiếu tệp; lần chạy sau chép lại.
//! - Khoá DPAPI (entropy cố định, không gắn đường dẫn), mốc neo (`seq`, `hash`, MAC theo khoá) và lịch sử HMAC không
//!   chứa đường dẫn ⇒ bản chép byte-y-hệt kiểm toàn vẹn đạt ở chỗ mới. Mốc neo phía Windows của bản WSL đổi tên theo
//!   thư mục dữ liệu mới: `keystore::open` nhận lại mốc neo cũ (chỉ khi MAC đúng khoá của mình).
//! - Lỗi ⇒ tiến trình này dùng tiếp chỗ cũ (`paths::use_legacy_for_this_process`), không mở chỗ mới trống song song.

use crate::paths::{self, Kind};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Dấu đã chuyển, nằm trong chỗ mới.
pub const MARKER: &str = "migrated-from.json";
/// Thư mục tạm bỏ đi sau thời gian này coi là của lần chạy chết giữa chừng.
const STALE: Duration = Duration::from_secs(600);
/// Không chép: tệp tạm S5 (nay ở `cache_dir`), socket của bản di động. `update/` CHÉP: bản kê đã ký giữ khoá dính.
const DATA_SKIP: &[&str] = &["tmp", "agent.sock"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Chỗ mới đã có dữ liệu, hoặc chỗ cũ không có gì.
    NotNeeded,
    /// Đã chép: số tệp, tổng byte, số mục bỏ qua (liên kết, socket, tệp đặc biệt).
    Copied {
        files: usize,
        bytes: u64,
        skipped: usize,
    },
}

/// Kết quả chép mặc định của máy này.
#[derive(Debug, Default)]
pub struct Report {
    pub copied: Vec<(PathBuf, PathBuf, Outcome)>,
}

/// Chép chỗ cũ của cấu hình rồi dữ liệu sang chỗ mới (bỏ qua khi đặt `TSUGUARD_HOME`). Gọi đầu mọi lệnh, trước khi
/// bất cứ gì tạo thư mục mới. Rẻ khi không cần (hai lần `read_dir`).
pub fn run_default() -> Result<Report, String> {
    let mut report = Report::default();
    for (kind, skip) in [(Kind::Config, &[][..]), (Kind::Data, DATA_SKIP)] {
        let Some(from) = paths::legacy_dir(kind) else {
            continue;
        };
        let to = match kind {
            Kind::Config => paths::config_dir(),
            _ => paths::data_dir(),
        };
        match migrate_dir(&from, &to, skip) {
            Ok(Outcome::NotNeeded) => {}
            Ok(o) => report.copied.push((from, to, o)),
            Err(e) => {
                paths::use_legacy_for_this_process();
                return Err(format!(
                    "chưa chép được {} ⇒ {}: {e}. Lần này dùng tiếp chỗ cũ, lần chạy sau thử lại.",
                    from.display(),
                    to.display()
                ));
            }
        }
    }
    Ok(report)
}

/// Mục do bản cài KHÁC ghi vào chỗ mới trước khi bản này kịp chép: thư mục dữ liệu Windows
/// `%LOCALAPPDATA%\TsuMIND\TsuGuard\Data` cũng là nơi các bản WSL đặt mốc neo riêng (`anchors\wsl-<id>.json`,
/// `keystore::windows_anchor_for`). Không tính khi xét "chỗ mới trống" và được gộp vào bản chép (bản đang có ở chỗ mới
/// thắng - mới hơn).
const SHARED: &[&str] = &["anchors"];

fn has_entries(dir: &Path) -> bool {
    std::fs::read_dir(dir).is_ok_and(|mut it| it.next().is_some())
}

/// Chỗ mới có dữ liệu của CHÍNH bản này (bỏ qua `SHARED`).
fn has_own_entries(dir: &Path) -> bool {
    std::fs::read_dir(dir).is_ok_and(|it| {
        it.filter_map(Result::ok)
            .any(|e| !SHARED.iter().any(|s| e.file_name() == *s))
    })
}

/// Chép `from` ⇒ `to` khi `to` trống. `skip`: tên mục cấp đầu không chép.
pub fn migrate_dir(from: &Path, to: &Path, skip: &[&str]) -> Result<Outcome, String> {
    if has_own_entries(to) || !from.is_dir() {
        return Ok(Outcome::NotNeeded);
    }
    if to.starts_with(from) || from.starts_with(to) {
        return Err("chỗ cũ và chỗ mới lồng nhau - không chép".into());
    }
    let wanted = std::fs::read_dir(from)
        .map_err(|e| format!("{}: {e}", from.display()))?
        .filter_map(Result::ok)
        .any(|e| !skip.iter().any(|s| e.file_name() == *s));
    if !wanted {
        return Ok(Outcome::NotNeeded);
    }
    let parent = to
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or("chỗ mới không có thư mục cha")?;
    paths::create_private_dir(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    let name = to
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let prefix = format!(".{name}.migrating-");
    clean_stale(parent, &prefix);
    let staging = parent.join(format!("{prefix}{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&staging);
    let result = copy_verified(from, &staging, skip).and_then(|stats| {
        merge_shared(to, &staging)?;
        write_marker(&staging, from, &stats)?;
        Ok(stats)
    });
    let stats = match result {
        Ok(s) => s,
        Err(e) => {
            let _ = std::fs::remove_dir_all(&staging);
            return Err(e);
        }
    };
    // Chỗ mới là thư mục rỗng (vd. do bản cũ tạo) ⇒ bỏ để đổi tên được trên mọi HĐH. Không rỗng ⇒ `remove_dir` lỗi, giữ.
    let _ = std::fs::remove_dir(to);
    // Chỗ mới chỉ có mục dùng chung (đã gộp vào bản chép) ⇒ dời sang bên rồi mới đổi tên; hỏng ⇒ trả về chỗ cũ.
    let aside = parent.join(format!(".{name}.replaced-{}", std::process::id()));
    let moved_aside = has_entries(to) && std::fs::rename(to, &aside).is_ok();
    let renamed = std::fs::rename(&staging, to);
    if moved_aside {
        if renamed.is_ok() {
            let _ = std::fs::remove_dir_all(&aside);
        } else if std::fs::rename(&aside, to).is_err() {
            // Không trả về được (có tiến trình vừa tạo lại chỗ mới): giữ `aside`, không xoá gì.
        }
    }
    match renamed {
        Ok(()) => Ok(Outcome::Copied {
            files: stats.files,
            bytes: stats.bytes,
            skipped: stats.skipped,
        }),
        Err(e) => {
            let _ = std::fs::remove_dir_all(&staging);
            if has_own_entries(to) {
                // Tiến trình khác vừa chép xong trước.
                Ok(Outcome::NotNeeded)
            } else {
                Err(format!(
                    "đổi tên {} ⇒ {}: {e}",
                    staging.display(),
                    to.display()
                ))
            }
        }
    }
}

/// Chép đè các tệp `SHARED` đang có ở `to` vào bản chép (bản ở chỗ mới do bản cài khác ghi gần đây hơn).
fn merge_shared(to: &Path, staging: &Path) -> Result<(), String> {
    for name in SHARED {
        let src = to.join(name);
        // Thư mục con là liên kết tượng trưng ⇒ bỏ qua (không kéo tệp ngoài `<sp>/` vào, `INSTALL_LOCATIONS.md` mục 5).
        if !std::fs::symlink_metadata(&src).is_ok_and(|m| m.is_dir()) {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&src) else {
            continue;
        };
        let dst = staging.join(name);
        paths::create_private_dir(&dst).map_err(|e| format!("{}: {e}", dst.display()))?;
        for e in entries.filter_map(Result::ok) {
            let p = e.path();
            if std::fs::symlink_metadata(&p).is_ok_and(|m| m.is_file()) {
                copy_one(&p, &dst.join(e.file_name()))?;
            }
        }
    }
    Ok(())
}

#[derive(Debug, Default)]
struct Stats {
    files: usize,
    bytes: u64,
    skipped: usize,
}

fn clean_stale(parent: &Path, prefix: &str) {
    let Ok(it) = std::fs::read_dir(parent) else {
        return;
    };
    for e in it.filter_map(Result::ok) {
        let old = e
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age > STALE);
        if old && e.file_name().to_string_lossy().starts_with(prefix) {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
}

fn copy_verified(from: &Path, to: &Path, skip: &[&str]) -> Result<Stats, String> {
    let mut stats = Stats::default();
    paths::create_private_dir(to).map_err(|e| format!("{}: {e}", to.display()))?;
    let mut stack = vec![(from.to_path_buf(), to.to_path_buf(), true)];
    while let Some((src_dir, dst_dir, top)) = stack.pop() {
        let entries =
            std::fs::read_dir(&src_dir).map_err(|e| format!("{}: {e}", src_dir.display()))?;
        for e in entries {
            let e = e.map_err(|e| format!("{}: {e}", src_dir.display()))?;
            let name = e.file_name();
            if top && skip.iter().any(|s| name == *s) {
                continue;
            }
            let (src, dst) = (e.path(), dst_dir.join(&name));
            // `symlink_metadata`: không đi theo liên kết (không kéo tệp ngoài thư mục vào).
            let meta =
                std::fs::symlink_metadata(&src).map_err(|e| format!("{}: {e}", src.display()))?;
            if meta.is_dir() {
                paths::create_private_dir(&dst).map_err(|e| format!("{}: {e}", dst.display()))?;
                stack.push((src, dst, false));
            } else if meta.is_file() {
                stats.bytes += copy_one(&src, &dst)?;
                stats.files += 1;
            } else {
                stats.skipped += 1;
            }
        }
    }
    Ok(stats)
}

/// Chép một tệp (giữ quyền; Unix ép 600) rồi đọc lại hai bên so sha256 + độ dài.
fn copy_one(src: &Path, dst: &Path) -> Result<u64, String> {
    let n = std::fs::copy(src, dst).map_err(|e| format!("{}: {e}", src.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dst, std::fs::Permissions::from_mode(0o600))
            .map_err(|e| format!("{}: {e}", dst.display()))?;
    }
    let digest = |p: &Path| {
        std::fs::read(p)
            .map(|b| (b.len() as u64, tsuguard_core::hash::sha256_hex(&b)))
            .map_err(|e| format!("{}: {e}", p.display()))
    };
    let (a, b) = (digest(src)?, digest(dst)?);
    if a != b || a.0 != n {
        return Err(format!("{}: bản chép khác bản gốc", dst.display()));
    }
    Ok(n)
}

fn write_marker(staging: &Path, from: &Path, stats: &Stats) -> Result<(), String> {
    let at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let marker = serde_json::json!({
        "v": 1,
        "from": from.display().to_string(),
        "at": at,
        "files": stats.files,
        "bytes": stats.bytes,
        "skipped": stats.skipped,
        "by": env!("CARGO_PKG_VERSION"),
    });
    let path = staging.join(MARKER);
    paths::write_private_atomic(&path, marker.to_string().as_bytes())
        .map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("tsuguard-migrate-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    fn put(p: &Path, data: &[u8]) {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).ok();
        }
        std::fs::write(p, data).ok();
    }

    #[test]
    fn chep_du_tep_giu_cho_cu_bo_bo_dem() -> Result<(), String> {
        let root = temp("du");
        let (old, new) = (root.join("old"), root.join("new/tsumind/tsuguard"));
        put(&old.join("history.jsonl"), b"{\"seq\":1}\n");
        put(&old.join("anchors/wsl-1.json"), b"{}");
        put(&old.join("tmp/x"), b"tam");
        let o = migrate_dir(&old, &new, DATA_SKIP)?;
        assert_eq!(
            o,
            Outcome::Copied {
                files: 2,
                bytes: 12,
                skipped: 0
            }
        );
        assert_eq!(
            std::fs::read(new.join("history.jsonl")).ok(),
            Some(b"{\"seq\":1}\n".to_vec())
        );
        assert!(new.join("anchors/wsl-1.json").is_file());
        assert!(new.join(MARKER).is_file());
        assert!(!new.join("tmp").exists());
        // Chỗ cũ giữ nguyên.
        assert!(old.join("history.jsonl").is_file() && old.join("tmp/x").is_file());
        // Lần hai: chỗ mới đã có ⇒ không chép đè.
        put(&old.join("history.jsonl"), b"moi-hon");
        assert_eq!(migrate_dir(&old, &new, DATA_SKIP)?, Outcome::NotNeeded);
        assert_eq!(
            std::fs::read(new.join("history.jsonl")).ok(),
            Some(b"{\"seq\":1}\n".to_vec())
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(new.join("history.jsonl"))
                .map(|m| m.permissions().mode() & 0o777);
            assert_eq!(mode.ok(), Some(0o600));
            let dmode = std::fs::metadata(&new).map(|m| m.permissions().mode() & 0o777);
            assert_eq!(dmode.ok(), Some(0o700));
        }
        let _ = std::fs::remove_dir_all(&root);
        Ok(())
    }

    #[test]
    fn khong_co_du_lieu_cu_thi_khong_lam_gi() -> Result<(), String> {
        let root = temp("trong");
        let (old, new) = (root.join("old"), root.join("new"));
        assert_eq!(migrate_dir(&old, &new, DATA_SKIP)?, Outcome::NotNeeded);
        assert!(!new.exists());
        // Chỗ cũ chỉ có tệp tạm ⇒ không có gì đáng chép.
        put(&old.join("tmp/x"), b"x");
        assert_eq!(migrate_dir(&old, &new, DATA_SKIP)?, Outcome::NotNeeded);
        assert!(!new.exists());
        let _ = std::fs::remove_dir_all(&root);
        Ok(())
    }

    #[test]
    fn cho_moi_rong_van_chep_cho_moi_co_du_lieu_thi_khong() -> Result<(), String> {
        let root = temp("rong");
        let (old, new) = (root.join("old"), root.join("new"));
        put(&old.join("config.toml"), b"a=1");
        std::fs::create_dir_all(&new).map_err(|e| e.to_string())?;
        assert!(matches!(
            migrate_dir(&old, &new, &[])?,
            Outcome::Copied { files: 1, .. }
        ));
        let other = root.join("other");
        put(&other.join("config.toml"), b"cua-toi");
        assert_eq!(migrate_dir(&old, &other, &[])?, Outcome::NotNeeded);
        assert_eq!(
            std::fs::read(other.join("config.toml")).ok(),
            Some(b"cua-toi".to_vec())
        );
        let _ = std::fs::remove_dir_all(&root);
        Ok(())
    }

    #[test]
    fn chep_do_thi_lan_sau_chep_lai_tu_dau() -> Result<(), String> {
        let root = temp("do");
        let (old, new) = (root.join("old"), root.join("new"));
        put(&old.join("history.jsonl"), b"h");
        put(&old.join("fingerprint.key"), b"k");
        // Mô phỏng lần chạy chết giữa chừng: thư mục tạm thiếu tệp, cũ hơn ngưỡng.
        let dead = root.join(".new.migrating-1");
        put(&dead.join("history.jsonl"), b"h");
        let past = SystemTime::now() - STALE - Duration::from_secs(60);
        // Windows: mở thư mục phải có FILE_FLAG_BACKUP_SEMANTICS + quyền ghi thuộc tính.
        #[cfg(windows)]
        let dir = {
            use std::os::windows::fs::OpenOptionsExt;
            std::fs::OpenOptions::new()
                .write(true)
                .custom_flags(0x0200_0000)
                .open(&dead)
        };
        #[cfg(not(windows))]
        let dir = std::fs::File::open(&dead);
        dir.and_then(|f| f.set_modified(past))
            .map_err(|e| e.to_string())?;
        assert!(!new.exists(), "chép dở không được để lại chỗ mới");
        assert!(matches!(
            migrate_dir(&old, &new, &[])?,
            Outcome::Copied { files: 2, .. }
        ));
        assert!(new.join("fingerprint.key").is_file());
        assert!(!dead.exists(), "thư mục tạm chết phải được dọn");
        let leftovers = std::fs::read_dir(&root)
            .map(|it| {
                it.filter_map(Result::ok)
                    .filter(|e| e.file_name().to_string_lossy().contains("migrating"))
                    .count()
            })
            .unwrap_or(0);
        assert_eq!(leftovers, 0);
        let _ = std::fs::remove_dir_all(&root);
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn khong_di_theo_lien_ket() -> Result<(), String> {
        let root = temp("lk");
        let (old, new) = (root.join("old"), root.join("new"));
        put(&root.join("ngoai/bi-mat"), b"s");
        put(&old.join("history.jsonl"), b"h");
        std::os::unix::fs::symlink(root.join("ngoai"), old.join("lk"))
            .map_err(|e| e.to_string())?;
        assert_eq!(
            migrate_dir(&old, &new, &[])?,
            Outcome::Copied {
                files: 1,
                bytes: 1,
                skipped: 1
            }
        );
        assert!(!new.join("lk").exists());
        let _ = std::fs::remove_dir_all(&root);
        Ok(())
    }

    #[test]
    fn tu_choi_long_nhau() {
        let root = temp("long");
        put(&root.join("old/a"), b"a");
        assert!(migrate_dir(&root.join("old"), &root.join("old/new"), &[]).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// `INSTALL_LOCATIONS.md` mục 5: `anchors/` ở chỗ mới là liên kết ra ngoài `<sp>/` ⇒ không gộp tệp ngoài vào.
    #[cfg(unix)]
    #[test]
    fn gop_anchors_khong_theo_lien_ket() -> Result<(), String> {
        let root = temp("gop-lk");
        let (old, new) = (root.join("old"), root.join("new"));
        put(&old.join("history.jsonl"), b"h");
        put(
            &root.join("ngoai/may-agent.env"),
            b"TOKEN=test-token-not-real",
        );
        std::fs::create_dir_all(&new).map_err(|e| e.to_string())?;
        std::os::unix::fs::symlink(root.join("ngoai"), new.join("anchors"))
            .map_err(|e| e.to_string())?;
        assert!(matches!(
            migrate_dir(&old, &new, DATA_SKIP)?,
            Outcome::Copied { .. }
        ));
        assert!(new.join("history.jsonl").is_file());
        assert!(!new.join("anchors/may-agent.env").exists());
        let _ = std::fs::remove_dir_all(&root);
        Ok(())
    }

    /// Windows: bản WSL đã ghi mốc neo vào `Data\anchors` trước khi bản Windows gốc chạy ⇒ vẫn chép, giữ mốc neo đó.
    #[test]
    fn cho_moi_chi_co_anchors_cua_ban_khac_van_chep_va_gop() -> Result<(), String> {
        let root = temp("gop");
        let (old, new) = (root.join("old"), root.join("new"));
        put(&old.join("wsl.json"), b"[\"Ubuntu\"]");
        put(&old.join("history.key.dpapi"), b"blob");
        put(&old.join("anchors/wsl-cu.json"), b"cu");
        put(&old.join("anchors/wsl-chung.json"), b"cu-hon");
        put(&new.join("anchors/wsl-moi.json"), b"moi");
        put(&new.join("anchors/wsl-chung.json"), b"moi-hon");
        assert!(matches!(
            migrate_dir(&old, &new, DATA_SKIP)?,
            Outcome::Copied { .. }
        ));
        let read = |p: &str| std::fs::read(new.join(p)).ok();
        assert_eq!(read("wsl.json"), Some(b"[\"Ubuntu\"]".to_vec()));
        assert_eq!(read("history.key.dpapi"), Some(b"blob".to_vec()));
        assert_eq!(read("anchors/wsl-cu.json"), Some(b"cu".to_vec()));
        assert_eq!(read("anchors/wsl-moi.json"), Some(b"moi".to_vec()));
        assert_eq!(read("anchors/wsl-chung.json"), Some(b"moi-hon".to_vec()));
        assert!(new.join(MARKER).is_file());
        let rac = std::fs::read_dir(&root)
            .map(|it| {
                it.filter_map(Result::ok)
                    .filter(|e| e.file_name().to_string_lossy().starts_with('.'))
                    .count()
            })
            .unwrap_or(0);
        assert_eq!(rac, 0, "không sót thư mục tạm/dời sang bên");
        // Lần sau: đã có dữ liệu riêng ⇒ không chép nữa.
        assert_eq!(migrate_dir(&old, &new, DATA_SKIP)?, Outcome::NotNeeded);
        let _ = std::fs::remove_dir_all(&root);
        Ok(())
    }
}
