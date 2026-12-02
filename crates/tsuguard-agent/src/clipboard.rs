//! S6 - clipboard (PLAN mục 3, ADR-0009). **Tắt mặc định**; chỉ đọc khi `consent::Consents::clipboard_active`.
//!
//! - Mỗi `INTERVAL` đọc văn bản clipboard qua công cụ của hệ (Wayland `wl-paste`, X11 `xclip`; WSLg đồng bộ clipboard
//!   Windows sang Wayland). Bản Windows gốc (P4b) dùng API clipboard của Windows.
//! - Chỉ quét khi nội dung đổi (so băm trong bộ nhớ); nội dung không bao giờ ghi ra đĩa, không gửi đi. Phát hiện ⇒
//!   cảnh báo đã che, mỗi vân tay báo một lần mỗi phiên daemon.
//! - Ngữ cảnh chủ dự án (phiếu SEC1): sao chép token từ trang dịch vụ để dán vào dashboard là việc bình thường ⇒ cảnh
//!   báo là lời nhắc (đừng dán vào chat/AI, xoá lịch sử Win+V sau khi dán), không chặn gì.

use std::collections::HashSet;
use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::time::Duration;

use tsuguard_core::scan::Scanner;

use crate::alert::Alert;

pub const INTERVAL: Duration = Duration::from_secs(2);
/// Nội dung lớn hơn chỉ quét phần đầu.
const MAX_BYTES: u64 = 1 << 20;

/// Nguồn đọc clipboard (thay được trong test).
pub trait Source: Send {
    /// `Ok(None)` = clipboard trống hoặc không phải văn bản.
    fn read_text(&mut self) -> Result<Option<String>, String>;
    fn name(&self) -> &str;
}

/// Đọc qua lệnh ngoài (stdout = văn bản clipboard).
pub struct CommandSource {
    program: String,
    args: Vec<String>,
}

impl Source for CommandSource {
    fn read_text(&mut self) -> Result<Option<String>, String> {
        let mut child = Command::new(&self.program)
            .args(&self.args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("{}: {e}", self.program))?;
        let mut data = Vec::new();
        if let Some(out) = child.stdout.take() {
            let _ = out.take(MAX_BYTES).read_to_end(&mut data);
        }
        // Đọc đủ giới hạn thì không chờ phần còn lại.
        let _ = child.kill();
        let status = child.wait().map_err(|e| e.to_string())?;
        if data.is_empty() {
            // wl-paste trả mã ≠ 0 khi clipboard trống/không có kiểu văn bản: không phải lỗi.
            let _ = status;
            return Ok(None);
        }
        Ok(Some(String::from_utf8_lossy(&data).into_owned()))
    }

    fn name(&self) -> &str {
        &self.program
    }
}

fn on_path(program: &str) -> bool {
    std::env::var_os("PATH")
        .is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(program).is_file()))
}

/// Nguồn mặc định theo môi trường; `None` = không có cách đọc clipboard. `TSUGUARD_CLIPBOARD_CMD` (một chương trình,
/// stdout = văn bản) thay nguồn - để test không bao giờ đọc clipboard thật của máy.
pub fn detect() -> Option<Box<dyn Source>> {
    if let Some(program) = std::env::var_os("TSUGUARD_CLIPBOARD_CMD").filter(|p| !p.is_empty()) {
        return Some(Box::new(CommandSource {
            program: program.to_string_lossy().into_owned(),
            args: Vec::new(),
        }));
    }
    if std::env::var_os("WAYLAND_DISPLAY").is_some() && on_path("wl-paste") {
        return Some(Box::new(CommandSource {
            program: "wl-paste".into(),
            args: vec![
                "--no-newline".into(),
                "--type".into(),
                "text/plain;charset=utf-8".into(),
            ],
        }));
    }
    if std::env::var_os("DISPLAY").is_some() && on_path("xclip") {
        return Some(Box::new(CommandSource {
            program: "xclip".into(),
            args: vec!["-o".into(), "-selection".into(), "clipboard".into()],
        }));
    }
    None
}

/// Trạng thái giữa các lượt: băm nội dung lần trước (chỉ trong bộ nhớ) + vân tay đã báo.
#[derive(Default)]
pub struct ClipWatch {
    last: Option<String>,
    reported: HashSet<String>,
    pub reads: u64,
}

impl ClipWatch {
    /// Một lượt: đọc, nếu đổi thì quét. Trả cảnh báo mới.
    pub fn tick(
        &mut self,
        source: &mut dyn Source,
        scanner: &Scanner,
    ) -> Result<Vec<Alert>, String> {
        self.reads += 1;
        let Some(text) = source.read_text()? else {
            self.last = None;
            return Ok(Vec::new());
        };
        let digest = tsuguard_core::hash::sha256_hex(text.as_bytes());
        if self.last.as_deref() == Some(digest.as_str()) {
            return Ok(Vec::new());
        }
        self.last = Some(digest);
        let mut findings = scanner.scan_bytes("<clipboard>", text.as_bytes());
        drop(text);
        findings.retain(|f| {
            !scanner.config.is_allowed(f) && f.severity >= tsuguard_core::finding::Severity::Medium
        });
        Ok(findings
            .iter()
            .filter(|f| self.reported.insert(f.fingerprint.to_string()))
            .map(Alert::from_clipboard)
            .collect())
    }

