//! `tsuguard` - CLI của Tsu Guard. Lệnh: `scan`, `posture`, `history`. Chỉ đọc máy; chỉ ghi dữ liệu của chính nó.

mod agent_cmd;
mod agent_feed;
mod audit_cmd;
mod claude;
mod claude_input;
mod export;
mod gate;
mod gate_status;
mod hook;
mod install;
mod policy_cmd;
mod publish;
mod publish_cmd;
mod report;
mod scan;
mod shell;
mod update_cmd;
mod wsl;

use std::path::PathBuf;
use std::process::ExitCode;
use tsuguard_agent::paths;
use tsuguard_core::history::{self, Integrity};

const USAGE: &str = "\
Tsu Guard - phát hiện mã độc đã biết + secret sắp rời máy (chạy cục bộ, không gửi dữ liệu đi).

Cách dùng:
  tsuguard scan [ĐƯỜNG_DẪN] [--json] [--min-severity MỨC] [--config TỆP]
                                            Quét thư mục/tệp tìm secret (mặc định: thư mục hiện tại)
  tsuguard scan --staged                    Quét dòng thêm mới trong vùng staged (trước commit)
  tsuguard scan --history [--all]           Quét dòng thêm mới trong lịch sử git (HEAD hoặc mọi ref)
  tsuguard posture [--json] [--no-record] [--accept-baseline]
                                           Quét tư thế máy (Windows/WSL, chỉ đọc) và ghi lịch sử; task/autorun mới so
                                           với mốc được báo tới khi chấp nhận (--accept-baseline). IOC bổ sung:
                                           <cấu hình>/ioc/*.toml
  tsuguard audit [--no-history] [--no-write] [--root DIR]... [--json]
                                           S7 kiểm định kỳ + S9 (chỉ đọc): lịch sử git mọi repo, quyền tệp bí mật,
                                           khoá ký ngoài kho an toàn, dump CSDL, .gitignore ⇒ báo cáo Markdown
                                           <dữ liệu>/reports/audit-NGÀY.md. Thoát 1 = có mục cao/nghiêm trọng, 3 = mục thấp hơn
  tsuguard hygiene [--root DIR]... [--json] S9: thư mục build vượt ngưỡng, VHDX WSL chưa sparse - chỉ báo + gợi ý lệnh
  tsuguard daemon [--no-posture] [--no-audit] [--posture-minutes N] [--print-unit]
                                            Chạy daemon: S4 theo dõi tệp + S8 định kỳ + thông báo (systemd --user)
  tsuguard agent status | alerts [--limit N] [--json] | test-notify
  tsuguard agent gitignore ID | false-positive ID   Xử lý cảnh báo S4 qua daemon (ghi nhật ký kiểm toán)
                                            Hỏi daemon đang chạy; thử kênh thông báo
  tsuguard agent ipc-relay                  Cầu nối stdin/stdout ⇄ socket daemon cho khay Windows (qua wsl.exe)
  tsuguard history [--all] [--verify]       Xem lịch sử phát hiện; --verify chỉ kiểm chuỗi băm (0 nguyên vẹn, 2 bị sửa)
  tsuguard history rekey --confirm-lost-key [--reason LÝ_DO]
                                            Thay khoá HMAC khi khoá DPAPI cũ mất hẳn (cài lại Windows), ADR-0008 mục 6
  tsuguard export --out TỆP.tsubak [--no-encrypt] [--overwrite] [--json]
                                            Xuất lịch sử, cảnh báo, cấu hình ra một tệp .tsubak (ADR-0015), mặc định mã
                                            hoá; mật khẩu (>= 10 ký tự) đọc từ stdin. Không gồm khoá, mốc neo
  tsuguard policy explain [--remote URL] [ĐƯỜNG_DẪN]
                                            Chính sách chặn/cảnh báo hiệu lực + vì sao (ADR-0007)
  tsuguard hook git [pre-commit | pre-push <remote> <url>]
                                            Cổng Git (Git gọi qua [hook \"tsuguard\"]); chặn ⇒ mã 1, lỗi nội bộ ⇒ cho qua
  tsuguard hook claude                      Hook Claude Code (JSON trên stdin); chặn ⇒ mã 2
  tsuguard hook shell [--shell SHELL]       S3: một dòng lệnh trên stdin; có secret ⇒ cảnh báo + mã 1 (giữ khỏi lịch sử)
  tsuguard hook publish -- LỆNH ĐỐI_SỐ...   S5: quét nội dung sắp phát hành (npm/cargo publish, docker push,
                                            gh release upload|create); chặn ⇒ mã 1
  tsuguard shell init bash|zsh|pwsh [--bin ĐƯỜNG_DẪN]
                                            In đoạn tích hợp shell (S3 + S5) để nạp từ ~/.bashrc, ~/.zshrc, $PROFILE
  tsuguard install|uninstall [--git] [--claude] [--daemon] [--shell bash|zsh|pwsh] [--rc TỆP] [--dry-run] [--git-bin GIT]
                                            Cài/gỡ cổng (sao lưu + sha256; gỡ khôi phục đúng từng byte).
                                            Không cờ = --git --claude (gỡ không cờ: gỡ cả daemon/shell đang cài);
                                            --daemon = unit systemd --user (Linux/WSL); shell (S3, đọc mọi dòng lệnh)
                                            chỉ khi chọn rõ --shell
  tsuguard install --status [--json]        Mục đang cài theo nhật ký cài đặt
  tsuguard wsl install [--distro TÊN]... [--all] | uninstall [--distro TÊN]... | sync | status
                                            (Windows, ADR-0011) Đặt bản Linux đi kèm gói vào ~/.local/bin của bản WSL
                                            (kiểm sha256 trong WSL) + cài cổng Git, hook Claude, daemon bên trong
  tsuguard update status [--json]           Cổng phiên bản theo bản kê đã đệm (không mạng); 1 = cần cập nhật
  tsuguard update check [--json]            E1 (ADR-0013): một GET bản kê có chữ ký tới tsumind.com, chỉ gửi X-Tsu-App
  tsuguard update install [--download-only] E2 (Windows): tải gói đã ký từ GitHub Releases, kiểm chữ ký + SHA-256 +
                                            chống hạ cấp rồi mở bộ cài. Đường mạng DUY NHẤT của Tsu Guard
  tsuguard --version

MỨC: info | low (mặc định) | medium | high | critical. Đầu ra không bao giờ chứa giá trị secret (chỉ bản che + vân tay).
Mã thoát: 0 sạch | 1 có phát hiện | 2 lỗi hoặc lịch sử bị sửa | 4 bản này đã cũ, phải cập nhật (ADR-0013).
Dữ liệu: $TSUGUARD_HOME (mặc định ~/.local/share/tsumind/tsuguard, Windows %LOCALAPPDATA%\\TsuMIND\\TsuGuard\\Data): history.jsonl, fingerprint.key.
Cấu hình: ~/.config/tsumind/tsuguard/config.toml (Windows %APPDATA%\\TsuMIND\\TsuGuard) + .tsuguard.toml, .gitleaksignore ở gốc repo.";

fn history_path() -> PathBuf {
    paths::data_dir().join("history.jsonl")
}

fn now() -> i64 {
    jiff::Timestamp::now().as_second()
}

fn posture(args: &[String]) -> Result<ExitCode, String> {
    let json = args.iter().any(|a| a == "--json");
    let record = !args.iter().any(|a| a == "--no-record");
    let accept = args.iter().any(|a| a == "--accept-baseline");
    if let Some(bad) = args
        .iter()
        .find(|a| !matches!(a.as_str(), "--json" | "--no-record" | "--accept-baseline"))
    {
        return Err(format!("posture: đối số lạ {bad}"));
    }
    use tsuguard_agent::sensor8::{BaselineMode, BaselineState};
    let mode = match (accept, record) {
        (true, _) => BaselineMode::Accept,
        (false, true) => BaselineMode::CompareOrCreate,
        (false, false) => BaselineMode::CompareOnly,
    };
    let tsuguard_agent::sensor8::PostureRun {
        sets,
        findings,
        probe_errors,
        baseline,
        ..
    } = tsuguard_agent::sensor8::run(mode)?;
    let mut user_config = tsuguard_core::config::Config::default();
    let roots = user_config
        .merge_file(&paths::config_dir().join("config.toml"))
        .map(|()| user_config.project_roots)
        .unwrap_or_default();
    let gate = gate_status::status(&roots);
    let mut key_error = None;
    let mut key_backend = None;
    let delta = if record {
        match tsuguard_agent::keystore::open_default() {
            Ok(store) => {
                key_backend = Some(store.backend);
                Some(
                    history::record_scan(
                        &history_path(),
                        &findings,
                        &probe_errors,
                        now(),
                        &store.auth(),
                    )
                    .map_err(|e| e.to_string())?,
                )
            }
            // Không mở được khoá ⇒ KHÔNG ghi (ghi không MAC sẽ làm hỏng chuỗi); vẫn báo kết quả quét.
            Err(e) => {
                key_error = Some(e);
                None
            }
        }
    } else {
        None
    };
    if json {
        let baseline = match baseline {
            BaselineState::Skipped => "skipped",
            BaselineState::Created => "created",
            BaselineState::Compared => "compared",
            BaselineState::Accepted => "accepted",
        };
        let value = serde_json::json!({ "findings": findings, "probe_errors": probe_errors, "git_gate": gate, "baseline": baseline });
        println!("{value:#}");
    } else {
        report::print_posture(
            &sets,
            &findings,
            &probe_errors,
            delta.as_ref(),
            &history_path(),
        );
        match baseline {
            BaselineState::Created => println!(
                "Mốc task/autorun: vừa tạo lần đầu ({}). Từ lần sau, mục mới sẽ được báo.",
                tsuguard_agent::sensor8::baseline_path().display()
            ),
            BaselineState::Accepted => {
                println!("Mốc task/autorun: đã chấp nhận trạng thái hiện tại.")
            }
            BaselineState::Compared | BaselineState::Skipped => {}
        }
        gate_status::print(&gate);
        report::print_key_status(key_backend, key_error.as_deref(), delta.as_ref());
    }
    let broken = key_error.is_some()
        || matches!(
            delta.as_ref().and_then(|d| d.integrity_before.as_ref()),
            Some(Integrity::Broken { .. })
        );
    Ok(if broken {
        ExitCode::from(2)
    } else if findings.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

fn rekey_history(args: &[String]) -> Result<ExitCode, String> {
    if !args.iter().any(|a| a == "--confirm-lost-key") {
        return Err(
            "thay khoá cần --confirm-lost-key: chỉ dùng khi Windows đã cài lại/đổi tài khoản nên khoá DPAPI cũ mất hẳn. \
             Không có lý do đó mà khoá không mở được ⇒ coi là bị can thiệp, đừng thay khoá."
                .into(),
        );
    }
    let reason = args
        .iter()
        .position(|a| a == "--reason")
        .and_then(|i| args.get(i + 1))
        .map_or(
            "khoá DPAPI cũ không mở được (cài lại Windows/đổi tài khoản)",
            String::as_str,
        );
    let report = tsuguard_agent::keystore::rekey_lost(
        &paths::data_dir(),
        &paths::config_dir(),
        tsuguard_agent::powershell::locate(),
        std::env::var_os("TSUGUARD_HOME").is_none(),
        &history_path(),
        now(),
        reason,
    )?;
    println!(
        "🔑 Đã thay khoá lịch sử (lý do khoá cũ hỏng: {}).\n   {} mục cũ được ghim vào mục thay khoá; {} mốc neo khớp lúc thay.\n   Blob cũ giữ tại {} (không xoá).\n   Lịch sử cũ lưu chỉ-đọc tại {} (+ .label.txt).",
        report.dpapi_error,
        report.outcome.prior_entries,
        report.outcome.anchors_matched,
        report.old_blob.display(),
        report.outcome.archive.display()
    );
    for error in &report.outcome.anchor_errors {
        println!("⚠️  Không ghi được mốc neo {error}");
    }
    Ok(ExitCode::SUCCESS)
}

fn show_history(args: &[String]) -> Result<ExitCode, String> {
    if args.first().map(String::as_str) == Some("rekey") {
        return rekey_history(&args[1..]);
    }
    let path = history_path();
    let store = tsuguard_agent::keystore::open_default();
    let (entries, integrity) = match &store {
        Ok(store) => history::load_verified(&path, &store.auth()),
        Err(_) => history::load(&path),
    }
    .map_err(|e| e.to_string())?;
    let verify_only = args.iter().any(|a| a == "--verify");
    if !verify_only {
        let limit = if args.iter().any(|a| a == "--all") {
            usize::MAX
        } else {
            40
        };
        report::print_history(&entries, limit);
    }
    report::print_integrity(&integrity, &path);
    match &store {
        Ok(store) => {
            report::print_rekey(store.active_rekey(&entries));
            report::print_key_status(Some(store.backend), None, None);
        }
        Err(e) => {
            report::print_key_status(None, Some(e), None);
            return Ok(ExitCode::from(2));
        }
    }
    Ok(match integrity {
        Integrity::Broken { .. } => ExitCode::from(2),
        // --verify chỉ trả lời "chuỗi có nguyên vẹn không".
        Integrity::Ok { .. } if verify_only || history::open_findings(&entries).is_empty() => {
            ExitCode::SUCCESS
        }
        Integrity::Ok { .. } => ExitCode::from(1),
    })
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Phase DP-0003: chép một lần chỗ cũ ⇒ `TsuMIND\TsuGuard` / `tsumind/tsuguard` trước khi lệnh nào chạm thư mục.
    // Lỗi ⇒ tiến trình này dùng chỗ cũ, báo một dòng (không chặn cổng Git/hook).
    match tsuguard_agent::migrate::run_default() {
        Ok(r) => {
            for (from, to, _) in &r.copied {
                eprintln!(
                    "Tsu Guard: đã chép dữ liệu {} ⇒ {} (chỗ cũ giữ nguyên).",
                    from.display(),
                    to.display()
                );
            }
        }
        Err(e) => eprintln!("Tsu Guard: {e}"),
    }
    // ADR-0013 mục 2.4: bản cũ bị khoá ⇒ từ chối lệnh tương tác (mã 4); lớp bảo vệ, cập nhật, gỡ, xuất dữ liệu vẫn chạy.
    if let Some(command) = args.first()
        && let Some(code) = update_cmd::enforce(command, args.get(1).map(String::as_str))
    {
        return code;
    }
    let result = match args.first().map(String::as_str) {
        Some("scan") => scan::run(&args[1..]),
        Some("posture") => posture(&args[1..]),
        Some("audit") => audit_cmd::run_audit(&args[1..]),
        Some("hygiene") => audit_cmd::run_hygiene(&args[1..]),
        Some("history") => show_history(&args[1..]),
        Some("export") => export::run(&args[1..]),
        Some("policy") => policy_cmd::run(&args[1..]),
        Some("install") => install::run(&args[1..], false),
        Some("uninstall") => install::run(&args[1..], true),
        Some("daemon") => agent_cmd::run_daemon(&args[1..]),
        Some("agent") => agent_cmd::run_agent(&args[1..]),
        Some("shell") => shell::run(&args[1..]),
        Some("wsl") => wsl::run(&args[1..]),
        Some("update") => update_cmd::run(&args[1..]),
        Some("hook") => match args.get(1).map(String::as_str) {
            Some("git") => {
                update_cmd::hook_notice();
                Ok(hook::run_git(&args[2..]))
            }
            Some("claude") => Ok(claude::run()),
            Some("shell") => Ok(shell::run_hook(&args[2..])),
            Some("publish") => Ok(publish::run_hook(&args[2..])),
            _ => Err("cách dùng: tsuguard hook git|claude|shell|publish".into()),
        },
        Some("--version" | "-V") => {
            println!("tsuguard {}", env!("CARGO_PKG_VERSION"));
            Ok(ExitCode::SUCCESS)
        }
        Some("--help" | "-h" | "help") | None => {
            println!("{USAGE}");
            Ok(ExitCode::SUCCESS)
        }
        Some(other) => Err(format!("lệnh không hợp lệ: {other}\n\n{USAGE}")),
    };
    result.unwrap_or_else(|message| {
        eprintln!("tsuguard: {message}");
        ExitCode::from(2)
    })
}
