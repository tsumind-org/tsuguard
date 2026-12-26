//! `tsuguard daemon` (chạy daemon P3) và `tsuguard agent ...` (hỏi daemon qua IPC, thử thông báo).

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;
use tsuguard_agent::alert::Alert;
use tsuguard_agent::ipc::{self, Request};
use tsuguard_agent::notifier::Notifier;
use tsuguard_agent::{daemon, keystore, paths};

const DEFAULT_POSTURE_MINUTES: u64 = 30;

pub fn run_daemon(args: &[String]) -> Result<ExitCode, String> {
    let mut posture = Some(Duration::from_secs(DEFAULT_POSTURE_MINUTES * 60));
    let mut audit = Some(Duration::from_secs(7 * 24 * 3600));
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--print-unit" => {
                let exe = std::env::current_exe().map_err(|e| e.to_string())?;
                print!("{}", daemon::unit(&exe));
                return Ok(ExitCode::SUCCESS);
            }
            "--no-posture" => posture = None,
            "--no-audit" => audit = None,
            "--posture-minutes" => {
                let minutes: u64 = it
                    .next()
                    .and_then(|v| v.parse().ok())
                    .filter(|m| *m >= 1)
                    .ok_or("--posture-minutes cần số phút ≥ 1")?;
                posture = Some(Duration::from_secs(minutes * 60));
            }
            other => return Err(format!("tham số không hợp lệ: {other}")),
        }
    }
    let config = tsuguard_agent::config::user_config();
    let roots: Vec<PathBuf> = config
        .project_roots
        .iter()
        .map(|r| paths::expand_home(r))
        .collect();
    if roots.is_empty() {
        eprintln!(
            "⚠️  Chưa khai báo thư mục dự án (project_roots trong {}) - S4 theo dõi tệp không chạy.",
            paths::config_dir().join("config.toml").display()
        );
    }
    let auth = keystore::open_default()?;
    let data = paths::data_dir();
    let options = daemon::Options {
        roots,
        posture_every: posture,
        audit_every: audit,
        socket: ipc::socket_path(),
        store: data.join("agent.sqlite"),
        history: data.join("history.jsonl"),
        fingerprint_key: data.join("fingerprint.key"),
        auth,
        notifier: Notifier::detect(),
        stop: Arc::new(AtomicBool::new(false)),
        consent: tsuguard_agent::consent::default_path(),
        clipboard: tsuguard_agent::clipboard::detect(),
    };
    eprintln!(
        "Tsu Guard daemon đang chạy (IPC {}).",
        options.socket.display()
    );
    daemon::run(options)?;
    Ok(ExitCode::SUCCESS)
}