    /// Bỏ trạng thái khi tắt (không giữ băm nội dung cũ).
    pub fn reset(&mut self) {
        self.last = None;
    }
}

/// Vòng lặp của luồng S6: không đọc gì khi `enabled` = false.
pub fn run_loop(
    mut source: Box<dyn Source>,
    scanner: &Scanner,
    enabled: &AtomicBool,
    stop: &AtomicBool,
    tx: &Sender<Alert>,
    interval: Duration,
    mut on_error: impl FnMut(String),
) -> ClipWatch {
    let mut watch = ClipWatch::default();
    let mut last_error: Option<String> = None;
    while !stop.load(Ordering::Relaxed) {
        if enabled.load(Ordering::Relaxed) {
            match watch.tick(source.as_mut(), scanner) {
                Ok(alerts) => {
                    last_error = None;
                    for a in alerts {
                        if tx.send(a).is_err() {
                            return watch;
                        }
                    }
                }
                Err(e) => {
                    let e = format!("clipboard ({}): {e}", source.name());
                    if last_error.as_deref() != Some(e.as_str()) {
                        on_error(e.clone());
                        last_error = Some(e);
                    }
                }
            }
        } else {
            watch.reset();
        }
        std::thread::sleep(interval);
    }
    watch
}

/// Cờ bật/tắt dùng chung giữa IPC và luồng S6.
pub type Enabled = Arc<AtomicBool>;

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    use std::sync::mpsc::channel;
    use tsuguard_core::config::Config;
    use tsuguard_core::rules::Engine;
    use tsuguard_core::secret::FingerprintKey;

    struct Fake {
        text: Arc<Mutex<Option<String>>>,
        reads: Arc<Mutex<u64>>,
    }

    impl Source for Fake {
        fn read_text(&mut self) -> Result<Option<String>, String> {
            *self
                .reads
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) += 1;
            Ok(self
                .text
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .clone())
        }
        fn name(&self) -> &str {
            "giả"
        }
    }

    /// Khoá riêng giả (đầu/cuối PEM, thân sinh lúc chạy) - không có chuỗi giống secret trong mã nguồn.
    fn fake_key() -> String {
        let body: String = (0..64u32)
            .map(|i| char::from(b'A' + (i * 7 % 26) as u8))
            .collect();
        let kind = ["OPENSSH", " PRIVATE", " KEY"].concat();
        format!("-----BEGIN {kind}-----\n{body}\n{body}\n{body}\n-----END {kind}-----\n")
    }

    fn scanner() -> Result<Scanner, String> {
        let (engine, _) = Engine::builtin()?;
        let dir = std::env::temp_dir().join(format!("tg-clip-{}", std::process::id()));
        let key = FingerprintKey::load_or_create(&dir.join("fp.key")).map_err(|e| e.to_string())?;
        Ok(Scanner::new(engine, key, Config::default()))
    }

    #[test]
    fn no_read_without_consent_and_alert_once_when_enabled() -> Result<(), String> {
        let scanner = scanner()?;
        let text = Arc::new(Mutex::new(Some(format!("ghi chú\n{}", fake_key()))));
        let reads = Arc::new(Mutex::new(0u64));
        let source = Box::new(Fake {
            text: Arc::clone(&text),
            reads: Arc::clone(&reads),
        });
        let enabled = Arc::new(AtomicBool::new(false));
        let stop = Arc::new(AtomicBool::new(false));
        let (tx, rx) = channel();
        std::thread::scope(|s| {
            let h = s.spawn(|| {
                run_loop(
                    source,
                    &scanner,
                    &enabled,
                    &stop,
                    &tx,
                    Duration::from_millis(5),
                    |_| {},
                )
            });
            std::thread::sleep(Duration::from_millis(80));
            let before = *reads
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            assert_eq!(before, 0, "chưa đồng ý mà đã đọc clipboard");
            enabled.store(true, Ordering::Relaxed);
            std::thread::sleep(Duration::from_millis(80));
            enabled.store(false, Ordering::Relaxed);
            let after = *reads
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            std::thread::sleep(Duration::from_millis(60));
            let later = *reads
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            assert!(after > 0);
            assert_eq!(after, later, "đã tắt mà còn đọc");
            stop.store(true, Ordering::Relaxed);
            let _ = h.join();
        });
        let alerts: Vec<Alert> = rx.try_iter().collect();
        assert_eq!(alerts.len(), 1, "{alerts:?}");
        assert_eq!(alerts[0].sensor, "S6");
        assert!(
            !alerts[0].body.contains("AAAA") && !alerts[0].location.contains("AHO"),
            "{:?}",
            alerts[0]
        );
        Ok(())
    }
}
