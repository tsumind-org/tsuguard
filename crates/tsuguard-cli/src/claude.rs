//! `tsuguard hook claude`: cổng S2 cho Claude Code (`PreToolUse` Bash/Write/Edit/MultiEdit/NotebookEdit,
//! `UserPromptSubmit`). Đọc JSON trên stdin; chặn ⇒ mã 2 + lý do trên stderr; cảnh báo ⇒ mã 0 + JSON `systemMessage`.
//!
//! Thông điệp gửi về Claude Code **không chứa bản che** (chỉ luật, mức, vị trí, vân tay): đầu ra hook nằm trong ngữ
//! cảnh mô hình và bản ghi phiên. JSON hỏng / lỗi nội bộ / hết giờ ⇒ cho qua (PLAN mục 2). Sống chung, không thay
//! `noleak-guard.py`.

use std::io::Read;
use std::path::PathBuf;
use std::process::ExitCode;

use serde_json::Value;
use tsuguard_core::finding::Finding;
use tsuguard_core::policy::{Action, Gate};

use crate::claude_input::{Target, target};
use crate::gate::{self, Decision};
use crate::scan::safe;

/// Giới hạn dữ liệu đọc từ stdin. Lớn hơn ⇒ JSON bị cụt, không đọc được ⇒ cho qua kèm cảnh báo.
const MAX_INPUT: u64 = 8 << 20;

pub fn run() -> ExitCode {
    let mut raw = String::new();
    if std::io::stdin()
        .take(MAX_INPUT)
        .read_to_string(&mut raw)
        .is_err()
    {
        // Gồm cả đầu vào quá giới hạn bị cắt giữa một ký tự nhiều byte: phải nói ra, không im lặng cho qua.
        warn_json("Tsu Guard: không đọc được dữ liệu hook - cho qua.");
        return ExitCode::SUCCESS;
    }
    let timeout = gate::hook_timeout();
    match gate::with_timeout(timeout, move || evaluate(&raw)) {
        Some(Ok(Some((decision, t, notes)))) => respond(&decision, &t, &notes),
        Some(Ok(None)) => ExitCode::SUCCESS,
        Some(Err(e)) => {
            warn_json(&format!(
                "Tsu Guard: lỗi nội bộ, không kiểm được ({}) - cho qua.",
                safe(&e)
            ));
            ExitCode::SUCCESS
        }
        None => {
            warn_json("Tsu Guard: quét quá thời hạn - cho qua.");
            ExitCode::SUCCESS
        }
    }
}

/// (quyết định, phần đã quét, lưu ý kèm theo).
type Evaluated = (Decision, Target, Vec<String>);

fn evaluate(raw: &str) -> Result<Option<Evaluated>, String> {
    let input: Value =
        serde_json::from_str(raw).map_err(|_| "JSON hook không hợp lệ".to_owned())?;
    let Some(t) = target(&input) else {
        return Ok(None);
    };
    let cwd = input
        .get("cwd")
        .and_then(Value::as_str)
        .map(PathBuf::from)
        .filter(|p| p.is_dir())
        .unwrap_or_else(|| PathBuf::from("."));
    let (scanner, policy) = gate::scanner_for(&cwd, false)?;
    let mut findings: Vec<Finding> = Vec::new();
    for (path, data) in &t.parts {
        findings.extend(scanner.scan_bytes(path, data.as_bytes()));
    }
    for p in &t.referenced_paths {
        findings.extend(scanner.scan_bytes(p, b""));
    }
    findings.retain(|f| !scanner.config.is_allowed(f));
    let mut decision = gate::decide(findings, Vec::new(), t.gate, &policy, &gate::allow_list());
    gate::log_bypasses(&decision, t.gate, &cwd.display().to_string(), "")?;
    // S5: lệnh phát hành trong lệnh Bash ⇒ quét đúng nội dung sắp phát hành (cổng `publish`).
    let mut notes = Vec::new();
    if matches!(t.gate, Gate::ClaudeBash | Gate::ClaudeBashEgress) {
        let cmd = t.parts.first().map(|p| p.1.as_str()).unwrap_or_default();
        for (target, dir) in crate::publish_cmd::in_command_line(cmd, &cwd) {
            let checked = dir
                .ok_or_else(|| "không rõ thư mục chạy lệnh".to_owned())
                .and_then(|dir| crate::publish::check(&target, &dir));
            match checked {
                Ok(ch) => {
                    decision.items.extend(ch.decision.items);
                    decision.repo_suppressed += ch.decision.repo_suppressed;
                }
                Err(e) => notes.push(format!(
                    "Tsu Guard: không kiểm được nội dung {} ({}) - cho qua, hãy tự kiểm.",
                    target.label(),
                    safe(&e)
                )),
            }
        }
    }
    notes.dedup();
    Ok(Some((decision, t, notes)))
}

/// Thông điệp không có giá trị hay bản che.
pub fn message(d: &Decision, t: &Target) -> String {
    let mut lines = vec![format!(
        "Tsu Guard [{}]: {} phát hiện trong {}",
        t.gate,
        d.items.len(),
        t.label
    )];
    for i in &d.items {
        let f = &i.finding;
        let loc = if f.line == 0 {
            safe(&f.path)
        } else {
            format!("{}:{}", safe(&f.path), f.line)
        };
        lines.push(format!(
            "- {} [{}] {} ({}) tại {loc}; vân tay {}",
            if i.bypassed {
                "VƯỢT".to_owned()
            } else {
                i.action.label_vi().to_owned()
            },
            f.severity.label_vi(),
            f.rule,
            safe(&f.description),
            f.fingerprint
        ));
    }
    if d.blocked() {
        lines.push(match t.gate {
            Gate::ClaudePrompt => "Prompt bị chặn, CHƯA gửi đi. Gõ lại không kèm secret (dùng tên biến môi trường/tệp .env thay vì dán giá trị). Nếu secret là thật và đã dán ở nơi khác: xoay khoá.".into(),
            _ => "Đã chặn. Không đưa giá trị secret vào lệnh/tệp gửi ra ngoài: truyền qua biến môi trường hoặc tệp đã gitignore.".into(),
        });
        lines.push("Dương tính giả: đặt TSUGUARD_ALLOW=<vân tay> cho tiến trình Claude Code, hoặc thêm [[allow]] vào ~/.config/tsuguard/config.toml. Xem: tsuguard policy explain".into());
    }
    lines.join("\n")
}

fn warn_json(msg: &str) {
    println!("{}", serde_json::json!({ "systemMessage": msg }));
}

fn respond(d: &Decision, t: &Target, notes: &[String]) -> ExitCode {
    if d.items.is_empty() {
        if !notes.is_empty() {
            warn_json(&notes.join("\n"));
        }
        return ExitCode::SUCCESS;
    }
    let mut msg = message(d, t);
    for n in notes {
        msg.push('\n');
        msg.push_str(n);
    }
    if d.items.iter().any(|i| i.action == Action::Block) {
        eprintln!("{msg}");
        ExitCode::from(2)
    } else {
        warn_json(&msg);
        ExitCode::SUCCESS
    }
}
