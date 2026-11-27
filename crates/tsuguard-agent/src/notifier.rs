//! Thông báo ra màn hình (ADR-0003).
//!
//! 1. Toast Windows qua MỘT `powershell.exe` thường trực: dữ liệu đã che đi qua stdin (JSON mỗi dòng), argv chỉ chứa mã.
//!    Chờ `READY` khi khởi động, chờ `OK`/`ERR` mỗi thông báo - đều có thời hạn; chết/treo ⇒ giết và dựng lại.
//! 2. Không có toast: `notify-send` với câu **chung chung** (argv đọc được qua `/proc` ⇒ không tên tệp, không loại secret).
//! 3. Không kênh nào tới được ⇒ trả `Channel::None`; daemon ghi vào lịch sử - không bao giờ im lặng bỏ.

use crate::alert::Alert;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::{Duration, Instant};

const TOAST_SCRIPT: &str = include_str!("toast.ps1");
const READY_TIMEOUT: Duration = Duration::from_secs(15);
const SHOW_TIMEOUT: Duration = Duration::from_secs(5);
const NOTIFY_SEND_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    Toast,
    NotifySend,
    None,
}

impl Channel {
    pub fn as_str(self) -> &'static str {
        match self {
            Channel::Toast => "toast",
            Channel::NotifySend => "notify-send",
            Channel::None => "history",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Delivery {
    pub channel: Channel,
    /// Từ lúc gọi tới khi kênh xác nhận đã hiện (gồm cả khởi động powershell nếu phải dựng lại).
    pub latency: Duration,
    /// Lỗi của các kênh đã thử (không chứa dữ liệu thông báo).
    pub errors: Vec<String>,
}

struct ToastProcess {
    child: Child,
    stdin: ChildStdin,
    lines: Receiver<String>,
}

impl ToastProcess {
    fn spawn(exe: &Path) -> Result<Self, String> {
        let mut command = crate::powershell::command(exe, TOAST_SCRIPT);
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut child = command
            .spawn()
            .map_err(|e| format!("không chạy được PowerShell: {e}"))?;
        let stdin = child.stdin.take().ok_or("không có stdin")?;
        let stdout = child.stdout.take().ok_or("không có stdout")?;
        let (tx, lines) = channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let Ok(line) = line else { break };
                if tx.send(line.trim().to_owned()).is_err() {
                    break;
                }
            }
        });
        let mut process = Self {
            child,
            stdin,
            lines,
        };
        match process.wait_line(READY_TIMEOUT) {
            Ok(line) if line == "READY" => Ok(process),
            Ok(other) => {
                process.kill();
                Err(format!("PowerShell khởi động sai: {}", first_word(&other)))
            }
            Err(e) => {
                process.kill();
                Err(e)
            }
        }
    }

    fn wait_line(&self, timeout: Duration) -> Result<String, String> {
        match self.lines.recv_timeout(timeout) {
            Ok(line) => Ok(line),
            Err(RecvTimeoutError::Timeout) => Err(format!(
                "PowerShell không trả lời sau {} giây",
                timeout.as_secs()
            )),
            Err(RecvTimeoutError::Disconnected) => Err("PowerShell đã thoát".into()),
        }
    }

    fn show(&mut self, payload: &str) -> Result<(), String> {
        // Bỏ dòng cũ còn sót (vd. trả lời trễ của lần trước đã quá hạn).
        while self.lines.try_recv().is_ok() {}
        writeln!(self.stdin, "{payload}")
            .and_then(|()| self.stdin.flush())
            .map_err(|e| format!("ghi vào PowerShell lỗi: {}", e.kind()))?;
        let line = self.wait_line(SHOW_TIMEOUT)?;
        if line.starts_with("OK") {
            Ok(())
        } else {
            // `ERR <tên kiểu>`: script không bao giờ in thông điệp lỗi.
            Err(format!(
                "toast lỗi: {}",
                first_word(line.trim_start_matches("ERR "))
            ))
        }
    }

    fn kill(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }

    fn pid(&self) -> u32 {
        self.child.id()
    }
}

impl Drop for ToastProcess {
    fn drop(&mut self) {
        self.kill();
    }
}

fn first_word(text: &str) -> String {
    text.split_whitespace()
        .next()
        .unwrap_or("")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '.')
        .take(80)
        .collect()
}

pub struct Notifier {
    powershell: Option<PathBuf>,
    notify_send: Option<PathBuf>,
    toast: Option<ToastProcess>,
    /// Số lần phải dựng lại PowerShell (đo hồi phục).
    pub restarts: usize,
}

