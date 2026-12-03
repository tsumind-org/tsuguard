//! Lịch sử sự kiện chỉ-ghi-thêm (JSON Lines), mỗi mục nối chuỗi băm SHA-256 với mục trước.
//! Sửa/xoá/chèn một mục ở giữa ⇒ `verify` báo đúng số thứ tự.
//!
//! P3 (ADR-0008, THREAT_MODEL T-T3b): mỗi mục mới mang `mac` = HMAC-SHA256(khoá chuỗi, băm của mục). Khoá nằm trong
//! kho khoá hệ điều hành (DPAPI trên WSL/Windows) nên viết lại cả chuỗi cần khoá. Cắt đuôi bị bắt bằng **mốc neo**
//! (`Anchor`: số thứ tự + băm của mục cuối, có MAC) lưu ở ít nhất hai nơi tách biệt. Mục cũ không có `mac` (P1a) chỉ
//! được phép là tiền tố trước mục có `mac` đầu tiên.
//!
//! Phase PN (crypto-agility, ADR-0008 mục 7): mục mới mang `v` = 2, `alg` = `sha256`, `mac_alg` = `hmac-sha256`, và
//! băm của mục v2 phủ cả ba trường đó (đổi/bỏ trường để "hạ cấp" ⇒ băm lệch). Mục không có `v` là v1 (trước PN, ngầm
//! định SHA-256 + HMAC-SHA256) và chỉ được phép là tiền tố trước mục v2 đầu tiên. Phiên bản/thuật toán lạ ⇒ báo hỏng
//! rõ ràng (bản mới hơn đã ghi?), không đoán.

use crate::hash::sha256_hex;
use crate::posture::Finding;
use hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::path::Path;
use zeroize::{Zeroize, Zeroizing};

pub const GENESIS: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// Phiên bản định dạng mục mà bản này ghi. Đọc được: 1 (ngầm định, không có trường `v`) và 2.
pub const ENTRY_VERSION: u32 = 2;
/// Thuật toán băm chuỗi.
pub const HASH_ALG: &str = "sha256";
/// Thuật toán MAC của mục.
pub const MAC_ALG: &str = "hmac-sha256";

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
    /// Thao tác ghi do người dùng yêu cầu (khay/CLI qua IPC) - nhật ký kiểm toán (P4a): thêm `.gitignore`, đánh dấu
    /// dương tính giả. `file` = tệp ghi vào; `target` = tệp/vân tay được xử lý (không bao giờ là giá trị secret).
    Action {
        action: String,
        file: String,
        target: String,
        outcome: String,
    },
    /// Thay khoá HMAC sau khi khoá cũ MẤT HẲN (vd. cài lại Windows ⇒ DPAPI của hồ sơ cũ không mở được nữa).
    /// Chỉ sinh bằng lệnh tường minh `tsuguard history rekey --confirm-lost-key`. Từ mục này trở đi MAC theo khoá mới;
    /// các mục trước chỉ còn kiểm được bằng chuỗi băm, nhưng bị "ghim" vào mục này (đổi bất kỳ mục cũ nào ⇒ `prev`
    /// của mục này lệch ⇒ phải giả MAC của khoá mới).
    Rekey {
        reason: String,
        /// Số mục đã có trước khi thay khoá.
        prior_entries: u64,
        /// Số mốc neo khớp `seq`+`hash` với mục cuối lúc thay khoá (MAC của mốc neo không kiểm được vì khoá cũ mất).
        anchors_matched: usize,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    /// Phiên bản định dạng mục; `None` = v1 (trước Phase PN).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub v: Option<u32>,
    pub seq: u64,
    /// Giây Unix (UTC).
    pub ts: i64,
    pub event: Event,
    pub prev: String,
    pub hash: String,
    /// Thuật toán băm (`sha256`); bắt buộc từ v2.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alg: Option<String>,
    /// HMAC của `hash` (P3). `None` chỉ hợp lệ ở phần tiền tố cũ (P1a).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mac: Option<String>,
    /// Thuật toán MAC (`hmac-sha256`); bắt buộc từ v2.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mac_alg: Option<String>,
}

impl Entry {
    /// Phiên bản định dạng hiệu lực (thiếu trường ⇒ 1).
    pub fn version(&self) -> u32 {
        self.v.unwrap_or(1)
    }

