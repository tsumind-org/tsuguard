//! Đưa cảnh báo S4 của daemon tới agent đang sửa mã (ADR-0018): hook Claude hỏi daemon qua IPC rồi kèm cảnh báo còn mở
//! của đúng repo đang làm vào ngữ cảnh agent; tệp mà lệnh vừa sửa thì kiểm ngay, không cần daemon. Nhờ vậy secret ghi
//! bằng đường mà hook không thấy nội dung (script, trình sinh mã, công cụ khác) vẫn tới agent ở lần gọi công cụ kế tiếp.
//!
//! - Chỉ mang luật, mức và vị trí; KHÔNG mang `body` của cảnh báo (có bản che).
//! - Mỗi cảnh báo một lần cho mỗi phiên; `SessionStart` (mở, `/clear`, nén ngữ cảnh) nhắc lại từ đầu.
//! - Quét lại tệp ngay trước khi báo: secret đã gỡ hoặc tệp đã gitignore ⇒ không báo.
//! - Daemon không trả lời trong [`IPC_WAIT`] ⇒ bỏ qua; riêng `SessionStart` nói rõ nếu daemon đã cài mà không theo dõi.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::Value;
use tsuguard_agent::ipc::{self, Request};
use tsuguard_agent::watch::scan_file_checked;
use tsuguard_core::scan::{nearest_git_holder, repo_root};

use crate::gate;
use crate::paths;
use crate::scan::{PATH_NOTE, safe, shown_path};

const IPC_WAIT: Duration = Duration::from_secs(1);
/// Số cảnh báo tối đa mỗi lần; phần còn lại tới ở lần gọi sau (cảnh báo của daemon) hoặc được nêu tên tệp (`suspects`).
const MAX_ITEMS: usize = 5;
/// Hạn quét lại mỗi lần gọi (kiểm giữa hai tệp); phần còn lại như [`MAX_ITEMS`].
const SCAN_BUDGET: Duration = Duration::from_millis(100);
/// Số tệp chưa kiểm kịp được nêu tên.
const MAX_UNCHECKED: usize = 20;
const KEEP: Duration = Duration::from_secs(7 * 24 * 3600);

/// Thông điệp kèm theo cho sự kiện `event` (rỗng = không có gì mới). Lỗi ⇒ im lặng: đây là kênh bổ sung, không được
/// làm hỏng cổng chính.
///
/// `suspects`: (tệp, vân tay) thấy trong diff mà Claude Code gửi kèm lệnh vừa chạy.
pub fn messages(
    input: &Value,
    event: &str,
    cwd: &Path,
    suspects: Vec<(PathBuf, String)>,
) -> Vec<String> {
    let start = event == "SessionStart";
    if !start
        && !matches!(
            event,
            "UserPromptSubmit" | "PostToolUse" | "PostToolUseFailure"
        )
    {
        return Vec::new();
    }
    let mut out = Vec::new();
    if start {
        prune();
        out.extend(health());
    }
    let session = input
        .get("session_id")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let seen_file = seen_path(session);
    let mut seen = if start {
        Seen::default()
    } else {
        read_seen(&seen_file)
    };
    let file = input
        .pointer("/tool_input/file_path")
        .and_then(Value::as_str)
        .map(Path::new);
    let before = seen.0.clone();
    let (lines, unchecked) = new_alerts(cwd, file, suspects, &mut seen).unwrap_or_default();
    if start || seen.0 != before {
        let body: String = seen.0.iter().map(|m| format!("{m}\n")).collect();
        if let Some(dir) = seen_file.parent()
            && paths::create_private_dir(dir).is_ok()
        {
            // Không ghi được ⇒ lần sau báo lặp, không mất cảnh báo.
            let _ = paths::write_private_atomic(&seen_file, body.as_bytes());
        }
    }
    if !lines.is_empty() {
        out.push(format!(
            "Tsu Guard [S4]: {} phát hiện secret trong tệp CHƯA gitignore của repo. Xử lý trước khi commit: chuyển giá trị sang tệp đã gitignore hoặc kho bí mật, không in lại giá trị; đã commit/đẩy thì báo người dùng để xoay khoá. Dương tính giả: người dùng đánh dấu ở khay Tsu Guard. {PATH_NOTE}\n{}",
            lines.len(),
            lines.join("\n")
        ));
    }
    if !unchecked.is_empty() {
        let mut list: Vec<String> = unchecked.iter().take(MAX_UNCHECKED).cloned().collect();
        if unchecked.len() > MAX_UNCHECKED {
            list.push(format!("và {} tệp khác", unchecked.len() - MAX_UNCHECKED));
        }
        out.push(format!(
            "Tsu Guard [S4]: lệnh vừa ghi nội dung giống secret vào {} tệp chưa kiểm xong trong lần này. Trước khi commit, kiểm từng tệp: tsuguard scan <tệp>. {PATH_NOTE}\n- {}",
            unchecked.len(),
            list.join("\n- ")
        ));
    }
    out
}