pub fn run_agent(args: &[String]) -> Result<ExitCode, String> {
    let socket = ipc::socket_path();
    let ask = |request: Request| {
        ipc::request(&socket, &request).map_err(|e| {
            format!(
                "không kết nối được daemon ({}): {e}. Chạy `tsuguard daemon` hoặc `systemctl --user start tsuguard`.",
                socket.display()
            )
        })
    };
    match args.first().map(String::as_str) {
        Some("status") => {
            let status = ask(Request::Status)?;
            println!("{status:#}");
            Ok(ExitCode::SUCCESS)
        }
        Some("alerts") => {
            let mut limit = 20;
            let mut json = false;
            let mut it = args[1..].iter();
            while let Some(arg) = it.next() {
                match arg.as_str() {
                    "--json" => json = true,
                    "--limit" => {
                        limit = it
                            .next()
                            .and_then(|v| v.parse().ok())
                            .ok_or("--limit cần một số")?;
                    }
                    other => return Err(format!("tham số không hợp lệ: {other}")),
                }
            }
            let reply = ask(Request::Alerts { limit })?;
            if json {
                println!("{reply:#}");
                return Ok(ExitCode::SUCCESS);
            }
            let alerts = reply["alerts"].as_array().cloned().unwrap_or_default();
            if alerts.is_empty() {
                println!("Chưa có cảnh báo.");
            }
            for a in &alerts {
                println!(
                    "[{}] {} - {}\n      {} (báo qua: {}, {} lần)",
                    a["sensor"].as_str().unwrap_or(""),
                    a["title"].as_str().unwrap_or(""),
                    a["location"].as_str().unwrap_or(""),
                    a["body"].as_str().unwrap_or(""),
                    a["delivery"].as_str().unwrap_or("-"),
                    a["count"]
                );
            }
            Ok(ExitCode::SUCCESS)
        }
        // Cầu nối stdio cho khay Windows (ADR-0003 mục 7): khay chạy `wsl.exe ... tsuguard agent ipc-relay`.
        #[cfg(unix)]
        Some("ipc-relay") => {
            let stdin = std::io::stdin();
            ipc::relay(&ipc::socket_path(), stdin.lock(), std::io::stdout().lock())
                .map_err(|e| format!("ipc-relay: {e}"))?;
            Ok(ExitCode::SUCCESS)
        }
        Some("test-notify") => {
            let mut notifier = Notifier::detect();
            let alert = Alert::system(
                "test",
                "Tsu Guard: thông báo thử",
                "Nếu bạn thấy thông báo này, kênh thông báo hoạt động.",
            );
            let delivery = notifier.send("tsuguard-test", &alert);
            println!(
                "Kênh: {}; thời gian: {} ms",
                delivery.channel.as_str(),
                delivery.latency.as_millis()
            );
            for e in &delivery.errors {
                println!("  lỗi: {e}");
            }
            Ok(
                if delivery.channel == tsuguard_agent::notifier::Channel::None {
                    ExitCode::from(2)
                } else {
                    ExitCode::SUCCESS
                },
            )
        }
        Some(cmd @ ("gitignore" | "false-positive")) => {
            let id: i64 = args
                .get(1)
                .and_then(|v| v.parse().ok())
                .ok_or("cần số `id` của cảnh báo (xem `tsuguard agent alerts --json`)")?;
            let request = if cmd == "gitignore" {
                Request::AddGitignore { id }
            } else {
                Request::MarkFalsePositive { id }
            };
            let reply = ask(request)?;
            if let Some(error) = reply["error"].as_str() {
                return Err(error.to_owned());
            }
            let result = &reply["result"];
            println!(
                "{} {} → {}",
                if result["outcome"] == "added" { "✅ Đã thêm" } else { "ℹ️  Đã có sẵn" },
                result["relative"].as_str().unwrap_or(""),
                result["file"].as_str().unwrap_or("")
            );
            if let Some(warning) = result["warning"].as_str() {
                println!("⚠️  {warning}");
            }
            Ok(ExitCode::SUCCESS)
        }
        // Chỉ xem và TẮT; bật cảm biến xâm phạm riêng tư phải qua màn hình đồng ý của khay (ADR-0009).
        Some("consent") => match (args.get(1).map(String::as_str), args.get(2).map(String::as_str)) {
            (None, _) => {
                let reply = ask(Request::Consent)?;
                let c = &reply["clipboard"];
                println!(
                    "S6 clipboard: {} (văn bản quyền riêng tư hiện hành v{}{})",
                    if c["active"] == true { "BẬT" } else { "tắt" },
                    reply["privacy_version"],
                    if c["available"] == false { "; máy không đọc được clipboard" } else { "" }
                );
                println!("Bật: mở khay Tsu Guard → Quyền riêng tư. Tắt: tsuguard agent consent revoke clipboard");
                Ok(ExitCode::SUCCESS)
            }
            (Some("revoke"), Some(sensor)) => {
                let reply = ask(Request::SetConsent {
                    sensor: sensor.to_owned(),
                    granted: false,
                    privacy_version: None,
                })?;
                if let Some(error) = reply["error"].as_str() {
                    return Err(error.to_owned());
                }
                println!("Đã tắt {sensor}.");
                Ok(ExitCode::SUCCESS)
            }
            _ => Err("cách dùng: tsuguard agent consent [revoke clipboard]".into()),
        },
        _ => Err(
            "cách dùng: tsuguard agent status | alerts [--limit N] [--json] | test-notify | gitignore ID | false-positive ID | consent [revoke clipboard]"
                .into(),
        ),
    }
}