    /// Mục mới theo định dạng hiện hành, đã băm + ký.
    fn sealed(
        key: &ChainKey,
        seq: u64,
        ts: i64,
        event: Event,
        prev: String,
    ) -> Result<Self, HistoryError> {
        let mut entry = Self {
            v: Some(ENTRY_VERSION),
            seq,
            ts,
            event,
            prev,
            hash: String::new(),
            alg: Some(HASH_ALG.to_owned()),
            mac: None,
            mac_alg: Some(MAC_ALG.to_owned()),
        };
        entry.hash = entry_hash(&entry)?;
        entry.mac = Some(key.entry_mac(&entry.hash));
        Ok(entry)
    }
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

    /// MAC của mốc neo đúng theo `key` (mốc neo do chuỗi dùng khoá này ghi).
    pub fn authentic(&self, key: &ChainKey) -> bool {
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

/// Băm của mục (không gồm `hash`/`mac`). v1: `(seq, ts, event, prev)`; v2 phủ thêm `v`, `alg`, `mac_alg`.
fn entry_hash(entry: &Entry) -> Result<String, HistoryError> {
    let (seq, ts, event, prev) = (entry.seq, entry.ts, &entry.event, entry.prev.as_str());
    let body = match entry.v {
        None => serde_json::to_string(&(seq, ts, event, prev)),
        Some(v) => serde_json::to_string(&(v, &entry.alg, &entry.mac_alg, seq, ts, event, prev)),
    }
    .map_err(|e| HistoryError::Format(e.to_string()))?;
    Ok(sha256_hex(format!("{prev}\n{body}").as_bytes()))
}

/// Kiểm phiên bản + thuật toán của một mục; `Err` = lý do (tiếng Việt).
fn check_format(entry: &Entry, seen_v2: bool) -> Result<(), String> {
    match entry.v {
        None if seen_v2 => Err("mục định dạng cũ (v1) sau mục v2 (hạ cấp/chèn)".into()),
        None => {
            if entry.alg.is_some() || entry.mac_alg.is_some() {
                return Err("mục v1 không được mang alg/mac_alg".into());
            }
            Ok(())
        }
        Some(ENTRY_VERSION) => {
            if entry.alg.as_deref() != Some(HASH_ALG) {
                return Err(format!(
                    "thuật toán băm lạ {:?} (bản này chỉ hiểu {HASH_ALG})",
                    entry.alg.as_deref().unwrap_or("")
                ));
            }
            if entry.mac_alg.as_deref() != Some(MAC_ALG) {
                return Err(format!(
                    "thuật toán MAC lạ {:?} (bản này chỉ hiểu {MAC_ALG})",
                    entry.mac_alg.as_deref().unwrap_or("")
                ));
            }
            if entry.mac.is_none() {
                return Err("mục v2 thiếu MAC".into());
            }
            Ok(())
        }
        Some(v) => Err(format!(
            "phiên bản mục lạ v{v} (bản này đọc v1-v{ENTRY_VERSION}; bản Tsu Guard mới hơn đã ghi?)"
        )),
    }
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
    parse(BufReader::new(file))
}

/// Phân tích JSON Lines + kiểm chuỗi băm (đầu vào có thể bị sửa trộm - target fuzz `history_line`).
pub fn parse(reader: impl BufRead) -> Result<(Vec<Entry>, Integrity), HistoryError> {
    let mut entries = Vec::new();
    let mut integrity = None;
    for (index, line) in reader.lines().enumerate() {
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
    let mut seen_v2 = false;
    for (index, entry) in entries.iter().enumerate() {
        let broken = |reason: &str| Integrity::Broken {
            line: index + 1,
            reason: reason.to_owned(),
        };
        if let Err(reason) = check_format(entry, seen_v2) {
            return broken(&reason);
        }
        seen_v2 |= entry.v.is_some_and(|v| v >= 2);
        if entry.seq != index as u64 + 1 {
            return broken("số thứ tự không liên tục (mục bị xoá hoặc chèn)");
        }
        if entry.prev != prev {
            return broken("không nối với mục trước (mục trước bị sửa/xoá)");
        }
        match entry_hash(entry) {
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
    let start = last_rekey_index(entries, auth.key).unwrap_or(0);
    let mut keyed = false;
    for (index, entry) in entries.iter().enumerate().skip(start) {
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

/// Vị trí mục `Rekey` cuối cùng có MAC đúng theo `key` (mục trước nó do khoá cũ ký, chỉ kiểm chuỗi băm).
fn last_rekey_index(entries: &[Entry], key: &ChainKey) -> Option<usize> {
    entries.iter().rposition(|entry| {
        matches!(entry.event, Event::Rekey { .. })
            && entry
                .mac
                .as_deref()
                .is_some_and(|mac| mac_eq(mac, &key.entry_mac(&entry.hash)))
    })
}

/// Mục `Rekey` đang có hiệu lực với `key` (để báo cho người dùng biết đoạn nào chỉ kiểm bằng chuỗi băm).
pub fn active_rekey<'e>(entries: &'e [Entry], key: &ChainKey) -> Option<&'e Entry> {
    last_rekey_index(entries, key).and_then(|index| entries.get(index))
}

/// Kết quả `rekey`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RekeyOutcome {
    pub prior_entries: u64,
    /// Bản lưu chỉ-đọc của lịch sử trước khi thay khoá (bằng chứng; không xoá) + tệp nhãn đi kèm.
    pub archive: std::path::PathBuf,
    pub anchors_matched: usize,
    pub anchor_errors: Vec<String>,
}

/// Lỗi khi thay khoá: từ chối khi chuỗi băm hoặc mốc neo cho thấy lịch sử đã bị sửa (không "rửa" dấu vết).
#[derive(Debug)]
pub enum RekeyError {
    History(HistoryError),
    Refused(String),
}

impl std::fmt::Display for RekeyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RekeyError::History(e) => e.fmt(f),
            RekeyError::Refused(reason) => write!(f, "từ chối thay khoá: {reason}"),
        }
    }
}

impl std::error::Error for RekeyError {}

impl From<HistoryError> for RekeyError {
    fn from(e: HistoryError) -> Self {
        RekeyError::History(e)
    }
}

impl From<std::io::Error> for RekeyError {
    fn from(e: std::io::Error) -> Self {
        RekeyError::History(e.into())
    }
}

/// Thay khoá HMAC sau khi khoá cũ mất (ADR-0008 mục 6). `auth.key` là khoá MỚI. Điều kiện (không đạt ⇒ từ chối):
/// chuỗi băm nguyên vẹn; mọi mốc neo đọc được đều khớp `seq`+`hash` với một mục có thật và không vượt quá độ dài
/// (không cắt đuôi); khoá mới chưa ký mục nào (tránh lặp). Ghi một mục `Rekey` có MAC khoá mới rồi cập nhật mốc neo.
pub fn rekey(
    path: &Path,
    now: i64,
    auth: &Auth<'_>,
    reason: &str,
) -> Result<RekeyOutcome, RekeyError> {
    let mut file = open_for_append(path)?;
    file.lock()?;
    let result = rekey_locked(&mut file, path, now, auth, reason);
    file.unlock()?;
    result
}

fn rekey_locked(
    file: &mut File,
    path: &Path,
    now: i64,
    auth: &Auth<'_>,
    reason: &str,
) -> Result<RekeyOutcome, RekeyError> {
    let (bytes, entries, integrity) = read_locked(file)?;
    if let Integrity::Broken { line, reason } = integrity {
        return Err(RekeyError::Refused(format!(
            "chuỗi băm hỏng ở dòng {line} ({reason}) - giữ nguyên tệp làm bằng chứng"
        )));
    }
    if entries.iter().any(|e| {
        e.mac
            .as_deref()
            .is_some_and(|m| mac_eq(m, &auth.key.entry_mac(&e.hash)))
    }) {
        return Err(RekeyError::Refused(
            "khoá hiện tại đã ký lịch sử này - khoá không mất, không cần thay".into(),
        ));
    }
    let len = entries.len() as u64;
    let mut anchors_matched = 0usize;
    for store in auth.anchors {
        let anchor = match store.load() {
            Ok(Some(anchor)) => anchor,
            Ok(None) => continue,
            Err(e) => {
                return Err(RekeyError::Refused(format!(
                    "không đọc được mốc neo {}: {e}",
                    store.name()
                )));
            }
        };
        if anchor.seq > len {
            return Err(RekeyError::Refused(format!(
                "mốc neo {} ghi {} mục, lịch sử chỉ còn {len} (cắt đuôi?)",
                store.name(),
                anchor.seq
            )));
        }
        let index = anchor.seq.checked_sub(1).map(|i| i as usize);
        if index.and_then(|i| entries.get(i)).map(|e| e.hash.as_str()) != Some(anchor.hash.as_str())
            && anchor.seq > 0
        {
            return Err(RekeyError::Refused(format!(
                "mốc neo {} không khớp mục #{} (viết lại?)",
                store.name(),
                anchor.seq
            )));
        }
        if anchor.seq == len {
            anchors_matched += 1;
        }
    }
    let archive = archive_prior(path, &bytes, now, reason, len)?;
    let prev = entries
        .last()
        .map_or_else(|| GENESIS.to_owned(), |e| e.hash.clone());
    let seq = len + 1;
    let event = Event::Rekey {
        reason: reason.to_owned(),
        prior_entries: len,
        anchors_matched,
    };
    let entry = Entry::sealed(auth.key, seq, now, event, prev)?;
    let hash = entry.hash.clone();
    let mut line =
        serde_json::to_string(&entry).map_err(|e| HistoryError::Format(e.to_string()))?;
    line.push('\n');
    file.write_all(line.as_bytes())?;
    file.sync_all()?;
    let anchor = Anchor::new(auth.key, seq, &hash);
    let mut anchor_errors = Vec::new();
    for store in auth.anchors {
        if let Err(e) = store.save(&anchor) {
            anchor_errors.push(format!("{}: {e}", store.name()));
        }
    }
    Ok(RekeyOutcome {
        prior_entries: len,
        archive,
        anchors_matched,
        anchor_errors,
    })
}

/// Đọc + kiểm đầy đủ (MAC, mốc neo).
pub fn load_verified(
    path: &Path,
    auth: &Auth<'_>,
) -> Result<(Vec<Entry>, Integrity), HistoryError> {
    // Khoá CHIA SẺ suốt lúc đọc lịch sử + mốc neo: bên ghi (`append_with`) giữ khoá độc quyền khi ghi mục và cập nhật
    // mốc neo ⇒ không bao giờ thấy lịch sử cũ với mốc neo mới ("cắt đuôi" giả) hay nửa dòng.
    let file = match File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok((Vec::new(), verify_auth(&[], auth)));
        }
        Err(e) => return Err(e.into()),
    };
    file.lock_shared()?;
    let (_, entries, integrity) = read_locked(&file)?;
    let integrity = if matches!(integrity, Integrity::Ok { .. }) {
        verify_auth(&entries, auth)
    } else {
        integrity
    };
    file.unlock()?;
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
            Event::Scan { .. }
            | Event::Alert { .. }
            | Event::Action { .. }
            | Event::Rekey { .. } => {}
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
    // `read`: Windows `LockFileEx` đòi quyền đọc hoặc ghi - handle chỉ ghi-thêm bị "Access is denied".
    let mut options = OpenOptions::new();
    options.read(true).create(true).append(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let file = options.open(path)?;
    restrict_permissions(path, 0o600)?;
    Ok(file)
}

