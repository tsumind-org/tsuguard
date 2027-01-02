//! Tsu Guard - ứng dụng khay (P4a). Chỉ là giao diện: mọi dữ liệu đọc qua IPC socket của daemon (đã che), mọi thao
//! tác ghi do daemon thực hiện (daemon tự lấy đường dẫn từ cảnh báo; khay chỉ gửi `id`). Không đọc SQLite/lịch sử
//! trực tiếp, không cầm khoá nào.
// Windows: luôn là ứng dụng GUI (kể cả bản dev P4b-dev) - không bật cửa sổ console cạnh khay.
#![cfg_attr(any(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod external;
mod update_gate;

use serde_json::{Value, json};
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Wry};
use tsuguard_agent::ipc::{self, Request};
use tsuguard_agent::revoke;
use update_gate::{GateState, Shared, UpdateRun};
use zeroize::Zeroize;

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
        #[cfg(windows)]
        let cach = {
            // Bộ cài không thêm PATH ⇒ chỉ đường dẫn đầy đủ của CLI nằm cạnh khay, dán được vào PowerShell.
            let cli = std::env::current_exe()
                .map(|p| p.with_file_name("tsuguard.exe").display().to_string())
                .unwrap_or_else(|_| "tsuguard.exe".into());
            format!("Mở PowerShell, chạy `& \"{cli}\" wsl install`, rồi bấm Thử lại")
        };
        #[cfg(not(windows))]
        let cach = "Chạy `tsuguard daemon` hoặc `systemctl --user start tsuguard`";
        format!("Không kết nối được daemon Tsu Guard ({e}). {cach}.")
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

/// URL trang thu hồi của nhà cung cấp: webview chỉ gửi mã, URL lấy từ bảng cố định trong `revoke`. KHÔNG mở gì -
/// giao diện phải hiện modal xác nhận rồi mới gọi `open_external` (MO_NGOAI_APP.md mục 3).
#[tauri::command]
fn guide_url(provider: String) -> Result<String, String> {
    revoke::url_for(&provider)
        .map(str::to_owned)
        .ok_or_else(|| "nhà cung cấp không có trong danh sách".to_owned())
}

/// Kiểm một URL theo danh sách trắng ghim trong mã (`external::check`); trả chuỗi đã tuần tự hoá lại + tên miền để
/// modal hiển thị, hoặc `None` (không modal; ghi log cục bộ một dòng chỉ gồm scheme + miền, cắt 100 ký tự).
#[tauri::command]
fn external_check(url: String) -> Option<Value> {
    match external::check(&url) {
        Some(checked) => {
            let host = external::host_of(&checked).unwrap_or_default();
            Some(json!({ "url": checked, "host": host }))
        }
        None => {
            let head: String = url
                .split(['/', '?', '#'])
                .take(3)
                // Bỏ `user:pass@` khỏi phần miền: log cục bộ không bao giờ mang thông tin đăng nhập trong URL.
                .map(|part| part.rsplit_once('@').map_or(part, |(_, host)| host))
                .collect::<Vec<_>>()
                .join("/")
                .chars()
                .take(100)
                .collect();
            eprintln!("lối ra ngoài bị từ chối: {head}");
            None
        }
    }
}