fn ask(request: Request) -> Option<Value> {
    gate::with_timeout(IPC_WAIT, move || {
        ipc::request(&ipc::socket_path(), &request)
    })?
    .ok()
}

/// Daemon đã cài mà chết hoặc không theo dõi thư mục nào: im lặng ở đây là cảm giác an toàn giả.
fn health() -> Option<String> {
    crate::install::active_install("daemon").ok()??;
    let problem = match ask(Request::Status) {
        None => "daemon không trả lời",
        Some(s) if s["watched_dirs"].as_u64() == Some(0) => {
            "daemon không theo dõi thư mục nào (vừa khởi động, hoặc project_roots sai)"
        }
        Some(_) => return None,
    };
    Some(format!(
        "Tsu Guard: {problem} ⇒ KHÔNG có cảnh báo secret theo thời gian thực. Người dùng chạy: tsuguard agent status"
    ))
}

/// Cảnh báo còn mở của một tệp: vân tay nào daemon đã thấy (cùng secret ở nhiều dòng cũ gộp làm một).
type Open = Vec<(PathBuf, BTreeSet<String>)>;

fn open_alerts(cwd: &Path, file: Option<&Path>, suspects: Vec<(PathBuf, String)>) -> Open {
    let reply = ask(Request::Alerts { limit: 500 }).unwrap_or_default();
    let mut alerts: Vec<(PathBuf, String)> = reply["alerts"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|v| v["sensor"] == "S4" && v["resolution"].is_null())
        .filter_map(|v| {
            Some((
                PathBuf::from(v["path"].as_str()?),
                v["key"].as_str()?.to_owned(),
            ))
        })
        .collect();
    if !alerts.is_empty() {
        let roots = roots(cwd, file);
        alerts.retain(|(path, _)| roots.iter().any(|r| path.starts_with(r)));
    }
    alerts.extend(suspects);
    let mut open: Open = Vec::new();
    for (path, key) in alerts {
        match open.iter_mut().find(|(p, _)| *p == path) {
            Some((_, keys)) => {
                keys.insert(key);
            }
            None => open.push((path, BTreeSet::from([key]))),
        }
    }
    open
}

/// Trả (cảnh báo mới, tệp trong `suspects` chưa kiểm xong). `suspects` chỉ có trong lần gọi này, nên tệp chưa kiểm phải
/// được nêu ra ngay: không có daemon thì không lần gọi nào sau đó nhắc lại.
fn new_alerts(
    cwd: &Path,
    file: Option<&Path>,
    suspects: Vec<(PathBuf, String)>,
    seen: &mut Seen,
) -> Option<(Vec<String>, Vec<String>)> {
    let written: BTreeSet<PathBuf> = suspects.iter().map(|(path, _)| path.clone()).collect();
    // Tệp không đổi từ lần kiểm trước thì chỉ tốn một lần `stat`: cảnh báo cũ đã gỡ không được làm chậm mọi lần gọi.
    let mut pending: Vec<_> = open_alerts(cwd, file, suspects)
        .into_iter()
        .filter_map(|(path, keys)| {
            let Some(stamp) = stamp(&path, &keys) else {
                // Tệp đã xoá cũng là đã gỡ: tạo lại cùng secret thì báo lại.
                for key in &keys {
                    seen.0.remove(&shown_mark(&path, key));
                }
                return None;
            };
            (!seen.0.contains(&stamp)).then_some((path, keys, stamp))
        })
        .collect();
    if pending.is_empty() {
        return None;
    }
    // Tệp lần trước chưa kiểm được (mất quyền đọc, git lỗi) xếp cuối: không chiếm hết hạn quét của tệp khác.
    pending.sort_by_key(|(path, ..)| seen.0.contains(&tried_mark(path)));
    let (mut scanner, _) = gate::scanner_for(cwd, false).ok()?;
    let started = Instant::now();
    let mut lines = Vec::new();
    // Tệp ngoài mọi repo không thuộc phạm vi S4 (không commit được).
    let mut unchecked: BTreeSet<PathBuf> = pending
        .iter()
        .map(|(path, ..)| path)
        .filter(|path| written.contains(*path))
        .filter(|path| path.parent().and_then(nearest_git_holder).is_some())
        .cloned()
        .collect();
    'files: for (path, keys, stamp) in pending {
        if started.elapsed() > SCAN_BUDGET {
            break;
        }
        let mut found = BTreeSet::new();
        let (alerts, complete) = scan_file_checked(&mut scanner, &path);
        for a in alerts {
            // Khớp theo vân tay, không theo luật hay dòng: secret khác cùng luật không giữ sống cảnh báo đã gỡ.
            if !keys.contains(&a.key) || !found.insert(a.key.clone()) {
                continue;
            }
            let mark = shown_mark(&path, &a.key);
            if seen.0.contains(&mark) {
                continue;
            }
            if lines.len() == MAX_ITEMS {
                break 'files;
            }
            seen.0.insert(mark);
            lines.push(format!(
                "- [{}] {} tại {}",
                safe(&a.severity),
                safe(a.rule.as_deref().unwrap_or_default()),
                shown_path(&scanner, &a.location)
            ));
        }
        if !complete {
            // Chưa biết tệp có sạch không: lần gọi sau kiểm lại.
            seen.0.insert(tried_mark(&path));
            continue;
        }
        unchecked.remove(&path);
        seen.0.remove(&tried_mark(&path));
        // Đã gỡ ⇒ quên dấu "đã báo": đặt lại thì báo lại.
        for key in keys.difference(&found) {
            seen.0.remove(&shown_mark(&path, key));
        }
        seen.0.insert(stamp);
    }
    let unchecked = unchecked
        .iter()
        .map(|path| shown_path(&scanner, &path.to_string_lossy()))
        .collect();
    Some((lines, unchecked))
}

