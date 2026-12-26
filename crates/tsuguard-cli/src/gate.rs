//! Phần chung của các cổng (Git, Claude Code): áp chính sách cho phát hiện, lối vượt `TSUGUARD_ALLOW`, nhật ký vượt,
//! chạy có thời hạn + fail-open (PLAN mục 2, ADR-0007).

use std::collections::HashSet;
use std::sync::mpsc;
use std::time::Duration;

use std::path::Path;

use tsuguard_core::finding::Finding;
use tsuguard_core::policy::{Action, Gate, Policy};
use tsuguard_core::rules::Engine;
use tsuguard_core::scan::Scanner;
use tsuguard_core::secret::{Fingerprint, FingerprintKey};

use crate::paths;
use crate::scan::{HIDDEN_PATH, path_has_secret};

/// Một phát hiện đã quyết.
pub struct Decided {
    pub finding: Finding,
    pub action: Action,
    pub reason: String,
    /// Bị cấu hình repo cố bỏ qua nhưng chính sách không cho (chế độ nghiêm).
    pub repo_override_refused: bool,
    /// Được hạ từ chặn xuống cảnh báo nhờ `TSUGUARD_ALLOW`.
    pub bypassed: bool,
}

pub struct Decision {
    pub items: Vec<Decided>,
    /// Số phát hiện cấu hình repo bỏ qua (và chính sách cho phép bỏ).
    pub repo_suppressed: usize,
}

impl Decision {
    /// Chặn trước, rồi nặng trước: danh sách bị cắt ngắn không làm mất mục quan trọng.
    pub fn sort(&mut self) {
        self.items.sort_by_key(|d| {
            (
                std::cmp::Reverse(d.action),
                std::cmp::Reverse(d.finding.severity),
            )
        });
    }

    pub fn blocked(&self) -> bool {
        self.items.iter().any(|d| d.action == Action::Block)
    }
}

/// Bộ quét + chính sách hiệu lực cho thư mục `cwd` (cấu hình người dùng + `.tsuguard.toml` của repo gần nhất).
/// `strict` = đích coi như public: cấu hình repo không nới được (ADR-0007 mục 5).
pub fn scanner_for(cwd: &Path, strict: bool) -> Result<(Scanner, Policy), String> {
    let mut config = crate::scan::load_config(cwd, None)?;
    config.strict = strict;
    let policy = config.policy.clone();
    let (engine, _) = Engine::builtin()?;
    let key = FingerprintKey::load_or_create(&paths::data_dir().join("fingerprint.key"))
        .map_err(|e| format!("khoá vân tay: {e}"))?;
    Ok((Scanner::new(engine, key, config), policy))
}

/// Vân tay trong `TSUGUARD_ALLOW` (phân tách bằng dấu phẩy/khoảng trắng; chỉ nhận vân tay đầy đủ 32 hex).
pub fn allow_list() -> HashSet<String> {
    std::env::var("TSUGUARD_ALLOW")
        .unwrap_or_default()
        .split([',', ' ', ';'])
        .filter_map(|s| Fingerprint::parse(s.trim()).map(|f| f.to_string()))
        .collect()
}

pub fn decide(
    findings: Vec<Finding>,
    repo_suppressed: Vec<Finding>,
    gate: Gate,
    policy: &Policy,
    allow: &HashSet<String>,
) -> Decision {
    let mut items = Vec::new();
    let mut suppressed = 0;
    let all = findings
        .into_iter()
        .map(|f| (f, false))
        .chain(repo_suppressed.into_iter().map(|f| (f, true)));
    for (f, from_repo) in all {
        let v = policy.verdict(gate, f.severity, &f.rule);
        if from_repo && v.action != Action::Block {
            suppressed += 1;
            continue;
        }
        if v.action == Action::Off {
            continue;
        }
        let bypassed = v.action == Action::Block && allow.contains(&f.fingerprint.to_string());
        items.push(Decided {
            action: if bypassed { Action::Warn } else { v.action },
            reason: v.reason,
            repo_override_refused: from_repo,
            bypassed,
            finding: f,
        });
    }
    let mut decision = Decision {
        items,
        repo_suppressed: suppressed,
    };
    decision.sort();
    decision
}

/// Ghi mỗi lần vượt vào `$TSUGUARD_HOME/bypass.jsonl` (không có giá trị secret).
pub fn log_bypasses(
    d: &Decision,
    scanner: &Scanner,
    gate: Gate,
    repo: &str,
    remote: &str,
) -> Result<(), String> {
    let path = paths::data_dir().join("bypass.jsonl");
    let ts = jiff::Timestamp::now().to_string();
    for item in d.items.iter().filter(|i| i.bypassed) {
        let shown = if path_has_secret(scanner, &item.finding.path) {
            HIDDEN_PATH
        } else {
            &item.finding.path
        };
        let line = serde_json::json!({
            "ts": ts,
            "gate": gate.key(),
            "repo": repo,
            "remote": remote,
            "rule": item.finding.rule,
            "path": shown,
            "fingerprint": item.finding.fingerprint.to_string(),
        });
        paths::append_private(&path, &line.to_string())
            .map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

/// Chạy `job` trong luồng riêng với thời hạn; hết hạn ⇒ `None` (người gọi fail-open).
pub fn with_timeout<T: Send + 'static>(
    timeout: Duration,
    job: impl FnOnce() -> T + Send + 'static,
) -> Option<T> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(job());
    });
    rx.recv_timeout(timeout).ok()
}

/// `TSUGUARD_HOOK_TIMEOUT` (giây), mặc định 60.
pub fn hook_timeout() -> Duration {
    let secs = std::env::var("TSUGUARD_HOOK_TIMEOUT")
        .ok()
        .and_then(|v| v.trim().parse::<u64>().ok())
        .filter(|v| *v > 0)
        .unwrap_or(60);
    Duration::from_secs(secs)
}
