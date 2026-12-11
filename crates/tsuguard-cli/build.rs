//! Tài nguyên phiên bản + biểu tượng nhúng vào `tsuguard.exe` (CLI/daemon) khi dựng cho Windows:
//! Explorer, Trình quản lý tác vụ, "Cài đặt ⇒ Ứng dụng" hiện đúng tên, nhà phát hành, mô tả, biểu tượng.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../assets/brand/app/tsuguard.ico");
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed();
    }
}

#[cfg(windows)]
fn embed() {
    let mut res = winresource::WindowsResource::new();
    res.set_icon("../../assets/brand/app/tsuguard.ico");
    res.set("ProductName", "Tsu Guard");
    res.set("CompanyName", "TsuMIND");
    res.set(
        "FileDescription",
        "Tsu Guard - chặn lộ bí mật (dòng lệnh và tiến trình nền)",
    );
    res.set("LegalCopyright", "© TsuMIND");
    res.set("OriginalFilename", "tsuguard.exe");
    res.set("InternalName", "tsuguard");
    res.set_language(0x042A); // Tiếng Việt
    if let Err(e) = res.compile() {
        eprintln!("không nhúng được tài nguyên Windows: {e}");
        std::process::exit(1);
    }
}
