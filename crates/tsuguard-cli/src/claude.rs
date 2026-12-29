//! `tsuguard hook claude`: cổng S2 cho Claude Code. Đọc JSON trên stdin.
//!
//! - `PreToolUse`, `UserPromptSubmit`: chặn ⇒ mã 2 + lý do trên stderr; cảnh báo ⇒ mã 0 + JSON.
//! - `PostToolUse`, `PostToolUseFailure`: đầu ra công cụ đã vào ngữ cảnh, không chặn được ⇒ chỉ cảnh báo.
//! - `SessionStart`, `UserPromptSubmit`, `PostToolUse*`: kèm cảnh báo S4 của daemon cho repo agent đang sửa (`agent_feed`).
//!
//! Cảnh báo đi hai đường (ADR-0018): `systemMessage` cho người dùng và `hookSpecificOutput.additionalContext` cho
//! agent - Claude Code không đưa `systemMessage` vào ngữ cảnh mô hình.
//!
//! Thông điệp gửi về Claude Code **không chứa bản che** (chỉ luật, mức, vị trí, vân tay): đầu ra hook nằm trong ngữ
//! cảnh mô hình và bản ghi phiên. JSON hỏng / lỗi nội bộ / hết giờ ⇒ cho qua (PLAN mục 2). Sống chung, không thay
//! `noleak-guard.py`.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_json::Value;
use tsuguard_core::finding::Finding;
use tsuguard_core::policy::Gate;

use crate::claude_input::{Target, target, written};
use crate::gate::{self, Decision};
use crate::scan::{PATH_NOTE, safe, shown_path};

/// Giới hạn dữ liệu đọc từ stdin. Lớn hơn ⇒ JSON bị cụt, không đọc được ⇒ cho qua kèm cảnh báo.
const MAX_INPUT: u64 = 8 << 20;
/// Số phát hiện liệt kê trong một thông điệp (nặng nhất trước).
const MAX_LISTED: usize = 15;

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
        Some(Ok(outcome)) => outcome.respond(),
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

/// Kết quả một lần gọi hook: các đoạn thông điệp (không giá trị, không bản che) và có chặn không.
#[derive(Default)]
struct Outcome {
    event: String,
    messages: Vec<String>,
    blocked: bool,
}

impl Outcome {
    fn respond(&self) -> ExitCode {
        if self.messages.is_empty() {
            return ExitCode::SUCCESS;
        }
        let msg = clip(&self.messages.join("\n"));
        if self.blocked {
            eprintln!("{msg}");
            return ExitCode::from(2);
        }
        println!(
            "{}",
            serde_json::json!({
                "systemMessage": msg,
                "hookSpecificOutput": { "hookEventName": self.event, "additionalContext": msg },
            })
        );
        ExitCode::SUCCESS
    }
}

/// Claude Code giới hạn 10 000 ký tự mỗi trường ⇒ tự cắt, giữ phần đầu (mức nặng nhất xếp trước).
fn clip(msg: &str) -> String {
    const MAX: usize = 9_000;
    if msg.chars().count() <= MAX {
        return msg.to_owned();
    }
    let head: String = msg.chars().take(MAX).collect();
    format!("{head}\n... (đã cắt bớt)")
}