/// Đọc toàn bộ lịch sử qua CHÍNH handle đang giữ khoá: Windows khoá cứng (mandatory) nên handle khác đọc vùng đã khoá
/// bị chặn. Ghi vẫn ở cuối tệp bất kể vị trí đọc (chế độ append trên cả Unix lẫn Windows).
fn read_locked(file: &File) -> Result<(Vec<u8>, Vec<Entry>, Integrity), HistoryError> {
    let mut reader = file;
    reader.seek(SeekFrom::Start(0))?;
    let mut bytes = Vec::new();
    reader.read_to_end(&mut bytes)?;
    let (entries, integrity) = parse(bytes.as_slice())?;
    Ok((bytes, entries, integrity))
}

/// Chép nguyên văn lịch sử (đang giữ khoá độc quyền) sang `<tệp>.pre-rekey-<now>` chế độ 0400 + tệp nhãn
/// `<bản lưu>.label.txt` ghi rõ "không xác minh được bằng MAC", lý do và SHA-256 của bản lưu. Không ghi đè bản có sẵn.
fn archive_prior(
    path: &Path,
    bytes: &[u8],
    now: i64,
    reason: &str,
    entries: u64,
) -> Result<std::path::PathBuf, RekeyError> {
    let name = path.file_name().map_or_else(
        || "history.jsonl".into(),
        |n| n.to_string_lossy().into_owned(),
    );
    let archive = path.with_file_name(format!("{name}.pre-rekey-{now}"));
    let label = path.with_file_name(format!("{name}.pre-rekey-{now}.label.txt"));
    if archive.exists() || label.exists() {
        return Err(RekeyError::Refused(format!(
            "{} đã tồn tại - không ghi đè bản lưu",
            archive.display()
        )));
    }
    write_read_only(&archive, bytes)?;
    let text = format!(
        "tsuguard - bản lưu lịch sử trước khi thay khoá (ADR-0008 mục 6)\n\
         trạng thái: KHÔNG XÁC MINH ĐƯỢC BẰNG MAC - khoá HMAC cũ đã mất; chỉ kiểm được chuỗi băm SHA-256\n\
         lý do: {reason}\n\
         thời điểm (unix): {now}\n\
         số mục: {entries}\n\
         sha256 bản lưu: {}\n\
         giữ làm bằng chứng sự cố - KHÔNG xoá, KHÔNG sửa\n",
        sha256_hex(bytes)
    );
    write_read_only(&label, text.as_bytes())?;
    Ok(archive)
}

