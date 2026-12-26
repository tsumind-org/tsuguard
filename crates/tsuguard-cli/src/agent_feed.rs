//! Đưa cảnh báo S4 của daemon tới agent đang sửa mã (ADR-0018): hook Claude hỏi daemon qua IPC rồi kèm cảnh báo còn mở
//! của đúng repo đang làm vào ngữ cảnh agent. Nhờ vậy secret ghi bằng đường mà hook không thấy nội dung (script, trình
//! sinh mã, công cụ khác) vẫn tới agent ở lần gọi công cụ kế tiếp.
//!
//! - Chỉ mang luật, mức và vị trí; KHÔNG mang `body` của cảnh báo (có bản che).
//! - Mỗi cảnh báo một lần cho mỗi phiên; `SessionStart` (mở, `/clear`, nén ngữ cảnh) nhắc lại từ đầu.
//! - Quét lại tệp ngay trước khi báo: secret đã gỡ hoặc tệp đã gitignore ⇒ không báo.
//! - Daemon không trả lời trong [`IPC_WAIT`] ⇒ bỏ qua; riêng `SessionStart` nói rõ nếu daemon đã cài mà không theo dõi.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;
use tsuguard_agent::ipc::{self, Request};
use tsuguard_agent::watch::scan_file;

use crate::gate;
use crate::paths;
use crate::scan::safe;

const IPC_WAIT: Duration = Duration::from_secs(1);
/// Số cảnh báo tối đa mỗi lần; phần còn lại tới ở lần gọi sau.
const MAX_ITEMS: usize = 5;
const KEEP: Duration = Duration::from_secs(7 * 24 * 3600);

/// Thông điệp kèm theo cho sự kiện `event` (rỗng = không có gì mới). Lỗi ⇒ im lặng: đây là kênh bổ sung, không được
/// làm hỏng cổng chính.
pub fn messages(input: &Value, event: &str, cwd: &Path) -> Vec<String> {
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
        BTreeSet::new()
    } else {
        read_seen(&seen_file)
    };
    let file = input
        .pointer("/tool_input/file_path")
        .and_then(Value::as_str)
        .map(Path::new);
    let lines = new_alerts(cwd, file, &mut seen).unwrap_or_default();
    if start || !lines.is_empty() {
        let body: String = seen.iter().map(|id| format!("{id}\n")).collect();
        if let Some(dir) = seen_file.parent()
            && paths::create_private_dir(dir).is_ok()
        {
            // Không ghi được ⇒ lần sau báo lặp, không mất cảnh báo.
            let _ = paths::write_private_atomic(&seen_file, body.as_bytes());
        }
    }
    if !lines.is_empty() {
        out.push(format!(
            "Tsu Guard [S4]: {} phát hiện secret trong tệp CHƯA gitignore của repo:\n{}\nXử lý trước khi commit: chuyển giá trị sang tệp đã gitignore hoặc kho bí mật, không in lại giá trị; đã commit/đẩy thì báo người dùng để xoay khoá. Dương tính giả: người dùng đánh dấu ở khay Tsu Guard.",
            lines.len(),
            lines.join("\n")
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

fn new_alerts(cwd: &Path, file: Option<&Path>, seen: &mut BTreeSet<i64>) -> Option<Vec<String>> {
    let reply = ask(Request::Alerts { limit: 500 })?;
    let mut open: Vec<(i64, PathBuf, String, String, String)> = reply["alerts"]
        .as_array()?
        .iter()
        .filter(|v| v["sensor"] == "S4" && v["resolution"].is_null())
        .filter_map(|v| {
            let text = |k: &str| v[k].as_str().map(str::to_owned);
            Some((
                v["id"].as_i64().filter(|id| !seen.contains(id))?,
                PathBuf::from(text("path")?),
                text("rule")?,
                text("severity")?,
                text("location")?,
            ))
        })
        .collect();
    if open.is_empty() {
        return None;
    }
    let roots = roots(cwd, file);
    open.retain(|(_, path, ..)| roots.iter().any(|r| path.starts_with(r)));
    if open.is_empty() {
        return None;
    }
    let (mut scanner, _) = gate::scanner_for(cwd, false).ok()?;
    let mut lines = Vec::new();
    for (id, path, rule, severity, location) in open {
        if lines.len() == MAX_ITEMS {
            break;
        }
        // Đã gỡ: không đánh dấu "đã báo" - secret quay lại thì daemon giữ nguyên id cũ, vẫn phải báo.
        let still = path.is_file()
            && scan_file(&mut scanner, &path)
                .iter()
                .any(|a| a.rule.as_deref() == Some(rule.as_str()));
        if still {
            seen.insert(id);
            lines.push(format!(
                "- [{}] {} tại {}",
                safe(&severity),
                safe(&rule),
                safe(&location)
            ));
        }
    }
    Some(lines)
}

/// Repo của thư mục làm việc và của tệp vừa đụng tới (agent hay sửa tệp ngoài `cwd`). Giữ cả dạng chưa giải liên kết:
/// daemon ghi đường dẫn theo đúng `project_roots` người dùng khai.
fn roots(cwd: &Path, file: Option<&Path>) -> Vec<PathBuf> {
    let mut out = vec![
        tsuguard_core::scan::repo_root(cwd).unwrap_or_else(|| cwd.to_path_buf()),
        cwd.to_path_buf(),
    ];
    out.extend(
        file.and_then(Path::parent)
            .filter(|d| d.is_dir())
            .and_then(tsuguard_core::scan::repo_root),
    );
    let real: Vec<PathBuf> = out.iter().filter_map(|p| p.canonicalize().ok()).collect();
    out.extend(real);
    out
}

fn feed_dir() -> PathBuf {
    paths::data_dir().join("agent-feed")
}

/// Băm mã phiên: giá trị do bên ngoài đưa vào không được thành tên tệp.
fn seen_path(session: &str) -> PathBuf {
    let hash = tsuguard_core::hash::sha256_hex(session.as_bytes());
    feed_dir().join(hash.chars().take(16).collect::<String>())
}

fn read_seen(path: &Path) -> BTreeSet<i64> {
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.parse().ok())
        .collect()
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
