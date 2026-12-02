//! IPC cục bộ của daemon: Unix socket quyền 600 trong thư mục 700 (Windows named pipe có ACL: P4b). Giao thức: một dòng
//! JSON yêu cầu ⇒ một dòng JSON trả lời. Chỉ trả dữ liệu đã che. Yêu cầu tối đa 64 KiB; mỗi kết nối có thời hạn chờ.

use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const MAX_REQUEST: u64 = 64 * 1024;
const IO_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum Request {
    Ping,
    Status,
    Alerts {
        limit: usize,
    },
    /// Thêm tệp của cảnh báo S4 `id` vào `.gitignore` (daemon tự lấy đường dẫn; client không gửi đường dẫn).
    AddGitignore {
        id: i64,
    },
    /// Ghi vân tay của cảnh báo S4 `id` vào `[[allow]]` của `.tsuguard.toml`.
    MarkFalsePositive {
        id: i64,
    },
    /// Trạng thái đồng ý của cảm biến xâm phạm riêng tư (S6 clipboard) + phiên bản văn bản hiện hành.
    Consent,
    /// Bật/tắt đồng ý. Bật phải kèm `privacy_version` của văn bản đã hiển thị cho người dùng (ADR-0009).
    SetConsent {
        sensor: String,
        granted: bool,
        #[serde(default)]
        privacy_version: Option<u32>,
    },
}

pub type Handler = Arc<dyn Fn(Request) -> serde_json::Value + Send + Sync>;

/// Đường dẫn socket: `$XDG_RUNTIME_DIR/tsuguard/agent.sock`; với `TSUGUARD_HOME` (test, bản di động) là
/// `$XDG_RUNTIME_DIR/tsuguard-<băm thư mục dữ liệu>/agent.sock` - ngắn (Unix socket giới hạn ~108 byte) và tách biệt.
/// Không có `XDG_RUNTIME_DIR` thì nằm trong thư mục dữ liệu.
pub fn socket_path() -> PathBuf {
    let data = crate::paths::data_dir();
    if let Some(dir) = std::env::var_os("XDG_RUNTIME_DIR").filter(|d| !d.is_empty()) {
        let name = if std::env::var_os("TSUGUARD_HOME").is_some() {
            let hash = tsuguard_core::hash::sha256_hex(data.display().to_string().as_bytes());
            format!("tsuguard-{}", &hash[..12])
        } else {
            "tsuguard".to_owned()
        };
        return PathBuf::from(dir).join(name).join("agent.sock");
    }
    data.join("agent.sock")
}

#[cfg(unix)]
/// Giới hạn `sun_path` (Linux 108 byte kể cả NUL).
const MAX_SOCKET_PATH: usize = 107;

#[cfg(unix)]
fn check_len(path: &Path) -> std::io::Result<()> {
    if path.as_os_str().len() > MAX_SOCKET_PATH {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!(
                "đường dẫn socket dài {} byte (> {MAX_SOCKET_PATH}); đặt XDG_RUNTIME_DIR hoặc dùng TSUGUARD_HOME ngắn hơn",
                path.as_os_str().len()
            ),
        ));
    }
    Ok(())
}

#[cfg(unix)]
pub fn serve(
    path: &Path,
    handler: Handler,
    stop: Arc<AtomicBool>,
) -> std::io::Result<std::thread::JoinHandle<()>> {
    use std::os::unix::fs::{FileTypeExt, PermissionsExt};
    use std::os::unix::net::{UnixListener, UnixStream};
    check_len(path)?;
    if let Some(dir) = path.parent() {
        crate::paths::create_private_dir(dir)?;
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))?;
    }
    if let Ok(meta) = std::fs::symlink_metadata(path) {
        if !meta.file_type().is_socket() {
            return Err(std::io::Error::other(format!(
                "{} đã tồn tại và không phải socket - không xoá",
                path.display()
            )));
        }
        if UnixStream::connect(path).is_ok() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::AddrInUse,
                "daemon khác đang chạy",
            ));
        }
        std::fs::remove_file(path)?;
    }
    let listener = UnixListener::bind(path)?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    listener.set_nonblocking(true)?;
    Ok(std::thread::spawn(move || {
        while !stop.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((stream, _)) => {
                    let handler = Arc::clone(&handler);
                    std::thread::spawn(move || {
                        let _ = handle(stream, &handler);
                    });
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(50));
                }
                Err(_) => std::thread::sleep(Duration::from_millis(200)),
            }
        }
    }))
}

