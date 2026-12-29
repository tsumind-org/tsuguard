//! JSON của hook Claude Code và dòng lệnh Bash trong đó (`claude_input.rs`, `publish_cmd.rs` của CLI). CLI chỉ có
//! chương trình chạy, không có thư viện, nên nạp thẳng hai tệp chỉ phân tích chuỗi.
#![no_main]

#[path = "../../crates/tsuguard-cli/src/claude_input.rs"]
mod claude_input;
#[allow(dead_code)]
#[path = "../../crates/tsuguard-cli/src/publish_cmd.rs"]
mod publish_cmd;

use libfuzzer_sys::fuzz_target;
use serde_json::{Value, json};
use std::path::Path;
use tsuguard_core::policy::Gate;

fn check(input: &Value) {
    // Diff của lệnh chỉ dẫn tới tệp cần kiểm: không bao giờ có mục rỗng.
    for (path, added) in claude_input::written(input) {
        assert!(!path.is_empty() && !added.is_empty());
    }
    let Some(t) = claude_input::target(input) else {
        return;
    };
    let ti = &input["tool_input"];
    let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    if t.gate == Gate::ClaudeOutput {
        assert_eq!(t.parts.len(), 1);
        if let Some(out) = input["tool_response"]["stdout"].as_str()
            && input["hook_event_name"] == "PostToolUse"
        {
            assert!(t.parts[0].1.contains(out));
        }
        return;
    }
    // Nội dung sắp ghi/gửi phải tới bộ quét nguyên vẹn.
    let want: Vec<String> = match input["tool_name"].as_str() {
        _ if input["hook_event_name"] == "UserPromptSubmit" => vec![text(&input["prompt"])],
        Some("Bash" | "PowerShell") => vec![text(&ti["command"])],
        Some("Write") => vec![text(&ti["content"])],
        Some("Edit") => vec![text(&ti["new_string"])],
        Some("NotebookEdit") => vec![text(&ti["new_source"])],
        Some("MultiEdit") => ti["edits"]
            .as_array()
            .map(|e| e.iter().map(|e| text(&e["new_string"])).collect())
            .unwrap_or_default(),
        other => panic!("công cụ ngoài phạm vi mà vẫn quét: {other:?}"),
    };
    assert!(t.parts.iter().map(|p| &p.1).eq(&want));
    if input["tool_name"] == "Bash" && input["hook_event_name"] == "PreToolUse" {
        for (_, dir) in publish_cmd::in_command_line(&want[0], Path::new("/w")) {
            assert!(dir.is_none_or(|d| d.as_os_str().len() <= 4096));
        }
    }
}

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    if let Ok(input) = serde_json::from_str::<Value>(text) {
        check(&input);
    }
    // Đầu vào là chính dòng lệnh, để fuzzer không phải tự thoát ký tự JSON.
    check(&json!({
        "hook_event_name": "PreToolUse",
        "tool_name": "Bash",
        "tool_input": { "command": text },
    }));
    check(&json!({
        "hook_event_name": "PostToolUse",
        "tool_name": "Bash",
        "tool_response": { "stdout": text, "stderr": "" },
    }));
    check(&json!({
        "hook_event_name": "PostToolUse",
        "tool_name": "Bash",
        "tool_response": { "stdout": "", "bashEditDiff": { "files": [
            { "filePath": "/w/a", "hunks": [{ "lines": text.lines().collect::<Vec<_>>() }] },
        ] } },
    }));
});