fn evaluate(raw: &str) -> Result<Outcome, String> {
    let input: Value =
        serde_json::from_str(raw).map_err(|_| "JSON hook không hợp lệ".to_owned())?;
    let cwd = input
        .get("cwd")
        .and_then(Value::as_str)
        .map(PathBuf::from)
        .filter(|p| p.is_dir())
        .unwrap_or_else(|| PathBuf::from("."));
    let mut out = Outcome {
        event: input
            .get("hook_event_name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        ..Outcome::default()
    };
    let mut suspects = Vec::new();
    if let Some(t) = target(&input) {
        let (decision, notes) = scan_target(&t, &cwd, &written(&input), &mut suspects)?;
        // Đầu ra đã nằm trong ngữ cảnh: chính sách đặt "chặn" cũng chỉ còn báo được.
        out.blocked = decision.blocked() && t.gate != Gate::ClaudeOutput;
        if !decision.items.is_empty() {
            out.messages.push(message(&decision, &t));
        }
        out.messages.extend(notes);
    }
    if !out.blocked {
        out.messages.extend(crate::agent_feed::messages(
            &input, &out.event, &cwd, suspects,
        ));
    }
    Ok(out)
}

/// `written` = tệp mà lệnh vừa sửa; phát hiện trong đó (tệp, vân tay) thêm vào `suspects` để `agent_feed` kiểm lại tệp.
fn scan_target(
    t: &Target,
    cwd: &Path,
    written: &[(String, String)],
    suspects: &mut Vec<(PathBuf, String)>,
) -> Result<(Decision, Vec<String>), String> {
    let (scanner, policy) = gate::scanner_for(cwd, false)?;
    for (path, added) in written {
        let full = cwd.join(path);
        // Luật đánh dấu cả tệp tính vân tay theo đường dẫn: dùng tên tệp như lúc quét lại đúng tệp đó.
        let Some(name) = full.file_name().map(|n| n.to_string_lossy().into_owned()) else {
            continue;
        };
        suspects.extend(
            scanner
                .scan_bytes(&name, added.as_bytes())
                .iter()
                .map(|f| (full.clone(), f.fingerprint.as_str().to_owned())),
        );
    }
    let mut findings: Vec<Finding> = Vec::new();
    for (path, data) in &t.parts {
        findings.extend(scanner.scan_bytes(path, data.as_bytes()));
    }
    for p in &t.referenced_paths {
        findings.extend(scanner.scan_bytes(p, b""));
    }
    findings.retain(|f| !scanner.config.is_allowed(f));
    if t.gate == Gate::ClaudeOutput {
        // Luật theo tên tệp không chứng minh giá trị đã vào ngữ cảnh.
        findings.retain(|f| f.line > 0);
        // Vị trí trong đầu ra không được in: cùng một giá trị xuất hiện nhiều lần chỉ cần một dòng.
        let mut seen = std::collections::HashSet::new();
        findings.retain(|f| seen.insert((f.rule.clone(), f.fingerprint.as_str().to_owned())));
    }
    let mut decision = gate::decide(findings, Vec::new(), t.gate, &policy, &gate::allow_list());
    gate::log_bypasses(&decision, &scanner, t.gate, &cwd.display().to_string(), "")?;
    // S5: lệnh phát hành trong lệnh Bash ⇒ quét đúng nội dung sắp phát hành (cổng `publish`).
    let mut notes = Vec::new();
    if matches!(t.gate, Gate::ClaudeBash | Gate::ClaudeBashEgress) {
        let cmd = t.parts.first().map(|p| p.1.as_str()).unwrap_or_default();
        for (target, dir) in crate::publish_cmd::in_command_line(cmd, cwd) {
            let checked = dir
                .ok_or_else(|| "không rõ thư mục chạy lệnh".to_owned())
                .and_then(|dir| crate::publish::check(&target, &dir));
            match checked {
                Ok(ch) => {
                    // Đứng trước mục ngang hàng: tệp nằm ngoài câu lệnh nên agent khó tự thấy.
                    decision.items.splice(0..0, ch.decision.items);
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
    decision.sort();
    // Mục ngoài danh sách không được in nên không cần xử lý (mỗi đường dẫn là một lần quét).
    for i in decision.items.iter_mut().take(MAX_LISTED) {
        i.finding.path = shown_path(&scanner, &i.finding.path);
    }
    Ok((decision, notes))
}

/// Thông điệp không có giá trị hay bản che; `finding.path` đã qua [`shown_path`]. Lời dặn đứng trước danh sách để không
/// bao giờ bị cắt mất.
pub fn message(d: &Decision, t: &Target) -> String {
    let mut lines = vec![format!(
        "Tsu Guard [{}]: {} phát hiện trong {}",
        t.gate,
        d.items.len(),
        t.label
    )];
    if t.gate == Gate::ClaudeOutput {
        lines.push("Giá trị đã nằm trong ngữ cảnh phiên này: KHÔNG lặp lại, không ghi vào tệp, lệnh, commit hay tin nhắn. Báo người dùng (loại + nguồn); nếu là khoá thật thì đề nghị xoay khoá.".into());
    } else if !d.blocked() && !d.items.is_empty() {
        lines.push("Kiểm lại trước khi làm tiếp: giá trị thật chỉ được nằm trong tệp đã gitignore hoặc kho bí mật; không commit tệp này khi còn secret.".into());
    }
    if d.blocked() && t.gate != Gate::ClaudeOutput {
        lines.push(match t.gate {
            Gate::ClaudePrompt => "Prompt bị chặn, CHƯA gửi đi. Gõ lại không kèm secret (dùng tên biến môi trường/tệp .env thay vì dán giá trị). Nếu secret là thật và đã dán ở nơi khác: xoay khoá.".into(),
            _ => "Đã chặn. Không đưa giá trị secret vào lệnh/tệp gửi ra ngoài: truyền qua biến môi trường hoặc tệp đã gitignore.".into(),
        });
        lines.push(format!(
            "Dương tính giả: người dùng đặt TSUGUARD_ALLOW=<vân tay> cho tiến trình Claude Code, hoặc thêm [[allow]] vào {}. Xem: tsuguard policy explain",
            crate::paths::config_dir().join("config.toml").display()
        ));
    }
    if !d.items.is_empty() {
        lines.push(PATH_NOTE.into());
    }
    for i in d.items.iter().take(MAX_LISTED) {
        let f = &i.finding;
        // Đầu ra công cụ được gom từ nhiều trường: số dòng không ứng với tệp nào.
        let loc = if f.line == 0 || t.gate == Gate::ClaudeOutput {
            f.path.clone()
        } else {
            format!("{}:{}", f.path, f.line)
        };
        lines.push(format!(
            "- {} [{}] {} ({}) tại {loc}; vân tay {}",
            if i.bypassed {
                "VƯỢT".to_owned()
            } else {
                i.action.label_vi().to_owned()
            },
            f.severity.label_vi(),
            safe(&f.rule),
            safe(&f.description).chars().take(160).collect::<String>(),
            f.fingerprint
        ));
    }
    if d.items.len() > MAX_LISTED {
        lines.push(format!("- và {} mục nữa", d.items.len() - MAX_LISTED));
    }
    lines.join("\n")
}

fn warn_json(msg: &str) {
    println!("{}", serde_json::json!({ "systemMessage": msg }));
}
