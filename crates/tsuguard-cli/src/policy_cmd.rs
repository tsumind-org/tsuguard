//! `tsuguard policy explain [--remote URL] [ĐƯỜNG_DẪN]`: chính sách hiệu lực + nguồn từng ô (ADR-0007).

use std::path::PathBuf;
use std::process::ExitCode;

use tsuguard_core::policy::Gate;

use crate::scan::{load_config, safe};

pub fn run(args: &[String]) -> Result<ExitCode, String> {
    let mut it = args.iter();
    match it.next().map(String::as_str) {
        Some("explain") => {}
        _ => return Err("cách dùng: tsuguard policy explain [--remote URL] [ĐƯỜNG_DẪN]".into()),
    }
    let mut remote = None;
    let mut path = PathBuf::from(".");
    while let Some(a) = it.next() {
        match a.as_str() {
            "--remote" => remote = Some(it.next().ok_or("--remote cần URL")?.clone()),
            s if s.starts_with('-') => return Err(format!("tuỳ chọn không hợp lệ: {s}")),
            s => path = PathBuf::from(s),
        }
    }
    let config = load_config(&path, None)?;
    let p = &config.policy;
    println!(
        "Chính sách hiệu lực cho {} (mặc định ← cấu hình người dùng ← .tsuguard.toml của repo, repo chỉ siết)",
        safe(&path.display().to_string())
    );
    for (gate, row) in p.matrix() {
        println!();
        println!("[{gate}]");
        for (sev, v) in row {
            println!(
                "  {:<13} {:<9} {}",
                sev.label_vi(),
                v.action.label_vi(),
                v.reason
            );
        }
    }
    let rules = p.rule_overrides();
    println!();
    println!(
        "Ghi đè theo luật: {}",
        if rules.is_empty() {
            "không có".into()
        } else {
            String::new()
        }
    );
    for r in rules {
        println!("  {}", safe(&r));
    }
    let dests = p.destinations();
    println!(
        "Mẫu remote ([[policy.destination]]): {}",
        if dests.is_empty() {
            "chưa khai báo (mọi remote mạng ⇒ xử như public)".into()
        } else {
            String::new()
        }
    );
    for d in dests {
        println!("  {}", safe(&d));
    }
    println!(
        "Ngưỡng R2 (scan.max_new_files): {} tệp mới",
        config.max_new_files
    );
    if let Some(url) = remote {
        let c = p.classify(&url);
        println!();
        println!(
            "Remote {} ⇒ {} ⇒ cổng [{}]{}",
            safe(&tsuguard_core::policy::redact_url(&url)),
            c.visibility.label_vi(),
            Gate::for_push(c.visibility),
            if c.reason.is_empty() {
                String::new()
            } else {
                format!(" ({})", safe(&c.reason))
            }
        );
    }
    println!();
    println!(
        "Vượt một phát hiện đang bị chặn (ghi $TSUGUARD_HOME/bypass.jsonl): TSUGUARD_ALLOW=<vân tay đầy đủ> <lệnh>"
    );
    Ok(ExitCode::SUCCESS)
}
