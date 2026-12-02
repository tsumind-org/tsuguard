//! Thao tác ghi do người dùng yêu cầu từ khay (P4a): thêm tệp vào `.gitignore`, đánh dấu dương tính giả trong
//! `.tsuguard.toml`. Ranh giới tin cậy:
//!
//! - Khay chỉ gửi `id` cảnh báo; đường dẫn lấy từ SQLite của daemon (do chính S4 ghi), không bao giờ từ client.
//! - Tệp phải còn tồn tại, là tệp thường, và **sau khi giải symlink** vẫn nằm trong repo git chứa nó (không ghi
//!   ra ngoài repo, không chạm `.git/`). `.gitignore`/`.tsuguard.toml` là symlink ⇒ từ chối.
//! - Ghi nguyên tử (tệp tạm cùng thư mục + đổi tên), một thao tác một lúc (khoá toàn cục).
//! - `.tsuguard.toml` sau khi thêm phải phân tích được, nếu không thì không ghi.
//! - Không đọc/ghi giá trị secret: chỉ đường dẫn và vân tay HMAC.

use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;
use tsuguard_core::scan::{git_ignored, git_tracked, repo_root};

static WRITE_LOCK: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Added,
    AlreadyPresent,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ActionResult {
    pub outcome: Outcome,
    /// Tệp đã ghi (hoặc lẽ ra ghi).
    pub file: PathBuf,
    /// Đường dẫn tương đối của tệp chứa secret trong repo.
    pub relative: String,
    /// Lưu ý cho người dùng (vd. tệp đã được git theo dõi - `.gitignore` không đủ).
    pub warning: Option<String>,
}

struct Located {
    root: PathBuf,
    relative: String,
}

fn locate(path: &str) -> Result<Located, String> {
    let given = Path::new(path);
    if !given.is_absolute() {
        return Err("đường dẫn cảnh báo không tuyệt đối".into());
    }
    let file = std::fs::canonicalize(given)
        .map_err(|e| format!("tệp không còn tồn tại hoặc không đọc được ({e})"))?;
    if !std::fs::metadata(&file)
        .map_err(|e| e.to_string())?
        .is_file()
    {
        return Err("không phải tệp thường".into());
    }
    let parent = file.parent().ok_or("tệp không có thư mục cha")?;
    let root = repo_root(parent).ok_or("tệp không nằm trong repo git")?;
    let root = std::fs::canonicalize(&root).map_err(|e| e.to_string())?;
    let relative = file
        .strip_prefix(&root)
        .map_err(|_| "tệp nằm ngoài repo sau khi giải symlink - từ chối".to_owned())?;
    let mut parts = Vec::new();
    for component in relative.components() {
        match component {
            Component::Normal(part) => {
                let part = part.to_str().ok_or("tên tệp không phải UTF-8")?;
                if part == ".git" {
                    return Err("không thao tác trong .git/".into());
                }
                if part.contains(['\n', '\r']) {
                    return Err("tên tệp chứa ký tự xuống dòng".into());
                }
                parts.push(part.to_owned());
            }
            _ => return Err("đường dẫn tương đối bất thường".into()),
        }
    }
    if parts.is_empty() {
        return Err("đường dẫn rỗng".into());
    }
    Ok(Located {
        root,
        relative: parts.join("/"),
    })
}

/// Mẫu `.gitignore` khớp đúng một tệp: neo gốc repo, thoát ký tự glob/đặc biệt.
pub fn gitignore_pattern(relative: &str) -> String {
    let mut out = String::from("/");
    let trimmed = relative.trim_end_matches(' ');
    for ch in trimmed.chars() {
        if matches!(ch, '\\' | '*' | '?' | '[' | ']' | '!' | '#') {
            out.push('\\');
        }
        out.push(ch);
    }
    for _ in 0..relative.len() - trimmed.len() {
        out.push_str("\\ ");
    }
    out
}

fn refuse_symlink(path: &Path) -> Result<(), String> {
    match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() => {
            Err(format!("{} là symlink - từ chối ghi", path.display()))
        }
        Ok(meta) if !meta.is_file() => Err(format!("{} không phải tệp thường", path.display())),
        _ => Ok(()),
    }
}

