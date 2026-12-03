//! Tiện ích chỉ cho test (Unix).

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

/// Ghi script thử nghiệm và đặt quyền chạy qua tiến trình con `sh` - tránh `Text file busy` (ETXTBSY).
///
/// `std::fs::write` giữ fd GHI tới tệp trong chính tiến trình test; luồng test khác `fork` đúng lúc đó thì tiến trình con thừa
/// hưởng fd tới khi nó `exec`, nên chạy script ngay sau đó có thể lỗi "Text file busy". Để tiến trình con ghi ⇒ fd ghi không bao
/// giờ nằm trong tiến trình test. (Gặp thật 04/12/2026: `notifier::tests::recovers_after_powershell_dies`.)
pub(crate) fn ghi_thuc_thi(path: &Path, body: &str) -> std::io::Result<()> {
    let mut child = Command::new("sh")
        .args(["-c", "cat > \"$1\" && chmod 700 \"$1\"", "sh"])
        .arg(path)
        .stdin(Stdio::piped())
        .spawn()?;
    child
        .stdin
        .take()
        .ok_or_else(|| std::io::Error::other("không có stdin"))?
        .write_all(body.as_bytes())?;
    let st = child.wait()?;
    if st.success() {
        Ok(())
    } else {
        Err(std::io::Error::other(format!(
            "ghi {}: {st}",
            path.display()
        )))
    }
}
