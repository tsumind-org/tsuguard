//! Khai báo tường minh lệnh của app (Tauri ACL): lệnh nào không có trong capability thì webview không gọi được.
fn main() {
    let commands = &[
        "status",
        "alerts",
        "add_gitignore",
        "mark_false_positive",
        "guide_url",
        "external_check",
        "open_external",
        "consent",
        "set_consent",
        "update_gate",
        "update_now",
        "export_data",
    ];
    let attributes = tauri_build::Attributes::new()
        .app_manifest(tauri_build::AppManifest::new().commands(commands));
    if let Err(error) = tauri_build::try_build(attributes) {
        eprintln!("tauri-build lỗi: {error:#}");
        std::process::exit(1);
    }
}