fn read_existing(path: &Path) -> Result<String, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// Ghi nguyên tử; giữ quyền của tệp cũ (tệp mới: 644 như tệp thường trong repo).
fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let dir = path.parent().ok_or("không có thư mục cha")?;
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("tên tệp lạ")?;
    let tmp = dir.join(format!(".{name}.tsuguard-{}.tmp", std::process::id()));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        let mode = std::fs::metadata(path).map_or(0o644, |m| m.permissions().mode() & 0o777);
        options.mode(mode);
    }
    let result = options
        .open(&tmp)
        .and_then(|mut file| {
            file.write_all(text.as_bytes())?;
            file.sync_all()
        })
        .and_then(|()| std::fs::rename(&tmp, path));
    if let Err(e) = result {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("{}: {e}", path.display()));
    }
    Ok(())
}

fn append_block(existing: &str, block: &str) -> String {
    let mut text = existing.to_owned();
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(block);
    text
}

/// Thêm đúng tệp của cảnh báo vào `.gitignore` ở gốc repo.
pub fn add_gitignore(path: &str) -> Result<ActionResult, String> {
    let _guard = WRITE_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let Located { root, relative } = locate(path)?;
    let file = root.join(".gitignore");
    let warning = git_tracked(&root, &relative).then(|| {
        format!(
            "Tệp đã được git theo dõi: .gitignore không gỡ nó khỏi repo. Chạy `git rm --cached -- {relative}`; \
             nếu đã push thì coi secret là đã lộ và thu hồi/xoay ngay."
        )
    });
    if git_ignored(&root, &relative) {
        return Ok(ActionResult {
            outcome: Outcome::AlreadyPresent,
            file,
            relative,
            warning,
        });
    }
    refuse_symlink(&file)?;
    let existing = read_existing(&file)?;
    let block = format!(
        "# Tsu Guard: tệp chứa secret\n{}\n",
        gitignore_pattern(&relative)
    );
    write_atomic(&file, &append_block(&existing, &block))?;
    if !git_ignored(&root, &relative) {
        return Err(format!(
            "đã thêm vào {} nhưng git vẫn chưa bỏ qua tệp (có mẫu phủ định `!` phía sau?) - kiểm tra lại",
            file.display()
        ));
    }
    Ok(ActionResult {
        outcome: Outcome::Added,
        file,
        relative,
        warning,
    })
}