impl Notifier {
    pub fn new(powershell: Option<PathBuf>, notify_send: Option<PathBuf>) -> Self {
        Self {
            powershell,
            notify_send,
            toast: None,
            restarts: 0,
        }
    }

    /// Kênh mặc định của máy này.
    pub fn detect() -> Self {
        Self::new(crate::powershell::locate(), find_in_path("notify-send"))
    }

    /// Khởi động sẵn PowerShell để thông báo đầu tiên không chờ ~0,7 s.
    pub fn warm_up(&mut self) -> Result<(), String> {
        self.ensure_toast().map(|_| ())
    }

    /// PID tiến trình PowerShell (phía Linux) đang giữ - cho test hồi phục.
    pub fn toast_pid(&self) -> Option<u32> {
        self.toast.as_ref().map(ToastProcess::pid)
    }

    fn ensure_toast(&mut self) -> Result<&mut ToastProcess, String> {
        let alive = self
            .toast
            .as_mut()
            .is_some_and(|t| matches!(t.child.try_wait(), Ok(None)));
        if !alive {
            let had = self.toast.take().is_some();
            let exe = self
                .powershell
                .as_ref()
                .ok_or("không có PowerShell Windows")?;
            let process = ToastProcess::spawn(exe)?;
            if had {
                self.restarts += 1;
            }
            self.toast = Some(process);
        }
        self.toast
            .as_mut()
            .ok_or_else(|| "không giữ được PowerShell".to_owned())
    }

    pub fn send(&mut self, id: &str, alert: &Alert) -> Delivery {
        let started = Instant::now();
        let mut errors = Vec::new();
        if self.powershell.is_some() {
            let payload = serde_json::json!({
                "id": id,
                "title": alert.title,
                "body": alert.body,
                "source": alert.location,
            })
            .to_string();
            // Hai lượt: lượt sau với tiến trình mới nếu tiến trình cũ chết/treo.
            for _ in 0..2 {
                let result = self.ensure_toast().and_then(|t| t.show(&payload));
                match result {
                    Ok(()) => {
                        return Delivery {
                            channel: Channel::Toast,
                            latency: started.elapsed(),
                            errors,
                        };
                    }
                    Err(e) => {
                        errors.push(e);
                        if let Some(mut dead) = self.toast.take() {
                            dead.kill();
                            self.restarts += 1;
                        }
                    }
                }
            }
        }
        if let Some(exe) = &self.notify_send {
            let mut command = Command::new(exe);
            // Chỉ câu chung chung trong argv (ADR-0003).
            command.args([
                "--app-name=Tsu Guard",
                "Tsu Guard: có cảnh báo mới",
                "Chạy `tsuguard agent alerts` để xem chi tiết.",
            ]);
            match crate::exec::run(command, None, NOTIFY_SEND_TIMEOUT) {
                Ok(out) if out.success => {
                    return Delivery {
                        channel: Channel::NotifySend,
                        latency: started.elapsed(),
                        errors,
                    };
                }
                Ok(_) => errors.push("notify-send trả lỗi".into()),
                Err(e) => errors.push(format!("notify-send: {}", e.kind())),
            }
        }
        if self.powershell.is_none() && self.notify_send.is_none() {
            errors.push("không có kênh thông báo nào (không PowerShell, không notify-send)".into());
        }
        Delivery {
            channel: Channel::None,
            latency: started.elapsed(),
            errors,
        }
    }
}

