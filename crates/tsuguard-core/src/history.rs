//! Lịch sử sự kiện chỉ-ghi-thêm (JSON Lines), mỗi mục nối chuỗi băm SHA-256 với mục trước.
//! Sửa/xoá/chèn một mục ở giữa ⇒ `verify` báo đúng số thứ tự.
//!
//! P3 (ADR-0008, THREAT_MODEL T-T3b): mỗi mục mới mang `mac` = HMAC-SHA256(khoá chuỗi, băm của mục). Khoá nằm trong
//! kho khoá hệ điều hành (DPAPI trên WSL/Windows) nên viết lại cả chuỗi cần khoá. Cắt đuôi bị bắt bằng **mốc neo**
//! (`Anchor`: số thứ tự + băm của mục cuối, có MAC) lưu ở ít nhất hai nơi tách biệt. Mục cũ không có `mac` (P1a) chỉ
//! được phép là tiền tố trước mục có `mac` đầu tiên.

use crate::hash::sha256_hex;
use crate::posture::Finding;
use hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use zeroize::{Zeroize, Zeroizing};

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
    /// Cảnh báo của daemon (P3), ĐÃ CHE. `delivery` = kênh đã hiện (`toast`, `notify-send`) hoặc `history` khi không
    /// tới được màn hình - lúc đó lịch sử là nơi duy nhất giữ cảnh báo.
    Alert {
        sensor: String,
        severity: String,
        title: String,
        body: String,
        location: String,
        delivery: String,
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
    /// HMAC của `hash` (P3). `None` chỉ hợp lệ ở phần tiền tố cũ (P1a).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mac: Option<String>,
}

pub const CHAIN_KEY_LEN: usize = 32;

/// Khoá HMAC của chuỗi lịch sử. Không bao giờ in; `Debug` đã che.
pub struct ChainKey(Zeroizing<[u8; CHAIN_KEY_LEN]>);

impl std::fmt::Debug for ChainKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ChainKey([đã che])")
    }
}

impl ChainKey {
    pub fn from_bytes(bytes: [u8; CHAIN_KEY_LEN]) -> Self {
        Self(Zeroizing::new(bytes))
    }

    /// Đọc từ lát byte đúng `CHAIN_KEY_LEN`; sai độ dài ⇒ `None`.
    pub fn from_slice(bytes: &[u8]) -> Option<Self> {
        let array: [u8; CHAIN_KEY_LEN] = bytes.try_into().ok()?;
        Some(Self(Zeroizing::new(array)))
    }

    pub fn generate() -> std::io::Result<Self> {
        let mut bytes = [0u8; CHAIN_KEY_LEN];
        getrandom::fill(&mut bytes).map_err(|e| std::io::Error::other(e.to_string()))?;
        let key = Self(Zeroizing::new(bytes));
        bytes.zeroize();
        Ok(key)
    }

    /// Byte thô - chỉ để đưa vào kho khoá. Không ghi ra log/tệp thường.
    pub fn expose(&self) -> &[u8] {
        self.0.as_slice()
    }

    fn mac(&self, domain: &str, data: &str) -> String {
        // HMAC nhận khoá mọi độ dài: không lỗi với khoá 32 byte.
        let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(self.0.as_slice()) else {
            return String::new();
        };
        mac.update(domain.as_bytes());
        mac.update(b"\n");
        mac.update(data.as_bytes());
        mac.finalize()
            .into_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    fn entry_mac(&self, hash: &str) -> String {
        self.mac("tsuguard-history-v2", hash)
    }

    fn anchor_mac(&self, seq: u64, hash: &str) -> String {
        self.mac("tsuguard-anchor-v1", &format!("{seq}\n{hash}"))
    }
}

/// So sánh thời gian hằng cho chuỗi hex MAC.
fn mac_eq(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .fold(0u8, |acc, (x, y)| acc | (x ^ y))
            == 0
}

/// Mốc neo: mục cuối đã ghi. Lưu ngoài tệp lịch sử để phát hiện cắt đuôi.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Anchor {
    pub seq: u64,
    pub hash: String,
    pub mac: String,
}

