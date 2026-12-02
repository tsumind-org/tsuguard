//! S3 - dòng lệnh shell tương tác (PLAN mục 3): `tsuguard shell init bash|zsh|pwsh` in đoạn tích hợp,
//! `tsuguard hook shell` nhận **một dòng lệnh trên stdin** (không qua argv: argv lộ trong danh sách tiến trình).
//!
//! Có secret (hành động hiệu lực khác `off` ở cổng `shell`) ⇒ cảnh báo trên stderr + mã 1 để shell giữ dòng đó khỏi
//! lịch sử. Không chặn được lệnh (đã gõ xong, secret đã nằm trong tiến trình). Không ghi, không lưu dòng lệnh. Lỗi nội
//! bộ / hết giờ ⇒ mã 0 (không làm phiền shell).

use std::io::Read;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use tsuguard_core::policy::{Action, Gate};

use crate::gate::{self, Decision};
use crate::scan::safe;

/// Một dòng lệnh dài hơn chỉ quét phần đầu.
const MAX_LINE: u64 = 256 << 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shell {
    Bash,
    Zsh,
    Pwsh,
}

impl Shell {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "bash" => Some(Self::Bash),
            "zsh" => Some(Self::Zsh),
            "pwsh" | "powershell" => Some(Self::Pwsh),
            _ => None,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Bash => "bash",
            Self::Zsh => "zsh",
            Self::Pwsh => "pwsh",
        }
    }

    fn template(self) -> &'static str {
        match self {
            Self::Bash => include_str!("shell/tsuguard.bash"),
            Self::Zsh => include_str!("shell/tsuguard.zsh"),
            Self::Pwsh => include_str!("shell/tsuguard.ps1"),
        }
    }

    /// Trích dẫn đường dẫn theo cú pháp của shell (chuỗi nguyên văn, không mở rộng biến).
    pub fn quote(self, s: &str) -> String {
        match self {
            Self::Bash | Self::Zsh => format!("'{}'", s.replace('\'', "'\\''")),
            Self::Pwsh => format!("'{}'", s.replace('\'', "''")),
        }
    }
}

/// Đoạn tích hợp cho `shell`, gọi tsuguard tại `bin`.
pub fn script(shell: Shell, bin: &str) -> String {
    shell
        .template()
        .replace("@TSUGUARD@", &shell.quote(bin))
        .replace("#@PUBLISH@\n", crate::publish::shell_wrappers(shell))
}

pub fn self_exe() -> Result<String, String> {
    let exe = std::env::current_exe()
        .map_err(|e| format!("không xác định được đường dẫn tsuguard: {e}"))?;
    Ok(std::fs::canonicalize(&exe)
        .unwrap_or(exe)
        .display()
        .to_string())
}

/// `tsuguard shell init <bash|zsh|pwsh> [--bin ĐƯỜNG_DẪN]`.
pub fn run(args: &[String]) -> Result<ExitCode, String> {
    const USAGE: &str = "cách dùng: tsuguard shell init bash|zsh|pwsh [--bin ĐƯỜNG_DẪN]";
    let (Some("init"), Some(name)) = (args.first().map(String::as_str), args.get(1)) else {
        return Err(USAGE.into());
    };
    let shell = Shell::parse(name).ok_or(USAGE)?;
    let bin = match args.get(2).map(String::as_str) {
        Some("--bin") => args.get(3).cloned().ok_or(USAGE)?,
        Some(_) => return Err(USAGE.into()),
        None => self_exe()?,
    };
    print!("{}", script(shell, &bin));
    Ok(ExitCode::SUCCESS)
}

/// Hook shell có thời hạn ngắn hơn hook Git (đứng trước mỗi dòng lệnh): `TSUGUARD_SHELL_TIMEOUT` giây, mặc định 3.
fn timeout() -> Duration {
    let secs = std::env::var("TSUGUARD_SHELL_TIMEOUT")
        .ok()
        .and_then(|v| v.trim().parse::<u64>().ok())
        .filter(|v| *v > 0)
        .unwrap_or(3);
    Duration::from_secs(secs)
}

/// `tsuguard hook shell [--shell bash|zsh|pwsh]` - dòng lệnh trên stdin.
pub fn run_hook(_args: &[String]) -> ExitCode {
    let mut raw = Vec::new();
    if std::io::stdin()
        .take(MAX_LINE)
        .read_to_end(&mut raw)
        .is_err()
    {
        return ExitCode::SUCCESS;
    }
    let line = String::from_utf8_lossy(&raw).into_owned();
    drop(raw);
    if line.trim().is_empty() {
        return ExitCode::SUCCESS;
    }
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    match gate::with_timeout(timeout(), move || evaluate(&line, &cwd)) {
        Some(Ok(d)) if !d.items.is_empty() => {
            eprint!("{}", message(&d));
            ExitCode::from(1)
        }
        Some(Err(e)) => {
            eprintln!(
                "tsuguard: lỗi nội bộ, không kiểm được dòng lệnh ({})",
                safe(&e)
            );
            ExitCode::SUCCESS
        }
        _ => ExitCode::SUCCESS,
    }
}

pub fn evaluate(line: &str, cwd: &std::path::Path) -> Result<Decision, String> {
    let (scanner, policy) = gate::scanner_for(cwd, false)?;
    let mut findings = scanner.scan_bytes("<dòng lệnh>", line.as_bytes());
    findings.retain(|f| !scanner.config.is_allowed(f));
    // Cổng shell không chặn: `TSUGUARD_ALLOW` không có tác dụng, và không ghi nhật ký vượt.
    Ok(gate::decide(
        findings,
        Vec::new(),
        Gate::Shell,
        &policy,
        &Default::default(),
    ))
}

pub fn message(d: &Decision) -> String {
    use std::fmt::Write;
    let mut out = format!(
        "⚠️  Tsu Guard: dòng lệnh vừa gõ có {} secret - KHÔNG ghi vào lịch sử shell.\n",
        d.items.len()
    );
    for i in &d.items {
        let f = &i.finding;
        let masked = f
            .masked
            .as_ref()
            .map(|m| format!("  {m}"))
            .unwrap_or_default();
        let tag = if i.action == Action::Block {
            "nghiêm"
        } else {
            "cảnh báo"
        };
        let _ = writeln!(
            out,
            "   {tag} [{}] {} - {}{masked}  vân tay {}",
            f.severity.label_vi(),
            f.rule,
            safe(&f.description),
            f.fingerprint
        );
    }
    out.push_str(
        "   Secret vẫn đã nằm trong tiến trình/terminal: nếu là thật, xoay khoá. Lần sau nạp từ tệp đã gitignore\n   (`set -a; . ./.env; set +a`) thay vì gõ giá trị. Dương tính giả: [[allow]] trong ~/.config/tsuguard/config.toml.\n",
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoting_and_templates() {
        assert_eq!(Shell::Bash.quote("/a b/it's"), r"'/a b/it'\''s'");
        assert_eq!(Shell::Pwsh.quote(r"C:\a'b\t.exe"), r"'C:\a''b\t.exe'");
        for sh in [Shell::Bash, Shell::Zsh, Shell::Pwsh] {
            let s = script(sh, "/opt/tsu guard/tsuguard");
            assert!(
                !s.contains("@TSUGUARD@") && !s.contains("#@PUBLISH@"),
                "{s}"
            );
            assert!(s.contains("hook shell --shell"), "{}", sh.key());
            assert!(s.contains("hook publish --"), "{}", sh.key());
        }
        assert_eq!(Shell::parse("powershell"), Some(Shell::Pwsh));
        assert_eq!(Shell::parse("fish"), None);
    }
}
