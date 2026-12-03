//! Tsu Guard - ứng dụng khay (P4a). Chỉ là giao diện: mọi dữ liệu đọc qua IPC socket của daemon (đã che), mọi thao
//! tác ghi do daemon thực hiện (daemon tự lấy đường dẫn từ cảnh báo; khay chỉ gửi `id`). Không đọc SQLite/lịch sử
//! trực tiếp, không cầm khoá nào.
// Windows: luôn là ứng dụng GUI (kể cả bản dev P4b-dev) - không bật cửa sổ console cạnh khay.
#![cfg_attr(any(windows, not(debug_assertions)), windows_subsystem = "windows")]

use serde_json::Value;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};
use tsuguard_agent::ipc::{self, Request};
use tsuguard_agent::revoke;

const MAX_ALERTS: usize = 200;
const MAIN: &str = "main";

/// Linux/WSLg: nói thẳng với Unix socket của daemon.
#[cfg(unix)]
fn transport(request: &Request) -> std::io::Result<Value> {
    ipc::request(&ipc::socket_path(), request)
}

/// Windows (P4b-dev, ADR-0003 mục 7): Windows không nối được Unix socket trong WSL2 ⇒ giữ một tiến trình
/// `wsl.exe` chạy `tsuguard agent ipc-relay`, nói cùng giao thức qua stdin/stdout. Không mở cổng mạng nào.
#[cfg(windows)]
fn transport(request: &Request) -> std::io::Result<Value> {
    use std::sync::{Mutex, OnceLock};
    static CLIENT: OnceLock<Mutex<ipc::StdioClient>> = OnceLock::new();
    let client = CLIENT.get_or_init(|| Mutex::new(ipc::StdioClient::new(wsl::relay_command)));
    let mut client = client
        .lock()
        .map_err(|_| std::io::Error::other("cầu nối WSL bị khoá hỏng"))?;
    client.request(request)
}

#[cfg(windows)]
mod wsl {
    use std::os::windows::process::CommandExt;
    use std::path::PathBuf;
    use std::process::Command;

    /// Không mở cửa sổ console cho `wsl.exe`.
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    /// Kịch bản cố định (không ghép dữ liệu nào vào): tìm `tsuguard` theo ADR-0011 (`~/.local/bin`) rồi bản tự dựng
    /// (`~/.cargo/bin`); `XDG_RUNTIME_DIR` thiếu ⇒ đặt như phiên đăng nhập để ra đúng đường dẫn socket của daemon.
    const RELAY_SCRIPT: &str = r#": "${XDG_RUNTIME_DIR:=/run/user/$(id -u)}"; export XDG_RUNTIME_DIR; for b in "$HOME/.local/bin/tsuguard" "$HOME/.cargo/bin/tsuguard"; do [ -x "$b" ] && exec "$b" agent ipc-relay; done; exec tsuguard agent ipc-relay"#;

    pub fn relay_command() -> Command {
        // Đường dẫn tuyệt đối tới wsl.exe của hệ thống (không tra PATH).
        let root = std::env::var_os("SystemRoot")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
        let mut cmd = Command::new(root.join("System32").join("wsl.exe"));
        // Bản WSL khác bản mặc định: đặt TSUGUARD_WSL_DISTRO (chỉ nhận tên hợp lệ, không phải tham số).
        if let Some(distro) = std::env::var("TSUGUARD_WSL_DISTRO").ok().filter(|d| {
            !d.is_empty()
                && d.chars()
                    .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
        }) {
            cmd.args(["--distribution", &distro]);
        }
        cmd.args(["--exec", "sh", "-c", RELAY_SCRIPT]);
        cmd.creation_flags(CREATE_NO_WINDOW);
        cmd
    }
}

fn ask(request: Request) -> Result<Value, String> {
    let reply = transport(&request).map_err(|e| {
        format!("Không kết nối được daemon Tsu Guard ({e}). Chạy `tsuguard daemon` hoặc `systemctl --user start tsuguard`.")
    })?;
    if let Some(error) = reply.get("error").and_then(Value::as_str) {
        return Err(error.to_owned());
    }
    Ok(reply)
}

/// IPC chặn (tối đa vài giây) ⇒ chạy ngoài luồng giao diện.
async fn blocking<F>(f: F) -> Result<Value, String>
where
    F: FnOnce() -> Result<Value, String> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| format!("lỗi nội bộ: {e}"))?
}

#[tauri::command]
async fn status() -> Result<Value, String> {
    blocking(|| ask(Request::Status)).await
}

#[tauri::command]
async fn alerts(limit: Option<usize>) -> Result<Value, String> {
    let limit = limit.unwrap_or(100).min(MAX_ALERTS);
    blocking(move || {
        let reply = ask(Request::Alerts { limit })?;
        let list = reply
            .get("alerts")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        Ok(Value::Array(list.into_iter().map(revoke::for_ui).collect()))
    })
    .await
}