impl Anchor {
    pub fn new(key: &ChainKey, seq: u64, hash: &str) -> Self {
        Self {
            seq,
            hash: hash.to_owned(),
            mac: key.anchor_mac(seq, hash),
        }
    }

    fn authentic(&self, key: &ChainKey) -> bool {
        mac_eq(&self.mac, &key.anchor_mac(self.seq, &self.hash))
    }
}

/// Một nơi lưu mốc neo (tệp cạnh lịch sử, tệp phía Windows, kho khoá...).
pub trait AnchorStore: Send + Sync {
    fn name(&self) -> String;
    fn load(&self) -> std::io::Result<Option<Anchor>>;
    fn save(&self, anchor: &Anchor) -> std::io::Result<()>;
}

/// Mốc neo trong một tệp JSON (ghi nguyên tử: tệp tạm + đổi tên).
pub struct FileAnchor(pub std::path::PathBuf);

impl AnchorStore for FileAnchor {
    fn name(&self) -> String {
        self.0.display().to_string()
    }

    fn load(&self) -> std::io::Result<Option<Anchor>> {
        match std::fs::read_to_string(&self.0) {
            Ok(text) => serde_json::from_str(&text)
                .map(Some)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }

    fn save(&self, anchor: &Anchor) -> std::io::Result<()> {
        if let Some(dir) = self.0.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = self.0.with_extension("tmp");
        let text =
            serde_json::to_string(anchor).map_err(|e| std::io::Error::other(e.to_string()))?;
        let mut options = OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = options.open(&tmp)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        std::fs::rename(&tmp, &self.0)
    }
}

/// Khoá + các nơi lưu mốc neo, dùng khi đọc-kiểm và khi ghi.
pub struct Auth<'a> {
    pub key: &'a ChainKey,
    pub anchors: &'a [Box<dyn AnchorStore>],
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

/// Kiểm đầy đủ: chuỗi băm + MAC từng mục + mốc neo (cắt đuôi, viết lại).
pub fn verify_auth(entries: &[Entry], auth: &Auth<'_>) -> Integrity {
    let chain = verify(entries);
    if !matches!(chain, Integrity::Ok { .. }) {
        return chain;
    }
    let broken = |line: usize, reason: String| Integrity::Broken { line, reason };
    let mut keyed = false;
    for (index, entry) in entries.iter().enumerate() {
        match &entry.mac {
            Some(mac) if mac_eq(mac, &auth.key.entry_mac(&entry.hash)) => keyed = true,
            Some(_) => {
                return broken(
                    index + 1,
                    "MAC không khớp (chuỗi bị viết lại không có khoá, hoặc khoá bị thay)".into(),
                );
            }
            None if keyed => {
                return broken(
                    index + 1,
                    "mục thiếu MAC sau mục đã có MAC (chèn/viết lại)".into(),
                );
            }
            None => {}
        }
    }
    let mut checked = 0usize;
    let mut unreadable = Vec::new();
    for store in auth.anchors {
        let anchor = match store.load() {
            Ok(Some(anchor)) => anchor,
            Ok(None) => continue,
            Err(e) => {
                unreadable.push(format!("{}: {e}", store.name()));
                continue;
            }
        };
        if !anchor.authentic(auth.key) {
            return broken(0, format!("mốc neo {} bị sửa (MAC sai)", store.name()));
        }
        let len = entries.len() as u64;
        if anchor.seq > len {
            return broken(
                entries.len() + 1,
                format!(
                    "mất {} mục cuối so với mốc neo {} (cắt đuôi)",
                    anchor.seq - len,
                    store.name()
                ),
            );
        }
        if anchor.seq > 0 {
            let index = (anchor.seq - 1) as usize;
            if entries.get(index).map(|e| e.hash.as_str()) != Some(anchor.hash.as_str()) {
                return broken(
                    index + 1,
                    format!("mục không khớp mốc neo {} (viết lại)", store.name()),
                );
            }
        }
        checked += 1;
    }
    if keyed && checked == 0 {
        let detail = if unreadable.is_empty() {
            "mọi mốc neo đều biến mất".to_owned()
        } else {
            format!("không đọc được mốc neo nào ({})", unreadable.join("; "))
        };
        return broken(entries.len(), format!("{detail} - có thể bị cắt đuôi"));
    }
    chain
}

/// Đọc + kiểm đầy đủ (MAC, mốc neo).
pub fn load_verified(
    path: &Path,
    auth: &Auth<'_>,
) -> Result<(Vec<Entry>, Integrity), HistoryError> {
    let (entries, integrity) = load(path)?;
    if !matches!(integrity, Integrity::Ok { .. }) {
        return Ok((entries, integrity));
    }
    let integrity = verify_auth(&entries, auth);
    Ok((entries, integrity))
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
            Event::Scan { .. } | Event::Alert { .. } => {}
        }
    }
    open
}

