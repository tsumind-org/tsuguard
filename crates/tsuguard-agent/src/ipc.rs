//! IPC cục bộ của daemon: Unix socket quyền 600 trong thư mục 700 (Windows named pipe có ACL: P4b). Giao thức: một dòng
//! JSON yêu cầu ⇒ một dòng JSON trả lời. Chỉ trả dữ liệu đã che. Yêu cầu tối đa 64 KiB; mỗi kết nối có thời hạn chờ.
//!
//! Phiên bản giao thức (Phase PN, ADR-0008 mục 7): client gửi `proto` trong mỗi yêu cầu, daemon gắn `proto` vào mỗi
//! trả lời. Hai bên khác phiên bản ⇒ từ chối rõ ràng (cập nhật cho cùng bản), không đoán nghĩa của trường lạ.

use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
#[cfg(unix)]
use std::sync::atomic::Ordering;
use std::time::Duration;

#[cfg_attr(not(unix), allow(dead_code))]
const MAX_REQUEST: u64 = 64 * 1024;
/// Phiên bản giao thức IPC mà bản này nói.
pub const PROTO: u64 = 1;
#[cfg_attr(not(unix), allow(dead_code))]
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

/// Phân tích một dòng yêu cầu (đầu vào không tin cậy từ socket). `Err` = trả lời lỗi đã dựng sẵn. Yêu cầu không có
/// `proto` được nhận như v1 (client trước Phase PN); `proto` khác ⇒ từ chối.
pub fn parse_request(line: &str) -> Result<Request, serde_json::Value> {
    let invalid = || serde_json::json!({ "error": "yêu cầu không hợp lệ" });
    let value: serde_json::Value = serde_json::from_str(line.trim()).map_err(|_| invalid())?;
    match value.get("proto") {
        None => {}
        Some(p) if p.as_u64() == Some(PROTO) => {}
        Some(p) => {
            return Err(serde_json::json!({
                "error": format!("client nói giao thức IPC {p}, daemon nói {PROTO} - cập nhật Tsu Guard cho cùng bản")
            }));
        }
    }
    serde_json::from_value(value).map_err(|_| invalid())
}

/// Gắn `proto` vào trả lời (mọi trả lời là đối tượng JSON).
#[cfg_attr(not(unix), allow(dead_code))]
fn stamp(mut reply: serde_json::Value) -> serde_json::Value {
    match reply.as_object_mut() {
        Some(map) => {
            map.insert("proto".into(), PROTO.into());
            reply
        }
        None => serde_json::json!({ "proto": PROTO, "result": reply }),
    }
}

/// Kiểm trả lời của daemon: thiếu `proto` (daemon cũ) hoặc khác ⇒ lỗi rõ ràng.
pub fn check_reply(reply: serde_json::Value) -> std::io::Result<serde_json::Value> {
    match reply.get("proto").and_then(serde_json::Value::as_u64) {
        Some(PROTO) => Ok(reply),
        other => Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!(
                "daemon nói giao thức IPC {}, bản này nói {PROTO} - khởi động lại daemon sau khi cập nhật Tsu Guard",
                other.map_or_else(|| "không rõ (bản cũ)".to_owned(), |p| p.to_string())
            ),
        )),
    }
}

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
    let reply = stamp(match parse_request(&line) {
        Ok(request) => handler(request),
        Err(error) => error,
    });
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
    let mut body =
        serde_json::to_value(request).map_err(|e| std::io::Error::other(e.to_string()))?;
    if let Some(map) = body.as_object_mut() {
        map.insert("proto".into(), PROTO.into());
    }
    let mut writer = &stream;
    writeln!(writer, "{body}")?;
    let mut line = String::new();
    BufReader::new((&stream).take(16 * 1024 * 1024)).read_line(&mut line)?;
    let reply = serde_json::from_str(&line)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string()))?;
    check_reply(reply)
}

/// Trả lời lỗi đã gắn `proto` (relay dùng: client bên kia vẫn kiểm `proto` như với daemon).
#[cfg(unix)]
fn relay_error(message: String) -> serde_json::Value {
    stamp(serde_json::json!({ "error": message }))
}

/// Cầu nối stdio ⇄ socket (Phase P4b-dev, ADR-0003 mục 7): khay Windows không nối được Unix socket của WSL2 nên chạy
/// `wsl.exe ... tsuguard agent ipc-relay` và nói cùng giao thức dòng JSON qua stdin/stdout. Không mở cổng mạng nào.
/// Mỗi dòng vào được kiểm như daemon kiểm (giới hạn 64 KiB, `proto`, đúng lược đồ) rồi mới chuyển tiếp; daemon lỗi ⇒
/// trả lỗi trên dòng đó và chạy tiếp. Hết stdin hoặc dòng quá dài ⇒ dừng.
#[cfg(unix)]
pub fn relay(path: &Path, input: impl BufRead, mut output: impl Write) -> std::io::Result<()> {
    let mut input = input;
    loop {
        let mut line = String::new();
        let read = (&mut input).take(MAX_REQUEST + 1).read_line(&mut line)?;
        if read == 0 {
            return Ok(());
        }
        if read as u64 > MAX_REQUEST {
            writeln!(output, "{}", relay_error("yêu cầu quá 64 KiB".into()))?;
            output.flush()?;
            return Ok(());
        }
        if line.trim().is_empty() {
            continue;
        }
        let reply = match parse_request(&line) {
            Ok(req) => request(path, &req).unwrap_or_else(|e| {
                relay_error(format!(
                    "Không kết nối được daemon Tsu Guard trong WSL ({e}). Chạy `systemctl --user start tsuguard`."
                ))
            }),
            Err(error) => stamp(error),
        };
        writeln!(output, "{reply}")?;
        output.flush()?;
    }
}