fn valid_fingerprint(fingerprint: &str) -> bool {
    fingerprint.len() == 32
        && fingerprint
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Ghi vân tay vào `[[allow]]` của `.tsuguard.toml` ở gốc repo.
pub fn mark_false_positive(path: &str, fingerprint: &str) -> Result<ActionResult, String> {
    if !valid_fingerprint(fingerprint) {
        return Err("vân tay không hợp lệ (cần 32 ký tự hex thường)".into());
    }
    let _guard = WRITE_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let Located { root, relative } = locate(path)?;
    let file = root.join(".tsuguard.toml");
    refuse_symlink(&file)?;
    let existing = read_existing(&file)?;
    if existing.contains(&format!("\"{fingerprint}\"")) {
        return Ok(ActionResult {
            outcome: Outcome::AlreadyPresent,
            file,
            relative,
            warning: None,
        });
    }
    let block = format!(
        "\n[[allow]]\nfingerprint = \"{fingerprint}\"\nfingerprint_alg = \"{}\"\nreason = \"dương tính giả - đánh dấu qua Tsu Guard ({})\"\n",
        tsuguard_core::secret::FINGERPRINT_ALG,
        relative.replace(['"', '\\'], "_")
    );
    let text = append_block(&existing, &block);
    let mut check = tsuguard_core::config::Config::default();
    check
        .merge_toml(&text, &file.display().to_string())
        .map_err(|e| {
            format!(
                "{} hiện có lỗi cú pháp, không ghi thêm: {e}",
                file.display()
            )
        })?;
    write_atomic(&file, &text)?;
    Ok(ActionResult {
        outcome: Outcome::Added,
        file,
        relative,
        warning: None,
    })
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::process::Command;

    fn repo(name: &str) -> Result<PathBuf, String> {
        let dir = std::env::temp_dir().join(format!("tsuguard-act-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("cfg")).map_err(|e| e.to_string())?;
        let ok = Command::new("git")
            .args(["init", "-q"])
            .arg(&dir)
            .status()
            .map_err(|e| e.to_string())?
            .success();
        assert!(ok);
        std::fs::canonicalize(&dir).map_err(|e| e.to_string())
    }

    #[test]
    fn pattern_escapes_glob_and_specials() {
        assert_eq!(gitignore_pattern("cfg/.env"), "/cfg/.env");
        assert_eq!(
            gitignore_pattern("a/#b*[1]!.txt"),
            "/a/\\#b\\*\\[1\\]\\!.txt"
        );
        assert_eq!(gitignore_pattern("x "), "/x\\ ");
    }

    #[test]
    fn adds_exact_file_once_and_keeps_existing_lines() -> Result<(), String> {
        let root = repo("gi")?;
        std::fs::write(root.join(".gitignore"), "target/").map_err(|e| e.to_string())?;
        let secret = root.join("cfg/.env.local");
        std::fs::write(&secret, "X=1\n").map_err(|e| e.to_string())?;
        let path = secret.display().to_string();
        let first = add_gitignore(&path)?;
        assert_eq!(first.outcome, Outcome::Added);
        assert_eq!(first.relative, "cfg/.env.local");
        assert!(first.warning.is_none());
        let text = std::fs::read_to_string(root.join(".gitignore")).map_err(|e| e.to_string())?;
        assert!(text.starts_with("target/\n# Tsu Guard"), "{text}");
        assert!(text.ends_with("/cfg/.env.local\n"));
        assert_eq!(add_gitignore(&path)?.outcome, Outcome::AlreadyPresent);
        Ok(())
    }

    #[test]
    fn refuses_symlink_escape_and_symlinked_gitignore() -> Result<(), String> {
        let root = repo("sym")?;
        let outside = root.with_extension("outside");
        std::fs::create_dir_all(&outside).map_err(|e| e.to_string())?;
        std::fs::write(outside.join("victim"), "x").map_err(|e| e.to_string())?;
        std::os::unix::fs::symlink(outside.join("victim"), root.join("link"))
            .map_err(|e| e.to_string())?;
        let err = add_gitignore(&root.join("link").display().to_string())
            .err()
            .unwrap_or_default();
        assert!(
            err.contains("không nằm trong repo") || err.contains("ngoài repo"),
            "{err}"
        );
        std::os::unix::fs::symlink(outside.join("victim"), root.join(".gitignore"))
            .map_err(|e| e.to_string())?;
        std::fs::write(root.join("a.env"), "x").map_err(|e| e.to_string())?;
        let err = add_gitignore(&root.join("a.env").display().to_string())
            .err()
            .unwrap_or_default();
        assert!(err.contains("symlink"), "{err}");
        assert_eq!(
            std::fs::read_to_string(outside.join("victim"))
                .ok()
                .as_deref(),
            Some("x")
        );
        let err = add_gitignore("relative/path").err().unwrap_or_default();
        assert!(err.contains("không tuyệt đối"));
        Ok(())
    }

    #[test]
    fn warns_when_file_is_tracked() -> Result<(), String> {
        let root = repo("tracked")?;
        std::fs::write(root.join("k.env"), "x").map_err(|e| e.to_string())?;
        Command::new("git")
            .arg("-C")
            .arg(&root)
            .args(["add", "k.env"])
            .status()
            .map_err(|e| e.to_string())?;
        let result = add_gitignore(&root.join("k.env").display().to_string())?;
        assert!(
            result
                .warning
                .is_some_and(|w| w.contains("git rm --cached"))
        );
        Ok(())
    }

    #[test]
    fn false_positive_appends_valid_allow_once() -> Result<(), String> {
        let root = repo("fp")?;
        std::fs::write(root.join(".tsuguard.toml"), "# cấu hình repo\n")
            .map_err(|e| e.to_string())?;
        std::fs::write(root.join("x.txt"), "x").map_err(|e| e.to_string())?;
        let path = root.join("x.txt").display().to_string();
        let fp = "0123456789abcdef0123456789abcdef";
        assert!(mark_false_positive(&path, "../../etc").is_err());
        assert_eq!(mark_false_positive(&path, fp)?.outcome, Outcome::Added);
        assert_eq!(
            mark_false_positive(&path, fp)?.outcome,
            Outcome::AlreadyPresent
        );
        let text =
            std::fs::read_to_string(root.join(".tsuguard.toml")).map_err(|e| e.to_string())?;
        let mut config = tsuguard_core::config::Config::default();
        config.merge_toml(&text, "t")?;
        assert_eq!(text.matches("[[allow]]").count(), 1);
        assert!(
            text.contains("fingerprint_alg = \"hmac-sha256-128\""),
            "{text}"
        );
        // Tệp cấu hình hỏng ⇒ không ghi thêm.
        std::fs::write(root.join(".tsuguard.toml"), "[[allow\n").map_err(|e| e.to_string())?;
        let other = "fedcba9876543210fedcba9876543210";
        assert!(mark_false_positive(&path, other).is_err());
        Ok(())
    }
}