fn find_in_path(name: &str) -> Option<PathBuf> {
    std::env::var_os("PATH").and_then(|paths| {
        std::env::split_paths(&paths)
            .map(|dir| dir.join(name))
            .find(|p| p.is_file())
    })
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn script(dir: &Path, name: &str, body: &str) -> std::io::Result<PathBuf> {
        std::fs::create_dir_all(dir)?;
        let path = dir.join(name);
        std::fs::write(&path, format!("#!/bin/sh\n{body}\n"))?;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700))?;
        Ok(path)
    }

    fn alert() -> Alert {
        Alert::system("k", "tiêu đề <toast>", "nội dung $(x) `y`")
    }

    fn temp(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("tsuguard-notify-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    /// PowerShell giả: in READY, trả OK cho mỗi dòng; ghi lại dòng nhận được để kiểm dữ liệu chỉ đi qua stdin.
    const FAKE_TOAST: &str =
        "echo READY; while read line; do printf '%s\\n' \"$line\" >> \"$0.log\"; echo 'OK 1'; done";

    #[test]
    fn recovers_after_powershell_dies() -> Result<(), String> {
        let dir = temp("recover");
        let ps = script(&dir, "fake-ps", FAKE_TOAST).map_err(|e| e.to_string())?;
        let mut notifier = Notifier::new(Some(ps.clone()), None);
        notifier.warm_up()?;
        let first = notifier.send("1", &alert());
        assert_eq!(first.channel, Channel::Toast);
        let pid = notifier.toast_pid().ok_or("không có pid")?;
        // Giết tiến trình từ bên ngoài (giả lập powershell chết/bị diệt).
        let killed = Command::new("kill")
            .args(["-9", &pid.to_string()])
            .status()
            .map_err(|e| e.to_string())?;
        assert!(killed.success());
        std::thread::sleep(Duration::from_millis(100));
        let second = notifier.send("2", &alert());
        assert_eq!(second.channel, Channel::Toast, "{:?}", second.errors);
        assert_ne!(notifier.toast_pid(), Some(pid));
        assert_eq!(notifier.restarts, 1);
        let log =
            std::fs::read_to_string(format!("{}.log", ps.display())).map_err(|e| e.to_string())?;
        assert_eq!(log.lines().count(), 2);
        assert!(log.contains("tiêu đề <toast>"));
        Ok(())
    }

    #[test]
    fn hung_powershell_times_out_then_falls_back() -> Result<(), String> {
        let dir = temp("hang");
        // READY rồi không bao giờ trả lời.
        let ps = script(&dir, "fake-ps", "echo READY; sleep 600").map_err(|e| e.to_string())?;
        let ns = script(&dir, "notify-send", "printf '%s\\n' \"$@\" > \"$0.args\"")
            .map_err(|e| e.to_string())?;
        let mut notifier = Notifier::new(Some(ps), Some(ns.clone()));
        let started = Instant::now();
        let delivery = notifier.send("1", &alert());
        assert_eq!(delivery.channel, Channel::NotifySend);
        assert!(started.elapsed() < SHOW_TIMEOUT * 3);
        // argv của notify-send không mang nội dung cảnh báo.
        let args =
            std::fs::read_to_string(format!("{}.args", ns.display())).map_err(|e| e.to_string())?;
        assert!(!args.contains("tiêu đề") && !args.contains("nội dung"));
        Ok(())
    }

    #[test]
    fn no_channel_reports_none() {
        let mut notifier = Notifier::new(None, None);
        let delivery = notifier.send("1", &alert());
        assert_eq!(delivery.channel, Channel::None);
        assert!(!delivery.errors.is_empty());
    }

    /// Đo thật trên máy có PowerShell Windows (hiện toast thật): `cargo test -p tsuguard-agent -- --ignored real_toast`.
    #[test]
    #[ignore = "hiện toast thật trên màn hình Windows"]
    fn real_toast_latency_and_recovery() -> Result<(), String> {
        let ps = crate::powershell::locate().ok_or("không có PowerShell")?;
        let mut notifier = Notifier::new(Some(ps), None);
        let cold = notifier.send(
            "p3-cold",
            &Alert::system(
                "p3",
                "Tsu Guard (P3 thử nghiệm)",
                "Lạnh: khởi động PowerShell",
            ),
        );
        assert_eq!(cold.channel, Channel::Toast, "{:?}", cold.errors);
        let warm = notifier.send(
            "p3-warm",
            &Alert::system(
                "p3",
                "Tsu Guard (P3 thử nghiệm)",
                "Ấm: tiến trình thường trực",
            ),
        );
        let pid = notifier.toast_pid().ok_or("không có pid")?;
        Command::new("kill")
            .args(["-9", &pid.to_string()])
            .status()
            .map_err(|e| e.to_string())?;
        std::thread::sleep(Duration::from_millis(200));
        let recovered = notifier.send(
            "p3-rec",
            &Alert::system(
                "p3",
                "Tsu Guard (P3 thử nghiệm)",
                "Sau khi PowerShell bị giết",
            ),
        );
        println!(
            "ĐO P3: lạnh {} ms, ấm {} ms, hồi phục {} ms ({:?}), restarts {}",
            cold.latency.as_millis(),
            warm.latency.as_millis(),
            recovered.latency.as_millis(),
            recovered.channel,
            notifier.restarts
        );
        assert!(cold.latency < Duration::from_secs(2));
        assert!(warm.latency < Duration::from_secs(2));
        assert_eq!(recovered.channel, Channel::Toast);
        assert!(recovered.latency < Duration::from_secs(2));
        Ok(())
    }
}