/// Client nói giao thức IPC qua stdin/stdout của một tiến trình con (khay Windows ⇒ `wsl.exe` chạy `ipc-relay`).
/// Giữ tiến trình con sống giữa các yêu cầu (khởi động WSL tốn ~0,3-2 s); hỏng ⇒ dựng lại một lần rồi thử lại.
pub struct StdioClient {
    spawn: Box<dyn Fn() -> std::process::Command + Send>,
    child: Option<StdioChild>,
}

struct StdioChild {
    process: std::process::Child,
    stdin: std::process::ChildStdin,
    stdout: BufReader<std::process::ChildStdout>,
}

impl Drop for StdioChild {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

impl StdioClient {
    pub fn new(spawn: impl Fn() -> std::process::Command + Send + 'static) -> Self {
        Self {
            spawn: Box::new(spawn),
            child: None,
        }
    }

    fn start(&self) -> std::io::Result<StdioChild> {
        use std::process::Stdio;
        let mut process = (self.spawn)()
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let (Some(stdin), Some(stdout)) = (process.stdin.take(), process.stdout.take()) else {
            let _ = process.kill();
            return Err(std::io::Error::other(
                "không mở được ống stdin/stdout của cầu nối",
            ));
        };
        Ok(StdioChild {
            process,
            stdin,
            stdout: BufReader::new(stdout),
        })
    }

    fn exchange(child: &mut StdioChild, body: &str) -> std::io::Result<serde_json::Value> {
        writeln!(child.stdin, "{body}")?;
        child.stdin.flush()?;
        let mut line = String::new();
        let read = (&mut child.stdout)
            .take(16 * 1024 * 1024)
            .read_line(&mut line)?;
        if read == 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "cầu nối WSL đã thoát (Tsu Guard đã cài trong WSL chưa? `cargo install --path crates/tsuguard-cli`)",
            ));
        }
        let reply = serde_json::from_str(&line)
            .map_err(|_| {
                // `wsl.exe` in thông báo của nó ra stdout khi không có WSL/bản WSL: không đưa lỗi phân tích JSON cho người dùng.
                std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "WSL không trả lời đúng định dạng, có thể chưa có WSL hoặc chưa cài Tsu Guard trong WSL",
                )
            })?;
        check_reply(reply)
    }

    /// Gửi một yêu cầu, nhận một trả lời (cùng hợp đồng với [`request`]).
    pub fn request(&mut self, request: &Request) -> std::io::Result<serde_json::Value> {
        let mut body =
            serde_json::to_value(request).map_err(|e| std::io::Error::other(e.to_string()))?;
        if let Some(map) = body.as_object_mut() {
            map.insert("proto".into(), PROTO.into());
        }
        let body = body.to_string();
        let mut last = None;
        for _ in 0..2 {
            let child = match self.child.as_mut() {
                Some(child) => child,
                None => self.child.insert(self.start()?),
            };
            match Self::exchange(child, &body) {
                Ok(reply) => return Ok(reply),
                // Lệch giao thức không tự khỏi khi dựng lại ⇒ trả ngay.
                Err(e) if e.kind() == std::io::ErrorKind::InvalidData => {
                    self.child = None;
                    return Err(e);
                }
                Err(e) => {
                    self.child = None;
                    last = Some(e);
                }
            }
        }
        Err(last.unwrap_or_else(|| std::io::Error::other("cầu nối WSL không trả lời")))
    }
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

#[cfg(test)]
mod proto_tests {
    use super::*;

