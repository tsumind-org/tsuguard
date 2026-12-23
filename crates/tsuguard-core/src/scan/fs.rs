//! Duyệt thư mục và đọc tệp an toàn trước đầu vào thù địch: không theo symlink, không mở FIFO/thiết bị, giới hạn kích
//! thước, nhận diện nhị phân, giải mã UTF-16 có BOM.

use std::io::Read;
use std::path::{Path, PathBuf};

use crate::config::{Config, DEFAULT_SKIP_DIRS};

pub(crate) struct FileEntry {
    pub abs: PathBuf,
    /// Tương đối với gốc quét, dùng `/`.
    pub rel: String,
}

pub(crate) struct Walk {
    pub files: Vec<FileEntry>,
    /// Thư mục có `.git` (repo hoặc worktree/submodule) gặp trong lúc duyệt.
    pub repos: Vec<PathBuf>,
    pub errors: Vec<String>,
    /// Tệp/thư mục chỉ có trên đám mây (tương đối với gốc): không đọc, không đi vào ([`crate::cloud`]).
    pub cloud_only: Vec<String>,
}

pub(crate) fn rel_string(path: &Path) -> String {
    let s = path.to_string_lossy();
    if cfg!(windows) {
        s.replace('\\', "/")
    } else {
        s.into_owned()
    }
}

pub(crate) fn walk(root: &Path, config: &Config) -> Walk {
    let mut out = Walk {
        files: Vec::new(),
        repos: Vec::new(),
        errors: Vec::new(),
        cloud_only: Vec::new(),
    };
    if root.is_file() {
        let rel = root
            .file_name()
            .map(|n| rel_string(Path::new(n)))
            .unwrap_or_default();
        out.files.push(FileEntry {
            abs: root.to_path_buf(),
            rel,
        });
        return out;
    }
    let mut cloud_only = Vec::new();
    let walker = walkdir::WalkDir::new(root)
        .max_open(crate::MAX_OPEN_DIRS)
        .follow_links(false)
        .into_iter()
        .filter_entry(|e| {
            if e.depth() == 0 {
                return true;
            }
            let rel = rel_string(e.path().strip_prefix(root).unwrap_or(e.path()));
            if crate::cloud::entry_is_cloud_only(e) {
                cloud_only.push(rel);
                return false;
            }
            if e.file_type().is_dir() {
                let name = e.file_name().to_string_lossy();
                if DEFAULT_SKIP_DIRS.contains(&name.as_ref()) {
                    return false;
                }
            }
            !config.excluded(&rel)
        });
    for entry in walker {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                out.errors.push(e.to_string());
                continue;
            }
        };
        let ft = entry.file_type();
        if ft.is_dir() {
            let git = entry.path().join(".git");
            if git.symlink_metadata().is_ok() {
                out.repos.push(entry.path().to_path_buf());
                // `.git/config` có thể chứa token trong URL remote: quét riêng tệp này.
                let cfg = git.join("config");
                if cfg.is_file() {
                    let rel = rel_string(cfg.strip_prefix(root).unwrap_or(&cfg));
                    out.files.push(FileEntry { abs: cfg, rel });
                }
            }
            continue;
        }
        // Chỉ tệp thường. Symlink, FIFO, socket, thiết bị: bỏ (không đọc xuyên, không treo).
        if !ft.is_file() {
            continue;
        }
        let rel = rel_string(entry.path().strip_prefix(root).unwrap_or(entry.path()));
        out.files.push(FileEntry {
            abs: entry.into_path(),
            rel,
        });
    }
    out.cloud_only = cloud_only;
    out
}

pub(crate) enum Content {
    /// Bị allowlist đường dẫn toàn cục bỏ qua (lockfile, `node_modules/`...): không đọc.
    Skipped,
    /// Chỉ có trên đám mây: mở sẽ kéo dữ liệu qua mạng ⇒ không mở ([`crate::cloud`]).
    CloudOnly,
    Text(Vec<u8>),
    /// Đã quét xong, chỉ còn độ dài (để thống kê).
    TextLen(u64),
    Binary,
    TooLarge,
    Unreadable(String),
}

const BINARY_SNIFF: usize = 8000;

pub(crate) fn read_content(path: &Path, max: u64) -> Content {
    // Trước khi mở: với RECALL_ON_OPEN chính lệnh mở đã kích hoạt tải về.
    if crate::cloud::path_is_cloud_only(path) {
        return Content::CloudOnly;
    }
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // Tệp bị tráo thành FIFO giữa lúc duyệt và lúc mở: O_NONBLOCK để không treo, O_NOFOLLOW để không theo symlink.
        options.custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW);
    }
    let file = match options.open(path) {
        Ok(f) => f,
        Err(e) => return Content::Unreadable(e.to_string()),
    };
    let size = match file.metadata() {
        Ok(m) if !m.is_file() => return Content::Unreadable("không phải tệp thường".into()),
        Ok(m) if m.len() > max => return Content::TooLarge,
        Ok(m) => m.len(),
        Err(e) => return Content::Unreadable(e.to_string()),
    };
    // Cấp phát đúng cỡ một lần (tệp có thể lớn lên giữa chừng: `take` vẫn chặn ở max + 1).
    let mut data = Vec::with_capacity(usize::try_from(size).unwrap_or(0).saturating_add(1));
    if let Err(e) = file.take(max + 1).read_to_end(&mut data) {
        return Content::Unreadable(e.to_string());
    }
    if data.len() as u64 > max {
        return Content::TooLarge;
    }
    classify(data)
}

/// UTF-16 có BOM ⇒ chuyển UTF-8; có byte NUL trong 8 000 byte đầu ⇒ nhị phân.
pub(crate) fn classify(data: Vec<u8>) -> Content {
    let utf16 = |big: bool, body: &[u8]| -> Vec<u8> {
        let units = body.as_chunks::<2>().0.iter().map(|&c| {
            if big {
                u16::from_be_bytes(c)
            } else {
                u16::from_le_bytes(c)
            }
        });
        char::decode_utf16(units)
            .map(|r| r.unwrap_or(char::REPLACEMENT_CHARACTER))
            .collect::<String>()
            .into_bytes()
    };
    match data.get(..2) {
        Some([0xFF, 0xFE]) => return Content::Text(utf16(false, &data[2..])),
        Some([0xFE, 0xFF]) => return Content::Text(utf16(true, &data[2..])),
        _ => {}
    }
    if memchr::memchr(0, &data[..data.len().min(BINARY_SNIFF)]).is_some() {
        Content::Binary
    } else {
        Content::Text(data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf16_decoded_binary_detected() {
        let mut le = vec![0xFF, 0xFE];
        for u in "pw=1\n".encode_utf16() {
            le.extend(u.to_le_bytes());
        }
        assert!(matches!(classify(le), Content::Text(t) if t == b"pw=1\n"));
        assert!(matches!(classify(b"ab\0cd".to_vec()), Content::Binary));
        assert!(matches!(classify(vec![0xFF, 0xFE, 0x41]), Content::Text(_)));
    }
}