/// Mở trong trình duyệt ĐÚNG chuỗi đã kiểm lại ở đây (không tin giao diện đã gọi `external_check`). Chỉ gọi sau khi
/// người dùng bấm nút chính của modal xác nhận.
#[tauri::command]
fn open_external(app: AppHandle, url: String) -> Result<(), String> {
    let url = external::check(&url).ok_or("liên kết không nằm trong danh sách được phép")?;
    use tauri_plugin_opener::OpenerExt;
    match app.opener().open_url(&url, None::<&str>) {
        Ok(()) => Ok(()),
        // WSLg thường không có xdg-open: mở bằng trình duyệt Windows (URL đã kiểm, không qua shell).
        Err(first) => {
            let explorer = std::path::Path::new("/mnt/c/Windows/explorer.exe");
            if explorer.exists() {
                std::process::Command::new(explorer)
                    .arg(&url)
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
    // ADR-0015 2.1: mở cửa sổ mà lần kiểm cuối ≥ 30 phút ⇒ kiểm lại (kết quả tới giao diện qua sự kiện `update-gate`).
    spawn_check(app, Some(update_gate::RECHECK_ON_OPEN));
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
            // Nút thanh tác vụ chỉ có khi cửa sổ tồn tại ⇒ gắn overlay huy hiệu ngay lúc tạo.
            apply_overlay(app, &app.state::<Shared>().state());
        }
        Err(e) => eprintln!("không mở được cửa sổ Tsu Guard: {e}"),
    }
}

/// Tham số dòng lệnh `--open`: mở cửa sổ ngay khi khởi động (đo mạng pha "mở cửa sổ", lối tắt người dùng tự đặt).
/// `--open`: mở cửa sổ khi khởi động. `--resume` / `--update-failed`: bước cài ngầm mở lại khay sau cập nhật
/// (APP_INTEGRITY 2.7 bước 4) - quay về cửa sổ chính như trước khi cập nhật.
fn open_at_start() -> bool {
    std::env::args()
        .skip(1)
        .any(|a| matches!(a.as_str(), "--open" | "--resume" | "--update-failed"))
}

fn update_failed_at_start() -> bool {
    std::env::args().skip(1).any(|a| a == "--update-failed")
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

// ---- Cổng phiên bản ở khay (Phase PK3, ADR-0015) ----

const TRAY: &str = "main";

/// Chạy một lần kiểm ở luồng riêng (CLI có thể mất vài giây). Một lần một lúc; `only_if_older` ⇒ bỏ qua khi còn mới.
fn spawn_check(app: &AppHandle, only_if_older: Option<std::time::Duration>) {
    let shared = app.state::<Shared>();
    if !shared.begin(only_if_older) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let state = update_gate::check_once();
        app.state::<Shared>().finish(state.clone());
        apply_tray(&app, &state);
        apply_overlay(&app, &state);
        let _ = app.emit("update-gate", state.to_json());
    });
}

/// Kiểm lúc khởi động rồi mỗi 6 giờ khi khay chạy nền (không bật cửa sổ - ADR-0015 2.2).
fn start_schedule(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        loop {
            spawn_check(&app, None);
            std::thread::sleep(update_gate::PERIOD);
        }
    });
}

