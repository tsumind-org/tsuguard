//! `tsuguard audit` (S7 + S9, báo cáo tuần Markdown cục bộ) và `tsuguard hygiene` (chỉ S9). Chỉ đọc máy; chỉ ghi báo cáo
//! của chính Tsu Guard (600) vào `<dữ liệu>/reports/`.

use std::path::PathBuf;
use std::process::ExitCode;

use tsuguard_agent::audit::{self, AuditItem};
use tsuguard_agent::{hygiene, paths};
use tsuguard_core::ioc::Severity;
use tsuguard_core::rules::Engine;
use tsuguard_core::scan::Scanner;
use tsuguard_core::secret::FingerprintKey;

fn now() -> i64 {
    jiff::Timestamp::now().as_second()
}

struct Args {
    json: bool,
    history: bool,
    write: bool,
    roots: Vec<PathBuf>,
}

fn parse(args: &[String], command: &str) -> Result<Args, String> {
    let mut out = Args {
        json: false,
        history: true,
        write: true,
        roots: Vec::new(),
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--json" => out.json = true,
            "--no-history" if command == "audit" => out.history = false,
            "--no-write" if command == "audit" => out.write = false,
            "--root" => out
                .roots
                .push(PathBuf::from(it.next().ok_or("--root cần thư mục")?)),
            other => return Err(format!("{command}: đối số lạ {other}")),
        }
    }
    Ok(out)
}

fn print_items(title: &str, items: &[&AuditItem]) {
    println!("{title}");
    if items.is_empty() {
        println!("  ✅ không có mục nào");
    }
    for i in items {
        println!(
            "  [{}] {}: {}\n      {}",
            i.severity.label_vi(),
            i.kind.label_vi(),
            i.subject,
            i.detail
        );
        if let Some(s) = &i.suggestion {
            println!("      gợi ý (Tsu Guard không tự chạy): {s}");
        }
    }
}

fn exit_for(high: usize, any: usize) -> ExitCode {
    if high > 0 {
        ExitCode::from(1)
    } else if any > 0 {
        ExitCode::from(3)
    } else {
        ExitCode::SUCCESS
    }
}

pub fn run_audit(args: &[String]) -> Result<ExitCode, String> {
    let a = parse(args, "audit")?;
    let config = tsuguard_agent::config::user_config();
    let (mut opts, threshold) = audit::default_options(&config);
    if !a.roots.is_empty() {
        opts.roots = a.roots;
    }
    opts.history = a.history;
    // Luôn có bộ quét: worktree (Phase PD b) quét cả khi `--no-history`; lịch sử git vẫn theo `opts.history`.
    let mut scanner = {
        let (engine, _) = Engine::builtin()?;
        let key = FingerprintKey::load_or_create(&paths::data_dir().join("fingerprint.key"))
            .map_err(|e| format!("khoá vân tay: {e}"))?;
        Some(Scanner::new(engine, key, config))
    };
    let weekly = audit::weekly(&opts, threshold, scanner.as_mut());
    let date = audit::date_utc(now());
    let written = if a.write {
        let text = audit::render_markdown(&weekly, &date);
        Some(
            audit::write_report(&audit::reports_dir(), &date, &text)
                .map_err(|e| format!("không ghi được báo cáo: {e}"))?,
        )
    } else {
        None
    };
    if a.json {
        println!(
            "{:#}",
            serde_json::json!({ "report": weekly, "written": written })
        );
    } else {
        let s7: Vec<&AuditItem> = weekly.audit.items.iter().collect();
        let s9: Vec<&AuditItem> = weekly.hygiene.iter().collect();
        println!(
            "Tsu Guard - kiểm định kỳ: {} repo, {} mục trong ~ đã duyệt",
            weekly.audit.repos.len(),
            weekly.audit.entries_seen
        );
        print_items("S7 kiểm định kỳ:", &s7);
        print_items("S9 vệ sinh dev (chỉ báo):", &s9);
        println!("  {}", hygiene::CLEANUP_OWNER);
        for e in weekly
            .audit
            .skipped
            .iter()
            .chain(weekly.audit.errors.iter())
        {
            println!("⚠️  {e}");
        }
        if let Some(p) = &written {
            println!("Báo cáo: {}", p.display());
        }
    }
    Ok(exit_for(
        weekly.count_at_least(Severity::High),
        weekly.all_items().count(),
    ))
}

pub fn run_hygiene(args: &[String]) -> Result<ExitCode, String> {
    let a = parse(args, "hygiene")?;
    let config = tsuguard_agent::config::user_config();
    let (opts, threshold) = audit::default_options(&config);
    let roots = if a.roots.is_empty() {
        opts.roots
    } else {
        a.roots
    };
    let (mut items, total) = hygiene::build_dirs(&roots, threshold);
    let mut errors = Vec::new();
    if let Some(host) = tsuguard_agent::probe::WindowsHost::detect() {
        items.extend(hygiene::vhdx(&host, &mut errors));
    }
    if a.json {
        println!(
            "{:#}",
            serde_json::json!({ "items": items, "build_total_bytes": total, "errors": errors })
        );
    } else {
        let refs: Vec<&AuditItem> = items.iter().collect();
        print_items(
            &format!(
                "S9 vệ sinh dev - thư mục build tổng ít nhất {} (ngưỡng {} mỗi thư mục):",
                hygiene::gib(total),
                hygiene::gib(threshold)
            ),
            &refs,
        );
        println!("  {}", hygiene::CLEANUP_OWNER);
        for e in &errors {
            println!("⚠️  {e}");
        }
    }
    Ok(exit_for(
        items
            .iter()
            .filter(|i| i.severity >= Severity::High)
            .count(),
        items.len(),
    ))
}
