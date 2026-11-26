//! Lịch sử sự kiện chỉ-ghi-thêm (JSON Lines), mỗi mục nối chuỗi băm SHA-256 với mục trước.
//! Sửa/xoá/chèn một mục ở giữa ⇒ `verify` báo đúng số thứ tự. Giới hạn đã biết (THREAT_MODEL T-T2):
//! cắt bỏ phần đuôi hoặc viết lại toàn bộ chuỗi không bị phát hiện bằng băm thuần; P3 thêm HMAC với khoá
//! trong kho khoá hệ điều hành + mốc neo bên ngoài.

use crate::hash::sha256_hex;
use crate::posture::Finding;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;

pub const GENESIS: &str = "0000000000000000000000000000000000000000000000000000000000000000";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    /// Phát hiện mới xuất hiện.
    Opened { finding: Finding },
    /// Phát hiện trước đây không còn thấy ở lần quét này.
    Resolved { finding: Finding },
    /// Tóm tắt một lần quét (kể cả khi sạch) - để người dùng biết máy đã được kiểm lúc nào.
    Scan {
        open_findings: usize,
        probe_errors: Vec<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub seq: u64,
    /// Giây Unix (UTC).
    pub ts: i64,
    pub event: Event,
    pub prev: String,
    pub hash: String,
}

fn entry_hash(seq: u64, ts: i64, event: &Event, prev: &str) -> Result<String, HistoryError> {
    let body = serde_json::to_string(&(seq, ts, event, prev))
        .map_err(|e| HistoryError::Format(e.to_string()))?;
    Ok(sha256_hex(format!("{prev}\n{body}").as_bytes()))
}

#[derive(Debug)]
pub enum HistoryError {
    Io(std::io::Error),
    Format(String),
}

impl std::fmt::Display for HistoryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HistoryError::Io(e) => write!(f, "lỗi đọc/ghi lịch sử: {e}"),
            HistoryError::Format(e) => write!(f, "lịch sử sai định dạng: {e}"),
        }
    }
}

impl std::error::Error for HistoryError {}

impl From<std::io::Error> for HistoryError {
    fn from(e: std::io::Error) -> Self {
        HistoryError::Io(e)
    }
}

/// Kết quả kiểm chuỗi: `Ok` hoặc mục đầu tiên bị hỏng + lý do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Integrity {
    Ok { entries: usize },
    Broken { line: usize, reason: String },
}

/// Đọc toàn bộ lịch sử; dòng không phân tích được được báo qua `Integrity`, không panic.
pub fn load(path: &Path) -> Result<(Vec<Entry>, Integrity), HistoryError> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok((Vec::new(), Integrity::Ok { entries: 0 }));
        }
        Err(e) => return Err(e.into()),
    };
    let mut entries = Vec::new();
    let mut integrity = None;
    for (index, line) in BufReader::new(file).lines().enumerate() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        match serde_json::from_str::<Entry>(&line) {
            Ok(entry) => entries.push(entry),
            Err(e) => {
                integrity.get_or_insert(Integrity::Broken {
                    line: index + 1,
                    reason: format!("dòng không đọc được: {e}"),
                });
            }
        }
    }
    let integrity = integrity.unwrap_or_else(|| verify(&entries));
    Ok((entries, integrity))
}

pub fn verify(entries: &[Entry]) -> Integrity {
    let mut prev = GENESIS.to_owned();
    for (index, entry) in entries.iter().enumerate() {
        let broken = |reason: &str| Integrity::Broken {
            line: index + 1,
            reason: reason.to_owned(),
        };
        if entry.seq != index as u64 + 1 {
            return broken("số thứ tự không liên tục (mục bị xoá hoặc chèn)");
        }
        if entry.prev != prev {
            return broken("không nối với mục trước (mục trước bị sửa/xoá)");
        }
        match entry_hash(entry.seq, entry.ts, &entry.event, &entry.prev) {
            Ok(hash) if hash == entry.hash => prev = hash,
            _ => return broken("nội dung bị sửa (băm không khớp)"),
        }
    }
    Integrity::Ok {
        entries: entries.len(),
    }
}

/// Phát hiện đang mở = đã `Opened` mà chưa `Resolved`, theo thứ tự lịch sử.
pub fn open_findings(entries: &[Entry]) -> BTreeMap<String, Finding> {
    let mut open = BTreeMap::new();
    for entry in entries {
        match &entry.event {
            Event::Opened { finding } => {
                open.insert(finding.id.clone(), finding.clone());
            }
            Event::Resolved { finding } => {
                open.remove(&finding.id);
            }
            Event::Scan { .. } => {}
        }
    }
    open
}

#[derive(Debug, Default)]
pub struct ScanDelta {
    pub opened: Vec<Finding>,
    pub resolved: Vec<Finding>,
    pub integrity_before: Option<Integrity>,
}