fn build_menu(app: &AppHandle, label: Option<&str>) -> tauri::Result<Menu<Wry>> {
    let open = MenuItem::with_id(app, "open", "Mở Tsu Guard", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Thoát khay", true, None::<&str>)?;
    match label {
        // Mục đầu = nhãn trợ năng nguyên văn (APP_INTEGRITY 2.6); bấm ⇒ mở cửa sổ (modal khoá ở đó).
        Some(label) => {
            let update =
                MenuItem::with_id(app, "update", format!("⚠ {label}"), true, None::<&str>)?;
            let sep = PredefinedMenuItem::separator(app)?;
            Menu::with_items(app, &[&update, &sep, &open, &quit])
        }
        None => Menu::with_items(app, &[&open, &quit]),
    }
}

/// Biểu tượng khay + tooltip + menu theo huy hiệu. `k` = 0 / không rõ ⇒ biểu tượng gốc (gỡ huy hiệu ngay).
fn apply_tray(app: &AppHandle, state: &GateState) {
    let Some(tray) = app.tray_by_id(TRAY) else {
        return;
    };
    let label = state.badge.map(|b| b.label());
    let icon = match state.badge {
        Some(badge) => {
            let scale = app
                .primary_monitor()
                .ok()
                .flatten()
                .map_or(1.0, |m| m.scale_factor());
            let png = update_gate::tray_badge_png(
                badge,
                update_gate::high_contrast(),
                update_gate::tray_size(scale),
            );
            Image::from_bytes(png).ok()
        }
        None => app.default_window_icon().cloned(),
    };
    if let Some(icon) = icon {
        let _ = tray.set_icon(Some(icon));
    }
    let tooltip = label.map_or_else(
        || "Tsu Guard - đang bảo vệ".to_owned(),
        |l| format!("Tsu Guard - {l}"),
    );
    let _ = tray.set_tooltip(Some(&tooltip));
    match build_menu(app, label) {
        Ok(menu) => {
            let _ = tray.set_menu(Some(menu));
        }
        Err(e) => eprintln!("không dựng được menu khay: {e}"),
    }
}

/// Overlay thanh tác vụ (`ITaskbarList3::SetOverlayIcon` qua Tauri) khi cửa sổ đang mở. Tauri không nhận chuỗi mô tả
/// ⇒ nhãn trợ năng nằm ở tiêu đề cửa sổ + tooltip khay.
fn apply_overlay(app: &AppHandle, state: &GateState) {
    let Some(window) = app.get_webview_window(MAIN) else {
        return;
    };
    let label = state.badge.map(|b| b.label());
    let _ = window
        .set_title(&label.map_or_else(|| "Tsu Guard".to_owned(), |l| format!("Tsu Guard - {l}")));
    #[cfg(windows)]
    {
        let icon = state.badge.and_then(|b| {
            Image::from_bytes(update_gate::overlay_png(b, update_gate::high_contrast())).ok()
        });
        let _ = window.set_overlay_icon(icon);
    }
}

/// Trạng thái cổng cho giao diện (modal khoá ở PK4). Không mạng - đọc kết quả lần kiểm gần nhất.
#[tauri::command]
fn update_gate(app: AppHandle) -> Value {
    app.state::<Shared>().state().to_json()
}

/// "Cập nhật ngay" (APP_INTEGRITY 2.7, DP-0003): CLI tải + kiểm gói (E2), báo tiến trình qua sự kiện `update-progress`.
/// `handoff` ⇒ khay thoát để bước cài ngầm thay tệp rồi mở lại khay (`--resume`). Lỗi ⇒ trả `{mode: "error", kind,
/// manual_url}`: giao diện hiện một câu + Thử lại + Tải thủ công - KHÔNG tự mở trình duyệt.
#[tauri::command]
async fn update_now(app: AppHandle) -> Result<Value, String> {
    let tray = std::env::current_exe().map_err(|e| format!("không xác định được tệp khay: {e}"))?;
    let handle = app.clone();
    let last = tauri::async_runtime::spawn_blocking(move || {
        let run = handle.state::<UpdateRun>();
        update_gate::install(&tray, &run, |ev| {
            let _ = handle.emit("update-progress", ev.to_json());
        })
    })
    .await
    .map_err(|e| format!("lỗi nội bộ: {e}"))?;
    match last {
        Ok(update_gate::InstallEvent::Handoff) => {
            // Cửa sổ chính đang mở (modal khoá ở đó) ⇒ mở lại với `--resume`; bộ lọc cảnh báo giữ trong localStorage.
            let _ = app.emit("update-progress", json!({"event": "handoff"}));
            let quit = app.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(400));
                quit.exit(0);
            });
            Ok(json!({ "mode": "handoff" }))
        }
        Ok(update_gate::InstallEvent::Current) => Ok(json!({ "mode": "current" })),
        Ok(update_gate::InstallEvent::Error { kind, manual_url }) => {
            Ok(json!({ "mode": "error", "kind": kind, "manual_url": manual_url }))
        }
        Ok(update_gate::InstallEvent::Progress { .. }) | Err(_) => Ok(json!({
            "mode": "error", "kind": "network", "manual_url": app.state::<Shared>().state().update_page()
        })),
    }
}

/// Nút Huỷ trong modal (chỉ khi đang kiểm/tải).
#[tauri::command]
fn update_cancel(app: AppHandle) {
    app.state::<UpdateRun>().cancel();
}