fn write_read_only(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o400);
    let mut file = options.open(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    restrict_permissions(path, 0o400)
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
    let (_, entries, integrity) = read_locked(&file)?;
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
        let entry = Entry::sealed(auth.key, seq, now, event, prev)?;
        let hash = entry.hash.clone();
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
        // Chung thư mục `tsuguard-test` với các bộ test khác ⇒ `scripts/test-windows.sh` dọn được một chỗ.
        let dir = std::env::temp_dir()
            .join("tsuguard-test")
            .join(format!("history-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir.join("history.jsonl")
    }

    /// Sự cố 03/12/2026 (đo mạng Phase PE): `history` chạy đúng lúc daemon ghi ⇒ đọc lịch sử TRƯỚC khi ghi, mốc neo SAU
    /// khi ghi ⇒ báo "cắt đuôi" giả. Đọc-kiểm phải thấy một trạng thái nhất quán dù bên ghi chạy song song.
    #[test]
    fn doc_kiem_song_song_voi_ghi_khong_bao_dong_gia() -> Result<(), HistoryError> {
        let path = temp_path("concurrent");
        let (k, a) = (key(), anchors(&path));
        record_scan(
            &path,
            &[],
            &[],
            1,
            &Auth {
                key: &k,
                anchors: &a,
            },
        )?;
        let stop = std::sync::atomic::AtomicBool::new(false);
        let broken = std::thread::scope(|scope| -> Result<Vec<Integrity>, HistoryError> {
            let writer = scope.spawn(|| -> Result<(), HistoryError> {
                let auth = Auth {
                    key: &k,
                    anchors: &a,
                };
                for t in 2..300 {
                    record_scan(&path, &[], &[], t, &auth)?;
                }
                stop.store(true, std::sync::atomic::Ordering::SeqCst);
                Ok(())
            });
            let auth = Auth {
                key: &k,
                anchors: &a,
            };
            let mut broken = Vec::new();
            while !stop.load(std::sync::atomic::Ordering::SeqCst) {
                let (_, integrity) = load_verified(&path, &auth)?;
                if !matches!(integrity, Integrity::Ok { .. }) {
                    broken.push(integrity);
                }
            }
            writer
                .join()
                .map_err(|_| HistoryError::Format("luồng ghi panic".into()))??;
            Ok(broken)
        })?;
        assert!(
            broken.is_empty(),
            "{} lần báo hỏng giả, vd. {:?}",
            broken.len(),
            broken.first()
        );
        Ok(())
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
            entry.hash = entry_hash(&entry)?;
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

    /// Viết lại lịch sử thành định dạng v1 (trước Phase PN): bỏ `v`/`alg`/`mac_alg`, băm lại chuỗi; `key` = có MAC v1
    /// (như dữ liệu thật P3-P6) hoặc không (như P1a). Cập nhật mốc neo khi có khoá.
    fn downgrade_to_v1(
        path: &Path,
        key: Option<&ChainKey>,
        anchors: &[Box<dyn AnchorStore>],
    ) -> Result<(), HistoryError> {
        let (entries, _) = load(path)?;
        let mut prev = GENESIS.to_owned();
        let mut out = String::new();
        let mut last = None;
        for mut entry in entries {
            entry.v = None;
            entry.alg = None;
            entry.mac_alg = None;
            entry.prev = prev.clone();
            entry.hash = entry_hash(&entry)?;
            entry.mac = key.map(|k| k.entry_mac(&entry.hash));
            prev = entry.hash.clone();
            last = Some((entry.seq, entry.hash.clone()));
            out.push_str(
                &serde_json::to_string(&entry).map_err(|e| HistoryError::Format(e.to_string()))?,
            );
            out.push('\n');
        }
        std::fs::write(path, out)?;
        if let (Some(k), Some((seq, hash))) = (key, last) {
            for store in anchors {
                store.save(&Anchor::new(k, seq, &hash))?;
            }
        }
        Ok(())
    }

    fn rewrite_last(path: &Path, edit: impl FnOnce(&mut Entry)) -> Result<(), HistoryError> {
        let text = std::fs::read_to_string(path)?;
        let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
        if let Some(last) = lines.last_mut() {
            let mut entry: Entry =
                serde_json::from_str(last).map_err(|e| HistoryError::Format(e.to_string()))?;
            edit(&mut entry);
            *last =
                serde_json::to_string(&entry).map_err(|e| HistoryError::Format(e.to_string()))?;
        }
        std::fs::write(path, lines.join("\n") + "\n")?;
        Ok(())
    }

    fn reason_of(integrity: &Integrity) -> String {
        match integrity {
            Integrity::Broken { reason, .. } => reason.clone(),
            Integrity::Ok { .. } => String::new(),
        }
    }

    #[test]
    fn pre_pn_history_stays_readable_and_new_entries_are_versioned() -> Result<(), HistoryError> {
        let path = temp_path("crypto-agility");
        let (k, a) = (key(), anchors(&path));
        let auth = Auth {
            key: &k,
            anchors: &a,
        };
        record_scan(&path, &[sample("a")], &[], 100, &auth)?;
        // Dữ liệu thật trước PN: v1 có MAC.
        downgrade_to_v1(&path, Some(&k), &a)?;
        assert!(!std::fs::read_to_string(&path)?.contains("\"v\""));
        assert!(matches!(
            load_verified(&path, &auth)?.1,
            Integrity::Ok { entries: 2 }
        ));
        record_scan(&path, &[], &[], 200, &auth)?;
        let (entries, integrity) = load_verified(&path, &auth)?;
        assert!(
            matches!(integrity, Integrity::Ok { entries: 4 }),
            "{integrity:?}"
        );
        assert_eq!(entries.first().map(Entry::version), Some(1));
        let newest = entries.last().ok_or(HistoryError::Format("rỗng".into()))?;
        assert_eq!(newest.v, Some(ENTRY_VERSION));
        assert_eq!(newest.alg.as_deref(), Some(HASH_ALG));
        assert_eq!(newest.mac_alg.as_deref(), Some(MAC_ALG));
        let pristine = std::fs::read_to_string(&path)?;

        // Hạ cấp mục v2 thành v1 (bỏ trường) ⇒ bị bắt.
        rewrite_last(&path, |e| {
            e.v = None;
            e.alg = None;
            e.mac_alg = None;
        })?;
        let r = reason_of(&load_verified(&path, &auth)?.1);
        assert!(r.contains("hạ cấp"), "{r}");
        // Bỏ chỉ `v`: cũng bị bắt (v1 không được mang alg).
        std::fs::write(&path, &pristine)?;
        rewrite_last(&path, |e| e.v = None)?;
        assert!(!reason_of(&load_verified(&path, &auth)?.1).is_empty());
        // Thuật toán lạ ⇒ nêu rõ.
        std::fs::write(&path, &pristine)?;
        rewrite_last(&path, |e| e.alg = Some("sha3-256".into()))?;
        let r = reason_of(&load_verified(&path, &auth)?.1);
        assert!(r.contains("thuật toán băm lạ"), "{r}");
        std::fs::write(&path, &pristine)?;
        rewrite_last(&path, |e| e.mac_alg = Some("hmac-blake3".into()))?;
        let r = reason_of(&load_verified(&path, &auth)?.1);
        assert!(r.contains("thuật toán MAC lạ"), "{r}");
        // Phiên bản tương lai ⇒ nêu rõ, không đoán.
        std::fs::write(&path, &pristine)?;
        rewrite_last(&path, |e| e.v = Some(3))?;
        let r = reason_of(&load_verified(&path, &auth)?.1);
        assert!(r.contains("v3"), "{r}");
        // Bản gốc vẫn kiểm đạt.
        std::fs::write(&path, &pristine)?;
        assert!(matches!(
            load_verified(&path, &auth)?.1,
            Integrity::Ok { entries: 4 }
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
        // Giả lập lịch sử P1a: định dạng v1, không MAC, rồi ghi tiếp bằng bản hiện hành.
        downgrade_to_v1(&path, None, &a)?;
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
    fn other_key() -> ChainKey {
        ChainKey::from_bytes([9u8; CHAIN_KEY_LEN])
    }

    #[test]
    fn rekey_after_lost_key_pins_old_prefix() -> Result<(), RekeyError> {
        let path = temp_path("rekey");
        let a = anchors(&path);
        let (old, new) = (key(), other_key());
        let old_auth = Auth {
            key: &old,
            anchors: &a,
        };
        record_scan(&path, &[sample("a")], &[], 100, &old_auth)?;
        record_scan(&path, &[], &[], 200, &old_auth)?;
        let new_auth = Auth {
            key: &new,
            anchors: &a,
        };
        // Khoá mới chưa thay: kiểm bằng khoá mới phải báo MAC sai (không tự chấp nhận).
        let (_, before) = load_verified(&path, &new_auth)?;
        assert!(matches!(before, Integrity::Broken { .. }));
        let outcome = rekey(&path, 300, &new_auth, "cài lại Windows")?;
        assert_eq!(outcome.prior_entries, 4);
        assert_eq!(outcome.anchors_matched, 2);
        // Bản lưu chỉ-đọc = nguyên văn lịch sử trước khi thay khoá + nhãn có SHA-256 khớp.
        let archived = std::fs::read(&outcome.archive)?;
        assert_eq!(
            archived
                .split(|b| *b == b'\n')
                .filter(|l| !l.is_empty())
                .count(),
            4
        );
        let label = std::fs::read_to_string(format!("{}.label.txt", outcome.archive.display()))?;
        assert!(label.contains("KHÔNG XÁC MINH ĐƯỢC BẰNG MAC"));
        assert!(label.contains(&sha256_hex(&archived)));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&outcome.archive)?.permissions().mode() & 0o777;
            assert_eq!(mode, 0o400);
        }
        assert!(outcome.anchor_errors.is_empty());
        let (entries, after) = load_verified(&path, &new_auth)?;
        assert_eq!(after, Integrity::Ok { entries: 5 });
        assert_eq!(active_rekey(&entries, &new).map(|e| e.seq), Some(5));
        // Ghi tiếp bằng khoá mới.
        let next = record_scan(&path, &[], &[], 400, &new_auth)?;
        assert_eq!(next.integrity_before, Some(Integrity::Ok { entries: 5 }));
        // Lặp lại thay khoá: từ chối.
        assert!(matches!(
            rekey(&path, 500, &new_auth, "lặp"),
            Err(RekeyError::Refused(_))
        ));
        // Sửa một mục CŨ sau khi thay khoá ⇒ chuỗi băm gãy.
        let text = std::fs::read_to_string(&path)?;
        std::fs::write(&path, text.replacen("\"ts\":100", "\"ts\":101", 1))?;
        let (_, tampered) = load_verified(&path, &new_auth)?;
        assert!(matches!(tampered, Integrity::Broken { line: 1, .. }));
        Ok(())
    }

    #[test]
    fn rekey_refuses_broken_or_truncated_history() -> Result<(), RekeyError> {
        let path = temp_path("rekey-refuse");
        let a = anchors(&path);
        let (old, new) = (key(), other_key());
        let old_auth = Auth {
            key: &old,
            anchors: &a,
        };
        record_scan(&path, &[sample("a")], &[], 100, &old_auth)?;
        record_scan(&path, &[], &[], 200, &old_auth)?;
        let new_auth = Auth {
            key: &new,
            anchors: &a,
        };
        let text = std::fs::read_to_string(&path)?;
        let kept: Vec<&str> = text.lines().take(2).collect();
        std::fs::write(&path, format!("{}\n", kept.join("\n")))?;
        assert!(matches!(
            rekey(&path, 300, &new_auth, "x"),
            Err(RekeyError::Refused(reason)) if reason.contains("cắt đuôi")
        ));
        std::fs::write(&path, text.replacen("\"ts\":200", "\"ts\":201", 1))?;
        assert!(matches!(
            rekey(&path, 300, &new_auth, "x"),
            Err(RekeyError::Refused(reason)) if reason.contains("chuỗi băm hỏng")
        ));
        Ok(())
    }
}