#[tauri::command]
async fn add_gitignore(id: i64) -> Result<Value, String> {
    blocking(move || ask(Request::AddGitignore { id })).await
}

#[tauri::command]
async fn mark_false_positive(id: i64) -> Result<Value, String> {
    blocking(move || ask(Request::MarkFalsePositive { id })).await
}

/// Mở trang thu hồi chính thức: webview chỉ gửi mã nhà cung cấp, URL lấy từ bảng cố định trong `revoke`.
#[tauri::command]
fn open_guide(app: AppHandle, provider: String) -> Result<(), String> {
    let url = revoke::url_for(&provider).ok_or("nhà cung cấp không có trong danh sách")?;
    use tauri_plugin_opener::OpenerExt;
    match app.opener().open_url(url, None::<&str>) {
        Ok(()) => Ok(()),
        // WSLg thường không có xdg-open: mở bằng trình duyệt Windows (URL cố định, không qua shell).
        Err(first) => {
            let explorer = std::path::Path::new("/mnt/c/Windows/explorer.exe");
            if explorer.exists() {
                std::process::Command::new(explorer)
                    .arg(url)
                    .spawn()
                    .map(|_| ())
                    .map_err(|e| format!("không mở được trình duyệt: {e}"))
            } else {
                Err(format!("không mở được trình duyệt: {first}"))
            }
        }
    }
}

/// Hướng (d) của Phase PE (ADR-0014): khay KHÔNG giữ WebView chạy nền. Cửa sổ (và tiến trình WebView2/WebKit của nó)
/// chỉ được tạo khi người dùng bấm "Mở"; đóng cửa sổ ⇒ huỷ hẳn, tiến trình WebView thoát. Cấu hình cửa sổ vẫn nằm trong
/// `tauri.conf.json` (`"create": false`) - CSP, cờ làm cứng WebView2 giữ nguyên một chỗ.
fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN) {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
        return;
    }
    let Some(config) = app.config().app.windows.iter().find(|w| w.label == MAIN) else {
        eprintln!("tauri.conf.json thiếu cửa sổ \"{MAIN}\"");
        return;
    };
    match tauri::WebviewWindowBuilder::from_config(app, config).and_then(|b| b.build()) {
        Ok(window) => {
            let _ = window.set_focus();
        }
        Err(e) => eprintln!("không mở được cửa sổ Tsu Guard: {e}"),
    }
}

/// Tham số dòng lệnh `--open`: mở cửa sổ ngay khi khởi động (đo mạng pha "mở cửa sổ", lối tắt người dùng tự đặt).
fn open_at_start() -> bool {
    std::env::args().skip(1).any(|a| a == "--open")
}

/// Trạng thái đồng ý (S6 clipboard) + phiên bản văn bản quyền riêng tư hiện hành của daemon.
#[tauri::command]
async fn consent() -> Result<Value, String> {
    blocking(|| ask(Request::Consent)).await
}

/// Bật/tắt đồng ý. Bật phải kèm phiên bản văn bản đã hiển thị; daemon từ chối nếu lệch (ADR-0009).
#[tauri::command]
async fn set_consent(
    sensor: String,
    granted: bool,
    privacy_version: Option<u32>,
) -> Result<Value, String> {
    blocking(move || {
        ask(Request::SetConsent {
            sensor,
            granted,
            privacy_version,
        })
    })
    .await
}

fn main() {
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            status,
            alerts,
            add_gitignore,
            mark_false_positive,
            open_guide,
            consent,
            set_consent
        ])
        .setup(|app| {
            let open = MenuItem::with_id(app, "open", "Mở Tsu Guard", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Thoát khay", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &quit])?;
            let mut tray = TrayIconBuilder::with_id("main")
                .tooltip("Tsu Guard")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => show_main(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_main(tray.app_handle());
                    }
                });
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            // Môi trường không có khay hệ thống (vd. WSLg): không có chỗ bấm "Mở" ⇒ mở cửa sổ ngay, đóng cửa sổ = thoát.
            let has_tray = match tray.build(app) {
                Ok(_) => true,
                Err(e) => {
                    eprintln!("không tạo được biểu tượng khay: {e}");
                    false
                }
            };
            if !has_tray || open_at_start() {
                show_main(app.handle());
            }
            Ok(())
        })
        .build(tauri::generate_context!());
    let app = match result {
        Ok(app) => app,
        Err(e) => {
            eprintln!("Tsu Guard (khay) lỗi: {e}");
            std::process::exit(1);
        }
    };
    app.run(|app, event| {
        // Đóng cửa sổ cuối cùng ⇒ cửa sổ bị huỷ (WebView thoát) nhưng khay vẫn chạy; thoát thật chỉ qua menu
        // "Thoát khay" (`app.exit(0)` mang mã thoát ⇒ không chặn).
        if let tauri::RunEvent::ExitRequested {
            code: None, api, ..
        } = event
            && app.tray_by_id("main").is_some()
        {
            api.prevent_exit();
        }
    });
}