#[derive(Debug, Default)]
pub struct ScanDelta {
    pub opened: Vec<Finding>,
    pub resolved: Vec<Finding>,
    pub integrity_before: Option<Integrity>,
    /// Nơi lưu mốc neo ghi lỗi (vd. ổ Windows không tới được). Không chặn việc ghi lịch sử.
    pub anchor_errors: Vec<String>,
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

/// Kết quả ghi thêm: tình trạng chuỗi trước khi ghi + lỗi mốc neo.
#[derive(Debug)]
pub struct Appended {
    pub integrity_before: Integrity,
    pub anchor_errors: Vec<String>,
}

/// Ghi thêm các sự kiện do `build` sinh ra từ lịch sử hiện có, dưới khoá độc quyền trên tệp; mỗi mục có MAC,
/// rồi cập nhật mọi mốc neo.
pub fn append_with<F>(
    path: &Path,
    now: i64,
    auth: &Auth<'_>,
    build: F,
) -> Result<Appended, HistoryError>
where
    F: FnOnce(&[Entry]) -> Vec<Event>,
{
    let mut file = open_for_append(path)?;
    file.lock()?;
    let (entries, integrity) = load(path)?;
    let integrity_before = if matches!(integrity, Integrity::Ok { .. }) {
        verify_auth(&entries, auth)
    } else {
        integrity
    };
    let events = build(&entries);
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
            mac: Some(auth.key.entry_mac(&hash)),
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
    let mut anchor_errors = Vec::new();
    if seq > 0 {
        let anchor = Anchor::new(auth.key, seq, &prev);
        for store in auth.anchors {
            if let Err(e) = store.save(&anchor) {
                anchor_errors.push(format!("{}: {e}", store.name()));
            }
        }
    }
    file.unlock()?;
    Ok(Appended {
        integrity_before,
        anchor_errors,
    })
}

/// Ghi kết quả một lần quét: mở phát hiện mới, đóng phát hiện đã hết, rồi một mục `Scan`.
pub fn record_scan(
    path: &Path,
    current: &[Finding],
    probe_errors: &[String],
    now: i64,
    auth: &Auth<'_>,
) -> Result<ScanDelta, HistoryError> {
    let mut opened = Vec::new();
    let mut resolved = Vec::new();
    let appended = append_with(path, now, auth, |entries| {
        let open = open_findings(entries);
        let mut events = Vec::new();
        for finding in current {
            if !open.contains_key(&finding.id) {
                opened.push(finding.clone());
                events.push(Event::Opened {
                    finding: finding.clone(),
                });
            }
        }
        for (id, finding) in &open {
            if !current.iter().any(|f| &f.id == id) {
                resolved.push(finding.clone());
                events.push(Event::Resolved {
                    finding: finding.clone(),
                });
            }
        }
        events.push(Event::Scan {
            open_findings: current.len(),
            probe_errors: probe_errors.to_vec(),
        });
        events
    })?;
    Ok(ScanDelta {
        opened,
        resolved,
        integrity_before: Some(appended.integrity_before),
        anchor_errors: appended.anchor_errors,
    })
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

    fn key() -> ChainKey {
        ChainKey::from_bytes([7u8; CHAIN_KEY_LEN])
    }

    fn anchors(path: &Path) -> Vec<Box<dyn AnchorStore>> {
        let dir = path.parent().map(Path::to_path_buf).unwrap_or_default();
        vec![
            Box::new(FileAnchor(dir.join("a1.json"))),
            Box::new(FileAnchor(dir.join("other/a2.json"))),
        ]
    }

    fn temp_path(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("tsuguard-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir.join("history.jsonl")
    }

    #[test]
    fn opens_resolves_and_verifies() -> Result<(), HistoryError> {
        let path = temp_path("cycle");
        let (k, a) = (key(), anchors(&path));
        let auth = Auth {
            key: &k,
            anchors: &a,
        };
        let first = record_scan(&path, &[sample("a"), sample("b")], &[], 100, &auth)?;
        assert_eq!(first.opened.len(), 2);
        let again = record_scan(&path, &[sample("a"), sample("b")], &[], 200, &auth)?;
        assert!(again.opened.is_empty() && again.resolved.is_empty());
        assert_eq!(again.integrity_before, Some(Integrity::Ok { entries: 3 }));
        let later = record_scan(&path, &[sample("a")], &[], 300, &auth)?;
        assert_eq!(later.resolved.len(), 1);
        let (entries, integrity) = load_verified(&path, &auth)?;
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
        let (k, a) = (key(), anchors(&path));
        let auth = Auth {
            key: &k,
            anchors: &a,
        };
        record_scan(&path, &[sample("a")], &[], 100, &auth)?;
        record_scan(&path, &[], &[], 200, &auth)?;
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

    /// Ghi lại toàn bộ chuỗi bằng SHA thuần (kẻ tấn công không có khoá): chuỗi băm vẫn "đúng" nhưng MAC sai.
    fn rewrite_without_key(
        path: &Path,
        subject_from: &str,
        subject_to: &str,
    ) -> Result<(), HistoryError> {
        let (entries, _) = load(path)?;
        let mut prev = GENESIS.to_owned();
        let mut out = String::new();
        for mut entry in entries {
            let text = serde_json::to_string(&entry.event)
                .map_err(|e| HistoryError::Format(e.to_string()))?
                .replace(subject_from, subject_to);
            entry.event =
                serde_json::from_str(&text).map_err(|e| HistoryError::Format(e.to_string()))?;
            entry.prev = prev.clone();
            entry.hash = entry_hash(entry.seq, entry.ts, &entry.event, &entry.prev)?;
            prev = entry.hash.clone();
            out.push_str(
                &serde_json::to_string(&entry).map_err(|e| HistoryError::Format(e.to_string()))?,
            );
            out.push('\n');
        }
        std::fs::write(path, out)?;
        Ok(())
    }

    #[test]
    fn detects_full_rewrite_without_key() -> Result<(), HistoryError> {
        let path = temp_path("rewrite");
        let (k, a) = (key(), anchors(&path));
        let auth = Auth {
            key: &k,
            anchors: &a,
        };
        record_scan(&path, &[sample("a")], &[], 100, &auth)?;
        rewrite_without_key(&path, "p-a", "p-x")?;
        // Chuỗi SHA thuần vẫn liền mạch...
        assert!(matches!(load(&path)?.1, Integrity::Ok { .. }));
        // ...nhưng MAC lộ việc viết lại.
        assert!(matches!(
            load_verified(&path, &auth)?.1,
            Integrity::Broken { line: 1, .. }
        ));
        // Khoá khác (kẻ tấn công tự sinh khoá) cũng không qua.
        let other = ChainKey::from_bytes([9u8; CHAIN_KEY_LEN]);
        let auth2 = Auth {
            key: &other,
            anchors: &a,
        };
        record_scan(&temp_path("rewrite2"), &[], &[], 1, &auth2)?;
        assert!(matches!(
            load_verified(&path, &auth2)?.1,
            Integrity::Broken { .. }
        ));
        Ok(())
    }

    #[test]
    fn detects_tail_truncation_and_missing_anchors() -> Result<(), HistoryError> {
        let path = temp_path("truncate");
        let (k, a) = (key(), anchors(&path));
        let auth = Auth {
            key: &k,
            anchors: &a,
        };
        record_scan(&path, &[sample("a")], &[], 100, &auth)?;
        record_scan(&path, &[], &[], 200, &auth)?;
        let text = std::fs::read_to_string(&path)?;
        let lines: Vec<&str> = text.lines().collect();
        // Cắt 2 mục cuối ("đã hết" + "quét"): chuỗi còn lại vẫn hợp lệ theo băm và MAC.
        std::fs::write(&path, format!("{}\n", lines[..lines.len() - 2].join("\n")))?;
        assert!(matches!(load(&path)?.1, Integrity::Ok { .. }));
        let truncated = load_verified(&path, &auth)?.1;
        assert!(
            matches!(&truncated, Integrity::Broken { reason, .. } if reason.contains("cắt đuôi")),
            "{truncated:?}"
        );
        // Xoá cả hai mốc neo: vẫn bị bắt vì chuỗi đã có MAC.
        std::fs::write(&path, &text)?;
        for store in &a {
            let _ = std::fs::remove_file(store.name());
        }
        assert!(matches!(
            load_verified(&path, &auth)?.1,
            Integrity::Broken { .. }
        ));
        // Mốc neo giả (MAC sai) bị bắt.
        FileAnchor(std::path::PathBuf::from(a[0].name())).save(&Anchor {
            seq: 1,
            hash: "x".into(),
            mac: "y".into(),
        })?;
        assert!(matches!(
            load_verified(&path, &auth)?.1,
            Integrity::Broken { .. }
        ));
        Ok(())
    }

    #[test]
    fn legacy_prefix_without_mac_is_accepted_then_required() -> Result<(), HistoryError> {
        let path = temp_path("legacy");
        let (k, a) = (key(), anchors(&path));
        let auth = Auth {
            key: &k,
            anchors: &a,
        };
        record_scan(&path, &[sample("a")], &[], 100, &auth)?;
        // Giả lập lịch sử P1a: bỏ MAC khỏi mọi mục, rồi ghi tiếp bằng P3.
        let (entries, _) = load(&path)?;
        let legacy: String = entries
            .into_iter()
            .map(|mut e| {
                e.mac = None;
                serde_json::to_string(&e).unwrap_or_default() + "\n"
            })
            .collect();
        std::fs::write(&path, &legacy)?;
        for store in &a {
            let _ = std::fs::remove_file(store.name());
        }
        assert!(matches!(
            load_verified(&path, &auth)?.1,
            Integrity::Ok { entries: 2 }
        ));
        record_scan(&path, &[], &[], 200, &auth)?;
        assert!(matches!(
            load_verified(&path, &auth)?.1,
            Integrity::Ok { entries: 4 }
        ));
        // Chèn một mục không MAC sau phần có MAC ⇒ hỏng.
        let text = std::fs::read_to_string(&path)?;
        let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
        if let Some(last) = lines.last_mut() {
            let mut entry: Entry =
                serde_json::from_str(last).map_err(|e| HistoryError::Format(e.to_string()))?;
            entry.mac = None;
            *last =
                serde_json::to_string(&entry).map_err(|e| HistoryError::Format(e.to_string()))?;
        }
        std::fs::write(&path, lines.join("\n") + "\n")?;
        assert!(matches!(
            load_verified(&path, &auth)?.1,
            Integrity::Broken { line: 4, .. }
        ));
        Ok(())
    }
}
