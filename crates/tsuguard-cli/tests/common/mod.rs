//! Tiện ích dùng chung cho test tích hợp (mỗi tệp test `mod common;` - hàm nào tệp không dùng thì bỏ qua cảnh báo).

/// Ghi script thử nghiệm + đặt quyền chạy qua tiến trình con `sh` - tránh `Text file busy` (ETXTBSY).
///
/// `std::fs::write` giữ fd GHI tới tệp trong chính tiến trình test; luồng test khác `fork` đúng lúc đó thì tiến trình con thừa
/// hưởng fd tới khi nó `exec`, nên chạy script ngay sau đó có thể lỗi "Text file busy". Để tiến trình con ghi ⇒ fd ghi không bao
/// giờ nằm trong tiến trình test. Cùng helper với `tsuguard-agent` `test_support.rs` (gặp thật 04/12/2026).
#[cfg(unix)]
#[allow(dead_code)]
pub fn ghi_thuc_thi(path: &std::path::Path, body: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    let mut child = Command::new("sh")
        .args(["-c", "cat > \"$1\" && chmod 755 \"$1\"", "sh"])
        .arg(path)
        .stdin(Stdio::piped())
        .spawn()?;
    child
        .stdin
        .take()
        .ok_or_else(|| std::io::Error::other("không có stdin"))?
        .write_all(body)?;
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
