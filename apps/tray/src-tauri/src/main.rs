//! Tsu Guard - ứng dụng khay (P4a). Chỉ là giao diện: mọi dữ liệu đọc qua IPC socket của daemon (đã che), mọi thao
//! tác ghi do daemon thực hiện (daemon tự lấy đường dẫn từ cảnh báo; khay chỉ gửi `id`). Không đọc SQLite/lịch sử
//! trực tiếp, không cầm khoá nào.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde_json::Value;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, WindowEvent};
use tsuguard_agent::ipc::{self, Request};
use tsuguard_agent::revoke;

const MAX_ALERTS: usize = 200;

fn ask(request: Request) -> Result<Value, String> {
    let reply = ipc::request(&ipc::socket_path(), &request).map_err(|e| {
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

fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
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
            // Môi trường không có khay hệ thống (vd. WSLg): cửa sổ vẫn dùng được.
            if let Err(e) = tray.build(app) {
                eprintln!("không tạo được biểu tượng khay: {e}");
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            // Đóng cửa sổ = ẩn xuống khay; thoát bằng menu khay.
            if let WindowEvent::CloseRequested { api, .. } = event
                && window.app_handle().tray_by_id("main").is_some()
            {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .run(tauri::generate_context!());
    if let Err(e) = result {
        eprintln!("Tsu Guard (khay) lỗi: {e}");
        std::process::exit(1);
    }
}