/// Repo của thư mục làm việc và của tệp vừa đụng tới (agent hay sửa tệp ngoài `cwd`). `cwd` không thuộc repo nào (vd.
/// `~/projects`) ⇒ không nhận cảnh báo của mọi repo bên dưới. Giữ cả dạng chưa giải liên kết: daemon ghi đường dẫn
/// theo đúng `project_roots` người dùng khai.
fn roots(cwd: &Path, file: Option<&Path>) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut asked = None;
    for dir in [Some(cwd), file.and_then(Path::parent)]
        .into_iter()
        .flatten()
        .filter(|d| d.is_dir())
    {
        // Chung một `.git` với thư mục trước ⇒ đã có câu trả lời, không gọi git lần nữa.
        let holder = nearest_git_holder(dir);
        if holder.is_some() && holder == asked {
            if !out.is_empty() {
                out.push(dir.to_path_buf());
            }
            continue;
        }
        asked = holder;
        if let Some(root) = repo_root(dir) {
            out.extend(root.canonicalize());
            out.push(root);
            out.push(dir.to_path_buf());
        }
    }
    out
}

/// Dấu trạng thái của phiên: chỉ là chuỗi băm, không có đường dẫn hay vân tay.
#[derive(Default)]
struct Seen(BTreeSet<String>);

fn mark(kind: &str, path: &Path, rest: &str) -> String {
    let text = format!("{kind}\0{}\0{rest}", path.display());
    tsuguard_core::hash::sha256_hex(text.as_bytes())
        .chars()
        .take(32)
        .collect()
}

fn shown_mark(path: &Path, key: &str) -> String {
    mark("bao", path, key)
}

fn tried_mark(path: &Path) -> String {
    mark("thu", path, "")
}

/// Trạng thái tệp + tập cảnh báo mở của nó. `None` = không còn là tệp.
fn stamp(path: &Path, keys: &BTreeSet<String>) -> Option<String> {
    let meta = path.metadata().ok().filter(std::fs::Metadata::is_file)?;
    let modified = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_nanos());
    let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
    Some(mark(
        "tep",
        path,
        &format!("{modified}|{}|{}", meta.len(), keys.join(",")),
    ))
}

fn feed_dir() -> PathBuf {
    paths::data_dir().join("agent-feed")
}

/// Băm mã phiên: giá trị do bên ngoài đưa vào không được thành tên tệp.
fn seen_path(session: &str) -> PathBuf {
    let hash = tsuguard_core::hash::sha256_hex(session.as_bytes());
    feed_dir().join(hash.chars().take(16).collect::<String>())
}

fn read_seen(path: &Path) -> Seen {
    Seen(
        std::fs::read_to_string(path)
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect(),
    )
}

/// Xoá dấu "đã báo" của phiên cũ.
fn prune() {
    let Ok(entries) = std::fs::read_dir(feed_dir()) else {
        return;
    };
    for e in entries.flatten() {
        let old = e
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age > KEEP);
        if old {
            let _ = std::fs::remove_file(e.path());
        }
    }
}