    #[test]
    fn request_versioning_and_reply_check() {
        assert_eq!(parse_request(r#"{"cmd":"ping"}"#), Ok(Request::Ping));
        assert_eq!(
            parse_request(r#"{"cmd":"ping","proto":1}"#),
            Ok(Request::Ping)
        );
        assert!(parse_request(r#"{"cmd":"ping","proto":"1"}"#).is_err());
        assert!(parse_request(r#"{"cmd":"status","proto":99}"#).is_err());
        assert!(parse_request("[]").is_err());
        assert!(parse_request(r#"{"cmd":"alerts","limit":-1}"#).is_err());
        assert_eq!(stamp(serde_json::json!({"a":1}))["proto"], PROTO);
        assert_eq!(stamp(serde_json::json!([1]))["result"][0], 1);
        assert!(check_reply(serde_json::json!({"proto": PROTO})).is_ok());
        let old = check_reply(serde_json::json!({"pong": true}))
            .err()
            .map(|e| e.to_string());
        assert!(old.is_some_and(|e| e.contains("bản cũ")));
        assert!(check_reply(serde_json::json!({"proto": 2})).is_err());
    }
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
        let pong = request(&path, &Request::Ping)?;
        assert_eq!(pong["pong"], true);
        assert_eq!(pong["proto"], PROTO);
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
        assert!(reply.contains("\"proto\":1"), "{reply}");
        // Client giao thức khác ⇒ từ chối rõ ràng, handler không chạy.
        let stream = std::os::unix::net::UnixStream::connect(&path)?;
        (&stream).write_all(b"{\"cmd\":\"ping\",\"proto\":2}\n")?;
        let mut reply = String::new();
        BufReader::new(&stream).read_line(&mut reply)?;
        assert!(
            reply.contains("giao thức IPC 2") && !reply.contains("pong"),
            "{reply}"
        );
        stop.store(true, Ordering::Relaxed);
        let _ = thread.join();
        Ok(())
    }

    #[test]
    fn relay_forwards_validates_and_survives_daemon_down() -> std::io::Result<()> {
        let dir = std::env::temp_dir().join(format!("tsuguard-relay-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("agent.sock");
        // Daemon chưa chạy ⇒ lỗi có `proto` trên đúng dòng đó, relay chạy tiếp.
        let mut out = Vec::new();
        relay(&path, &b"{\"cmd\":\"ping\",\"proto\":1}\n"[..], &mut out)?;
        let down: serde_json::Value = serde_json::from_slice(&out)?;
        assert!(down["error"].as_str().is_some_and(|e| e.contains("WSL")));
        assert_eq!(down["proto"], PROTO);

        let stop = Arc::new(AtomicBool::new(false));
        let handler: Handler = Arc::new(|req| match req {
            Request::Alerts { limit } => serde_json::json!({"limit": limit}),
            _ => serde_json::json!({"pong": true}),
        });
        let thread = serve(&path, handler, Arc::clone(&stop))?;
        let input = b"{\"cmd\":\"ping\",\"proto\":1}\n\n{rac\n{\"cmd\":\"ping\",\"proto\":9}\n{\"cmd\":\"alerts\",\"limit\":4}\n";
        let mut out = Vec::new();
        relay(&path, &input[..], &mut out)?;
        let lines: Vec<serde_json::Value> = String::from_utf8_lossy(&out)
            .lines()
            .map(serde_json::from_str)
            .collect::<Result<_, _>>()?;
        assert_eq!(lines.len(), 4, "{lines:?}");
        assert_eq!(lines[0]["pong"], true);
        assert!(lines[1]["error"].is_string());
        assert!(
            lines[2]["error"]
                .as_str()
                .is_some_and(|e| e.contains("giao thức IPC 9"))
        );
        assert_eq!(lines[3]["limit"], 4);
        assert!(lines.iter().all(|l| l["proto"] == PROTO));
        // Dòng quá 64 KiB ⇒ báo lỗi rồi dừng (không đọc tiếp rác).
        let mut big = vec![b'a'; (MAX_REQUEST + 10) as usize];
        big.extend_from_slice(b"\n{\"cmd\":\"ping\"}\n");
        let mut out = Vec::new();
        relay(&path, &big[..], &mut out)?;
        assert_eq!(String::from_utf8_lossy(&out).lines().count(), 1);
        stop.store(true, Ordering::Relaxed);
        let _ = thread.join();
        Ok(())
    }

    #[test]
    fn stdio_client_keeps_child_and_restarts_once() -> std::io::Result<()> {
        // Tiến trình giả: trả `n` = số dòng đã nhận ⇒ thấy được tiến trình con có được giữ lại không.
        let script = r#"n=0; while read -r l; do n=$((n+1)); echo "{\"proto\":1,\"n\":$n}"; done"#;
        let mut client = StdioClient::new(move || {
            let mut cmd = std::process::Command::new("sh");
            cmd.args(["-c", script]);
            cmd
        });
        assert_eq!(client.request(&Request::Ping)?["n"], 1);
        assert_eq!(client.request(&Request::Status)?["n"], 2);
        // Tiến trình con chết ⇒ dựng lại một lần, yêu cầu vẫn thành công.
        if let Some(child) = client.child.as_mut() {
            child.process.kill()?;
            child.process.wait()?;
        }
        assert_eq!(client.request(&Request::Ping)?["n"], 1);

        // Bên kia nói giao thức khác ⇒ lỗi rõ ràng, không thử lại.
        let mut old = StdioClient::new(|| {
            let mut cmd = std::process::Command::new("sh");
            cmd.args(["-c", r#"read -r l; echo '{"pong":true}'"#]);
            cmd
        });
        let err = old.request(&Request::Ping).err().map(|e| e.to_string());
        assert!(err.is_some_and(|e| e.contains("bản cũ")));
        // Lệnh không tồn tại ⇒ lỗi, không treo.
        let mut missing =
            StdioClient::new(|| std::process::Command::new("/khong-co/tsuguard-relay"));
        assert!(missing.request(&Request::Ping).is_err());
        Ok(())
    }
}