/// Khay vừa được mở lại sau một lần cài không thành (đọc một lần).
#[tauri::command]
fn update_failed_before(app: AppHandle) -> bool {
    app.state::<UpdateRun>()
        .failed_before
        .swap(false, std::sync::atomic::Ordering::SeqCst)
}

/// "Xuất dữ liệu" (APP_INTEGRITY I6, ADR-0015 2.4): hộp chọn nơi lưu CỦA HỆ THỐNG mở từ phía Rust (giao diện không
/// truyền đường dẫn - WebView không chọn được nơi ghi), rồi `tsuguard export` với mật khẩu qua stdin. `password` = `None`
/// ⇒ xuất không mã hoá (giao diện phải hỏi rõ). Mật khẩu bị xoá khỏi bộ nhớ khay ngay sau khi chuyển cho CLI hoặc khi huỷ.
#[tauri::command]
async fn export_data(app: AppHandle, password: Option<String>) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut password = password;
        let result = pick_and_export(&app, password.as_deref());
        if let Some(p) = password.as_mut() {
            p.zeroize();
        }
        result
    })
    .await
    .map_err(|e| format!("lỗi nội bộ: {e}"))?
}

fn pick_and_export(app: &AppHandle, password: Option<&str>) -> Result<Value, String> {
    use tauri_plugin_dialog::DialogExt;
    let mut dialog = app
        .dialog()
        .file()
        .set_title("Chọn nơi lưu dữ liệu Tsu Guard")
        .add_filter("Tsu Guard (.tsubak)", &["tsubak"])
        .set_file_name(update_gate::EXPORT_NAME);
    if let Some(window) = app.get_webview_window("main") {
        dialog = dialog.set_parent(&window);
    }
    let Some(picked) = dialog.blocking_save_file() else {
        return Ok(json!({ "cancelled": true }));
    };
    let path = picked
        .into_path()
        .map_err(|e| format!("nơi lưu không hợp lệ: {e}"))?;
    let (path, added_ext) = update_gate::with_tsubak_ext(path);
    let path = path
        .to_str()
        .ok_or("đường dẫn nơi lưu có ký tự không đọc được")?
        .to_owned();
    update_gate::export(&path, password.map(str::as_bytes), !added_ext)
}

/// Lần mở thứ hai (bộ cài, lối tắt): bản đang chạy mở cửa sổ chính, bản mới thoát trước khi tạo biểu tượng khay.
/// Không dùng đối số nhận được: tiến trình khác cùng người dùng chỉ làm được đúng một việc là mở cửa sổ này.
#[cfg(windows)]
fn on_second_launch(app: &AppHandle) {
    let app = app.clone();
    // Hàm gọi lại chạy ngay trong thủ tục cửa sổ của plugin; tạo WebView2 tại đó có thể treo ⇒ xếp vào vòng lặp sự kiện.
    std::thread::spawn(move || {
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || show_main(&handle));
    });
}

fn main() {
    let builder = tauri::Builder::default();
    // Phải đăng ký đầu tiên (yêu cầu của plugin): bản thứ hai thoát trước khi các phần khác khởi động.
    #[cfg(windows)]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
        on_second_launch(app);
    }));
    let result = builder
        .manage(Shared::default())
        .manage(UpdateRun::new(update_failed_at_start()))
        .plugin(tauri_plugin_opener::init())
        // Chỉ dùng từ phía Rust (hộp chọn nơi lưu khi xuất dữ liệu); KHÔNG cấp quyền `dialog:*` cho WebView.
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            status,
            alerts,
            add_gitignore,
            mark_false_positive,
            guide_url,
            external_check,
            open_external,
            consent,
            set_consent,
            update_gate,
            update_now,
            update_cancel,
            update_failed_before,
            export_data
        ])
        .setup(|app| {
            let menu = build_menu(app.handle(), None)?;
            let mut tray = TrayIconBuilder::with_id(TRAY)
                .tooltip("Tsu Guard - đang bảo vệ")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" | "update" => show_main(app),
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
            start_schedule(app.handle());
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