fn open_for_append(path: &Path) -> Result<File, HistoryError> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
        restrict_permissions(dir, 0o700)?;
    }
    let mut options = OpenOptions::new();
    options.create(true).append(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let file = options.open(path)?;
    restrict_permissions(path, 0o600)?;
    Ok(file)
}

#[cfg(unix)]
fn restrict_permissions(path: &Path, mode: u32) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))
}

#[cfg(not(unix))]
fn restrict_permissions(_path: &Path, _mode: u32) -> std::io::Result<()> {
    // Windows: thư mục %LOCALAPPDATA% đã chỉ cho chủ sở hữu theo ACL mặc định.
    Ok(())
}

/// Ghi kết quả một lần quét: mở phát hiện mới, đóng phát hiện đã hết, rồi một mục `Scan`.
/// Giữ khoá độc quyền trên tệp trong lúc đọc-so-ghi để hai tiến trình không chen nhau.
pub fn record_scan(
    path: &Path,
    current: &[Finding],
    probe_errors: &[String],
    now: i64,
) -> Result<ScanDelta, HistoryError> {
    let mut file = open_for_append(path)?;
    file.lock()?;
    let (entries, integrity) = load(path)?;
    let open = open_findings(&entries);
    let mut delta = ScanDelta {
        integrity_before: Some(integrity),
        ..ScanDelta::default()
    };
    let mut events = Vec::new();
    for finding in current {
        if !open.contains_key(&finding.id) {
            delta.opened.push(finding.clone());
            events.push(Event::Opened {
                finding: finding.clone(),
            });
        }
    }
    for (id, finding) in &open {
        if !current.iter().any(|f| &f.id == id) {
            delta.resolved.push(finding.clone());
            events.push(Event::Resolved {
                finding: finding.clone(),
            });
        }
    }
    events.push(Event::Scan {
        open_findings: current.len(),
        probe_errors: probe_errors.to_vec(),
    });
    let mut prev = entries
        .last()
        .map_or_else(|| GENESIS.to_owned(), |e| e.hash.clone());
    let mut seq = entries.last().map_or(0, |e| e.seq);
    let mut buffer = String::new();
    for event in events {
        seq += 1;
        let hash = entry_hash(seq, now, &event, &prev)?;
        let entry = Entry {
            seq,
            ts: now,
            event,
            prev,
            hash: hash.clone(),
        };
        buffer.push_str(
            &serde_json::to_string(&entry).map_err(|e| HistoryError::Format(e.to_string()))?,
        );
        buffer.push('\n');
        prev = hash;
    }
    file.write_all(buffer.as_bytes())?;
    file.sync_all()?;
    file.unlock()?;
    Ok(delta)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ioc::Severity;
    use crate::posture::FindingKind;

    fn sample(id: &str) -> Finding {
        Finding {
            id: id.into(),
            ioc_id: "t".into(),
            ioc_name: "t".into(),
            severity: Severity::High,
            kind: FindingKind::Process,
            subject: format!("p-{id}"),
            detail: String::new(),
        }
    }

    fn temp_path(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("tsuguard-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir.join("history.jsonl")
    }

    #[test]
    fn opens_resolves_and_verifies() -> Result<(), HistoryError> {
        let path = temp_path("cycle");
        let first = record_scan(&path, &[sample("a"), sample("b")], &[], 100)?;
        assert_eq!(first.opened.len(), 2);
        let again = record_scan(&path, &[sample("a"), sample("b")], &[], 200)?;
        assert!(again.opened.is_empty() && again.resolved.is_empty());
        let later = record_scan(&path, &[sample("a")], &[], 300)?;
        assert_eq!(later.resolved.len(), 1);
        let (entries, integrity) = load(&path)?;
        assert_eq!(
            integrity,
            Integrity::Ok {
                entries: entries.len()
            }
        );
        assert_eq!(open_findings(&entries).len(), 1);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(&path)?.permissions().mode() & 0o777,
                0o600
            );
        }
        Ok(())
    }

    #[test]
    fn detects_tampering() -> Result<(), HistoryError> {
        let path = temp_path("tamper");
        record_scan(&path, &[sample("a")], &[], 100)?;
        record_scan(&path, &[], &[], 200)?;
        let text = std::fs::read_to_string(&path)?;
        // Sửa nội dung một mục (vd. kẻ tấn công xoá dấu vết "đã phát hiện").
        std::fs::write(&path, text.replacen("p-a", "p-x", 1))?;
        assert!(matches!(load(&path)?.1, Integrity::Broken { line: 1, .. }));
        // Xoá một dòng ở giữa.
        let lines: Vec<&str> = text.lines().collect();
        std::fs::write(&path, format!("{}\n{}\n", lines[0], lines[2]))?;
        assert!(matches!(load(&path)?.1, Integrity::Broken { line: 2, .. }));
        Ok(())
    }
}