#[cfg(unix)]
fn handle(stream: std::os::unix::net::UnixStream, handler: &Handler) -> std::io::Result<()> {
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(IO_TIMEOUT))?;
    stream.set_write_timeout(Some(IO_TIMEOUT))?;
    let mut line = String::new();
    BufReader::new((&stream).take(MAX_REQUEST)).read_line(&mut line)?;
    let reply = match serde_json::from_str::<Request>(line.trim()) {
        Ok(request) => handler(request),
        Err(_) => serde_json::json!({ "error": "yêu cầu không hợp lệ" }),
    };
    let mut writer = &stream;
    writeln!(writer, "{reply}")?;
    writer.flush()
}

/// Gửi một yêu cầu, nhận một trả lời.
#[cfg(unix)]
pub fn request(path: &Path, request: &Request) -> std::io::Result<serde_json::Value> {
    check_len(path)?;
    let stream = std::os::unix::net::UnixStream::connect(path)?;
    stream.set_read_timeout(Some(IO_TIMEOUT))?;
    stream.set_write_timeout(Some(IO_TIMEOUT))?;
    let mut writer = &stream;
    writeln!(
        writer,
        "{}",
        serde_json::to_string(request).map_err(|e| std::io::Error::other(e.to_string()))?
    )?;
    let mut line = String::new();
    BufReader::new(&stream).read_line(&mut line)?;
    serde_json::from_str(&line)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string()))
}

#[cfg(not(unix))]
pub fn serve(
    _path: &Path,
    _handler: Handler,
    _stop: Arc<AtomicBool>,
) -> std::io::Result<std::thread::JoinHandle<()>> {
    Err(std::io::Error::other(
        "IPC named pipe trên Windows: Phase P4b",
    ))
}

#[cfg(not(unix))]
pub fn request(_path: &Path, _request: &Request) -> std::io::Result<serde_json::Value> {
    Err(std::io::Error::other(
        "IPC named pipe trên Windows: Phase P4b",
    ))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn roundtrip_private_socket_and_refuses_second_daemon() -> std::io::Result<()> {
        let dir = std::env::temp_dir().join(format!("tsuguard-ipc-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("agent.sock");
        let stop = Arc::new(AtomicBool::new(false));
        let handler: Handler = Arc::new(|req| match req {
            Request::Ping => serde_json::json!({"pong": true}),
            Request::Status => serde_json::json!({"ok": true}),
            Request::Alerts { limit } => serde_json::json!({"limit": limit}),
            Request::AddGitignore { id } | Request::MarkFalsePositive { id } => {
                serde_json::json!({"id": id})
            }
            Request::Consent => serde_json::json!({"consent": true}),
            Request::SetConsent { granted, .. } => serde_json::json!({"granted": granted}),
        });
        let thread = serve(&path, Arc::clone(&handler), Arc::clone(&stop))?;
        assert_eq!(
            std::fs::metadata(&path)?.permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(std::fs::metadata(&dir)?.permissions().mode() & 0o777, 0o700);
        assert_eq!(request(&path, &Request::Ping)?["pong"], true);
        assert_eq!(request(&path, &Request::Alerts { limit: 3 })?["limit"], 3);
        assert_eq!(request(&path, &Request::AddGitignore { id: 7 })?["id"], 7);
        // Trường lạ (vd. client cố gửi đường dẫn) bị bỏ qua: chỉ `id` có nghĩa.
        let stream = std::os::unix::net::UnixStream::connect(&path)?;
        (&stream)
            .write_all(b"{\"cmd\":\"mark_false_positive\",\"id\":3,\"path\":\"/etc/passwd\"}\n")?;
        let mut reply = String::new();
        BufReader::new(&stream).read_line(&mut reply)?;
        assert!(reply.contains("\"id\":3"), "{reply}");
        let second = serve(&path, handler, Arc::clone(&stop));
        assert_eq!(
            second.err().map(|e| e.kind()),
            Some(std::io::ErrorKind::AddrInUse)
        );
        // Rác ⇒ lỗi có kiểm soát, không sập.
        let stream = std::os::unix::net::UnixStream::connect(&path)?;
        (&stream).write_all(b"{not json\n")?;
        let mut reply = String::new();
        BufReader::new(&stream).read_line(&mut reply)?;
        assert!(reply.contains("error"));
        stop.store(true, Ordering::Relaxed);
        let _ = thread.join();
        Ok(())
    }
}
