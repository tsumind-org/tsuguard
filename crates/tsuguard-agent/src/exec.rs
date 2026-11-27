//! Chạy tiến trình con có thời hạn chờ (ADR-0003: interop WSL có lúc treo `UtilAcceptVsock` ⇒ mọi lời gọi sang
//! Windows `MUST` có thời hạn + đường lùi). Dữ liệu vào đi qua stdin, không qua argv.

use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[derive(Debug)]
pub struct Output {
    pub success: bool,
    pub stdout: Vec<u8>,
}

/// Chạy `command`, ghi `stdin` (nếu có) rồi đóng, đọc stdout; quá `timeout` ⇒ giết tiến trình và trả lỗi.
/// stderr bị bỏ (thông điệp lỗi của công cụ có thể lặp lại dữ liệu đầu vào).
pub fn run(
    mut command: Command,
    stdin: Option<&[u8]>,
    timeout: Duration,
) -> std::io::Result<Output> {
    command
        .stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = command.spawn()?;
    if let (Some(data), Some(mut pipe)) = (stdin, child.stdin.take()) {
        // Ống đầy khi tiến trình không đọc: ghi trong luồng riêng để thời hạn chờ vẫn hiệu lực.
        let data = data.to_vec();
        std::thread::spawn(move || {
            let _ = pipe.write_all(&data);
        });
    }
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| std::io::Error::other("không lấy được stdout"))?;
    let reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stdout.read_to_end(&mut buf);
        buf
    });
    let deadline = Instant::now() + timeout;
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                format!("quá thời hạn {} giây", timeout.as_secs()),
            ));
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let stdout = reader
        .join()
        .map_err(|_| std::io::Error::other("luồng đọc stdout lỗi"))?;
    Ok(Output {
        success: status.success(),
        stdout,
    })
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn passes_stdin_and_times_out() -> std::io::Result<()> {
        let out = run(
            Command::new("cat"),
            Some(b"xin chao"),
            Duration::from_secs(5),
        )?;
        assert!(out.success);
        assert_eq!(out.stdout, b"xin chao");
        let mut slow = Command::new("sleep");
        slow.arg("5");
        let started = Instant::now();
        let err = run(slow, None, Duration::from_millis(200)).err();
        assert_eq!(err.map(|e| e.kind()), Some(std::io::ErrorKind::TimedOut));
        assert!(started.elapsed() < Duration::from_secs(3));
        Ok(())
    }
}
