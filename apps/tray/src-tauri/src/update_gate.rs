//! Phase PK3 (ADR-0015 mục 2.1-2.3, `APP_INTEGRITY.md` 2.2 + 2.6): khay kiểm bản kê phiên bản QUA CLI và chỉ báo bản cũ.
//!
//! - Client mạng duy nhất vẫn là `tsuguard update check --json` (ADR-0013): khay chạy nó như tiến trình con lúc khởi động,
//!   khi người dùng mở cửa sổ mà lần kiểm cuối ≥ 30 phút, và mỗi 6 giờ. Khay KHÔNG mở kết nối nào.
//! - Đường dẫn CLI cố định, KHÔNG tra `PATH`: cạnh tệp khay (gói Windows); bản dev thêm `~/.local/bin`, `~/.cargo/bin`.
//! - Khay chỉ ĐỌC JSON của CLI (`gate`, `latest`, `url`, `behind`, `badge`) - mọi luật cổng/đếm `k` nằm trong
//!   `tsuguard_core::update`. Không thấy CLI / CLI lỗi / JSON lạ ⇒ "không rõ", không huy hiệu, không khoá.
//! - Cửa sổ đóng ⇒ KHÔNG tự bật cửa sổ: chỉ đổi biểu tượng khay (huy hiệu chấm than vàng/đỏ chung toàn hệ), tooltip,
//!   mục đầu của menu; cửa sổ đang mở ⇒ thêm overlay thanh tác vụ (Windows) và báo sự kiện `update-gate` cho giao diện.

use serde_json::{Value, json};
use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tsuguard_core::update::{Badge, Lang, RELEASES_URL, is_trusted_page, lock_text_in};

/// Mở cửa sổ mà lần kiểm cuối đã cũ hơn mức này ⇒ kiểm lại (APP_INTEGRITY 2.2).
pub const RECHECK_ON_OPEN: Duration = Duration::from_secs(30 * 60);
/// Chu kỳ kiểm khi khay chạy nền.
pub const PERIOD: Duration = Duration::from_secs(6 * 60 * 60);
/// Trần cho `update check`: CLI tự đặt hạn 5 giây mỗi GET (2 GET) - đây chỉ là lưới an toàn khi tiến trình treo.
const CHECK_TIMEOUT: Duration = Duration::from_secs(30);
/// `update install` tải gói (E2, hạn 600 s trong CLI) rồi mở bộ cài.
const INSTALL_TIMEOUT: Duration = Duration::from_secs(15 * 60);
/// `export` mã hoá (Argon2id) dữ liệu nhỏ - vài giây.
const EXPORT_TIMEOUT: Duration = Duration::from_secs(5 * 60);
/// Trần stdout đọc từ CLI (JSON một dòng); chặn đầu ra vô hạn.
const MAX_OUTPUT: u64 = 64 * 1024;

/// Trạng thái cổng mà khay hiển thị - bản đọc từ JSON của CLI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateState {
    /// `not_applicable` | `unknown` | `current` | `update_required` | `no_cli` (khay không tìm thấy CLI).
    pub gate: String,
    pub version: Option<String>,
    pub latest: Option<String>,
    pub url: Option<String>,
    pub behind: Option<u32>,
    pub badge: Option<Badge>,
    pub sticky: bool,
    pub error: Option<String>,
}

impl GateState {
    /// Trạng thái "không rõ" (chưa kiểm, CLI lỗi, JSON lạ): không huy hiệu, không khoá.
    pub fn unknown(gate: &str, error: Option<String>) -> Self {
        Self {
            gate: gate.to_owned(),
            version: None,
            latest: None,
            url: None,
            behind: None,
            badge: None,
            sticky: false,
            error,
        }
    }

    /// URL được mở cho "Cập nhật ngay" khi không tự cài được: chỉ trang tin cậy (`is_trusted_page`, chặt hơn
    /// `is_update_url` - đúng repo `tsumind-org/tsuguard`), còn lại trang Release cố định.
    pub fn update_page(&self) -> &str {
        self.url
            .as_deref()
            .filter(|u| is_trusted_page(u))
            .unwrap_or(RELEASES_URL)
    }

    pub fn to_json(&self, lang: Lang) -> Value {
        json!({
            "gate": self.gate,
            "version": self.version,
            "latest": self.latest,
            "url": self.url.as_ref().map(|_| self.update_page()),
            "behind": self.behind,
            "badge": self.badge.map(Badge::as_str),
            "label": self.badge.map(|b| b.label(lang)),
            "lang": match lang { Lang::Vi => "vi", Lang::En => "en" },
            "sticky": self.sticky,
            "error": self.error,
            "lock": self.lock_json(lang),
            // Khay Windows chỉ xuất được dữ liệu phía Windows; dữ liệu daemon trong WSL xuất bằng CLI trong WSL (ADR-0015 2.4).
            "windows": cfg!(windows),
        })
    }

    /// Văn bản modal khoá NGUYÊN VĂN từ `tsuguard_core::update::lock_text_in` - giao diện chỉ hiển thị, không tự soạn.
    /// Chỉ có khi cổng là `update_required`.
    fn lock_json(&self, lang: Lang) -> Value {
        if self.gate != "update_required" {
            return Value::Null;
        }
        let t = lock_text_in(
            lang,
            self.version.as_deref().unwrap_or(env!("CARGO_PKG_VERSION")),
            self.latest.as_deref().unwrap_or("?"),
        );
        json!({ "title": t.title, "body": t.body, "update_now": t.update_now, "export": t.export })
    }
}

/// Đọc đầu ra `tsuguard update check --json` (dòng JSON cuối của stdout). Sai khuôn ⇒ `None` (khay coi như không rõ).
/// Huy hiệu chỉ nhận khi `gate == update_required` - khay không tự suy ra, nhưng cũng không tin trường lệch nhau.
pub fn parse_check_output(stdout: &str) -> Option<GateState> {
    let line = stdout.lines().rev().find(|l| !l.trim().is_empty())?;
    let v: Value = serde_json::from_str(line).ok()?;
    let gate = v.get("gate")?.as_str()?;
    if !matches!(
        gate,
        "not_applicable" | "unknown" | "current" | "update_required"
    ) {
        return None;
    }
    let text = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_owned);
    let required = gate == "update_required";
    let badge = match v.get("badge").and_then(Value::as_str) {
        Some("warning") if required => Some(Badge::Warning),
        Some("critical") if required => Some(Badge::Critical),
        // CLI cũ hơn PK3 (không có `badge`) mà cổng khoá ⇒ vàng (2.6: không biết số bản ⇒ k = 1).
        None if required => Some(Badge::Warning),
        _ => None,
    };
    Some(GateState {
        gate: gate.to_owned(),
        version: text("version"),
        latest: text("latest"),
        url: text("url"),
        behind: v
            .get("behind")
            .and_then(Value::as_u64)
            .and_then(|n| u32::try_from(n).ok())
            .filter(|_| required),
        badge,
        sticky: v.get("sticky").and_then(Value::as_bool).unwrap_or(false),
        error: text("error"),
    })
}

/// Tên tệp CLI.
const CLI_NAME: &str = if cfg!(windows) {
    "tsuguard.exe"
} else {
    "tsuguard"
};

/// Nơi tìm CLI, theo thứ tự - đường dẫn cố định, KHÔNG `PATH` (ADR-0015 mục 2.1). `exe_dir`: thư mục tệp khay;
/// `home`: thư mục nhà (chỉ dùng cho bản dev).
pub fn cli_candidates(exe_dir: Option<&Path>, home: Option<&Path>) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = exe_dir.map(|d| d.join(CLI_NAME)).into_iter().collect();
    // Bản dev Linux/WSLg (ADR-0015): CLI cài bằng `cargo install` / ADR-0011. Bản Windows dev (không phải gói) cũng
    // dựng khay ở thư mục khác CLI ⇒ chỉ bản debug mới tìm thêm `~/.cargo/bin`.
    if let Some(home) = home
        && (cfg!(unix) || cfg!(debug_assertions))
    {
        if cfg!(unix) {
            out.push(home.join(".local").join("bin").join(CLI_NAME));
        }
        out.push(home.join(".cargo").join("bin").join(CLI_NAME));
    }
    out
}

fn home_dir() -> Option<PathBuf> {
    let var = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    std::env::var_os(var)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
}

pub fn find_cli() -> Option<PathBuf> {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf));
    cli_candidates(exe_dir.as_deref(), home_dir().as_deref())
        .into_iter()
        .find(|p| p.is_file())
}

/// Kết quả một lần chạy CLI.
pub struct Output {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

/// Chạy CLI với đối số cố định, stdin tuỳ chọn (mật khẩu xuất dữ liệu - không bao giờ qua đối số/biến môi trường),
/// có hạn giờ; quá hạn ⇒ giết tiến trình.
pub fn run_cli(
    cli: &Path,
    args: &[&str],
    stdin: Option<&[u8]>,
    timeout: Duration,
) -> Result<Output, String> {
    let mut cmd = Command::new(cli);
    cmd.args(args)
        .stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("không chạy được {}: {e}", cli.display()))?;
    if let Some(data) = stdin
        && let Some(mut pipe) = child.stdin.take()
    {
        // Ghi rồi đóng ngay (EOF) - CLI đọc tới hết stdin.
        pipe.write_all(data)
            .map_err(|e| format!("không chuyển được dữ liệu cho CLI: {e}"))?;
    }
    let read_all = |pipe: Option<Box<dyn std::io::Read + Send>>| {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            if let Some(p) = pipe {
                let _ = p.take(MAX_OUTPUT).read_to_end(&mut buf);
            }
            String::from_utf8_lossy(&buf).into_owned()
        })
    };
    let out = read_all(
        child
            .stdout
            .take()
            .map(|p| Box::new(p) as Box<dyn std::io::Read + Send>),
    );
    let err = read_all(
        child
            .stderr
            .take()
            .map(|p| Box::new(p) as Box<dyn std::io::Read + Send>),
    );
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if start.elapsed() < timeout => std::thread::sleep(Duration::from_millis(100)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("CLI quá {} giây - đã dừng", timeout.as_secs()));
            }
            Err(e) => return Err(format!("chờ CLI lỗi: {e}")),
        }
    };
    Ok(Output {
        success: status.success(),
        stdout: out.join().unwrap_or_default(),
        stderr: err.join().unwrap_or_default(),
    })
}

/// Một lần kiểm: CLI `update check --json`. `update_required` thoát mã 1 nhưng vẫn in JSON ⇒ đọc stdout bất kể mã.
pub fn check_once() -> GateState {
    let Some(cli) = find_cli() else {
        return GateState::unknown(
            "no_cli",
            Some("không tìm thấy tsuguard (CLI) cạnh khay".into()),
        );
    };
    match run_cli(&cli, &["update", "check", "--json"], None, CHECK_TIMEOUT) {
        Ok(out) => parse_check_output(&out.stdout).unwrap_or_else(|| {
            GateState::unknown(
                "unknown",
                Some(first_line(&out.stderr, "CLI trả kết quả không đọc được")),
            )
        }),
        Err(e) => GateState::unknown("unknown", Some(e)),
    }
}

fn first_line(text: &str, fallback: &str) -> String {
    text.lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or(fallback)
        .chars()
        .take(300)
        .collect()
}

/// `update install` (E2 trong CLI: kiểm chữ ký gói rồi mở bộ cài).
pub fn install() -> Result<(), String> {
    let cli = find_cli().ok_or("không tìm thấy tsuguard (CLI) cạnh khay")?;
    let out = run_cli(&cli, &["update", "install"], None, INSTALL_TIMEOUT)?;
    if out.success {
        Ok(())
    } else {
        Err(first_line(&out.stderr, "cập nhật không thành công"))
    }
}

/// Tệp đích của xuất dữ liệu: đường dẫn tuyệt đối (từ hộp chọn nơi lưu của hệ thống), đuôi `.tsubak`, không bắt đầu
/// bằng `-` (không bao giờ bị đọc thành tham số).
pub fn valid_export_path(path: &str) -> bool {
    let p = Path::new(path);
    p.is_absolute()
        && !path.starts_with('-')
        && !path.chars().any(char::is_control)
        && p.extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("tsubak"))
}

/// `export --out <tệp> [--overwrite] --json [--no-encrypt]`, mật khẩu qua stdin (CLI kiểm độ dài/NFKC). `overwrite`: hộp
/// chọn nơi lưu đã hỏi ghi đè cho đúng tên này.
pub fn export(path: &str, password: Option<&[u8]>, overwrite: bool) -> Result<Value, String> {
    if !valid_export_path(path) {
        return Err("nơi lưu phải là tệp .tsubak (đường dẫn đầy đủ)".into());
    }
    let cli = find_cli().ok_or("không tìm thấy tsuguard (CLI) cạnh khay")?;
    let mut args = vec!["export", "--out", path, "--json"];
    if overwrite {
        args.push("--overwrite");
    }
    if password.is_none() {
        args.push("--no-encrypt");
    }
    let out = run_cli(
        &cli,
        &args,
        Some(password.unwrap_or_default()),
        EXPORT_TIMEOUT,
    )?;
    if !out.success {
        return Err(first_line(&out.stderr, "xuất dữ liệu không thành công"));
    }
    parse_export_output(&out.stdout)
        .ok_or_else(|| "CLI xuất xong nhưng kết quả không đọc được".into())
}

/// `export --json` in JSON NHIỀU dòng (`{:#}`) ⇒ đọc cả stdout; không được thì dòng cuối (CLI một dòng).
pub fn parse_export_output(stdout: &str) -> Option<Value> {
    serde_json::from_str::<Value>(stdout.trim())
        .ok()
        .or_else(|| {
            let line = stdout.lines().rev().find(|l| !l.trim().is_empty())?;
            serde_json::from_str(line).ok()
        })
        .filter(Value::is_object)
}

/// Tên tệp gợi ý cho hộp chọn nơi lưu.
pub fn default_export_name(lang: Lang) -> &'static str {
    match lang {
        Lang::Vi => "tsuguard-du-lieu.tsubak",
        Lang::En => "tsuguard-data.tsubak",
    }
}

/// Người dùng gõ tên không đuôi trong hộp chọn nơi lưu ⇒ thêm `.tsubak` (hộp đã hỏi ghi đè cho tên họ gõ, không cho
/// tên đã thêm đuôi ⇒ trùng tệp có sẵn thì từ chối thay vì ghi đè lặng lẽ).
pub fn with_tsubak_ext(path: PathBuf) -> (PathBuf, bool) {
    let has = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("tsubak"));
    if has {
        (path, false)
    } else {
        let mut s = path.into_os_string();
        s.push(".tsubak");
        (PathBuf::from(s), true)
    }
}

/// Ngôn ngữ hệ thống cho văn bản bắt buộc (nhãn huy hiệu, modal).
pub fn system_lang() -> Lang {
    #[cfg(windows)]
    {
        use winreg::RegKey;
        use winreg::enums::HKEY_CURRENT_USER;
        let tag: Option<String> = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(r"Control Panel\International")
            .and_then(|k| k.get_value("LocaleName"))
            .ok();
        Lang::from_tag(tag.as_deref())
    }
    #[cfg(not(windows))]
    {
        let tag = ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty()));
        Lang::from_tag(tag.as_deref())
    }
}

/// Windows bật chế độ tương phản cao (High Contrast) ⇒ dùng bản huy hiệu `-hc` (2.6). Đọc khoá registry công khai
/// (`HCF_HIGHCONTRASTON` = bit 1), không gọi API `unsafe`.
pub fn high_contrast() -> bool {
    #[cfg(windows)]
    {
        use winreg::RegKey;
        use winreg::enums::HKEY_CURRENT_USER;
        RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(r"Control Panel\Accessibility\HighContrast")
            .and_then(|k| k.get_value::<String, _>("Flags"))
            .ok()
            .and_then(|f| f.trim().parse::<u32>().ok())
            .is_some_and(|f| f & 1 == 1)
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Biểu tượng khay đã ghép huy hiệu (sinh bởi `scripts/ghep-huy-hieu-khay.sh`, công cụ chung của bộ quy ước).
pub fn tray_badge_png(badge: Badge, hc: bool, size: u32) -> &'static [u8] {
    macro_rules! set {
        ($m:literal) => {
            [
                (
                    16,
                    include_bytes!(concat!("../badges/tray-", $m, "-16.png")).as_slice(),
                ),
                (
                    20,
                    include_bytes!(concat!("../badges/tray-", $m, "-20.png")).as_slice(),
                ),
                (
                    24,
                    include_bytes!(concat!("../badges/tray-", $m, "-24.png")).as_slice(),
                ),
                (
                    32,
                    include_bytes!(concat!("../badges/tray-", $m, "-32.png")).as_slice(),
                ),
                (
                    48,
                    include_bytes!(concat!("../badges/tray-", $m, "-48.png")).as_slice(),
                ),
                (
                    64,
                    include_bytes!(concat!("../badges/tray-", $m, "-64.png")).as_slice(),
                ),
            ]
        };
    }
    let table: [(u32, &'static [u8]); 6] = match (badge, hc) {
        (Badge::Warning, false) => set!("warning"),
        (Badge::Warning, true) => set!("warning-hc"),
        (Badge::Critical, false) => set!("critical"),
        (Badge::Critical, true) => set!("critical-hc"),
    };
    // Cỡ nhỏ nhất ≥ yêu cầu (thu nhỏ đẹp hơn phóng to); quá 64 ⇒ 64.
    table
        .iter()
        .find(|(n, _)| *n >= size)
        .unwrap_or(&table[5])
        .1
}

/// Huy hiệu rời cho overlay thanh tác vụ (bộ chung, cỡ 32 - Windows tự thu về 16 × dpi).
#[cfg(windows)]
pub fn overlay_png(badge: Badge, hc: bool) -> &'static [u8] {
    match (badge, hc) {
        (Badge::Warning, false) => include_bytes!(
            "../../../../.standards/templates/update-badge/png/badge-update-warning-32.png"
        ),
        (Badge::Warning, true) => include_bytes!(
            "../../../../.standards/templates/update-badge/png/badge-update-warning-hc-32.png"
        ),
        (Badge::Critical, false) => include_bytes!(
            "../../../../.standards/templates/update-badge/png/badge-update-critical-32.png"
        ),
        (Badge::Critical, true) => include_bytes!(
            "../../../../.standards/templates/update-badge/png/badge-update-critical-hc-32.png"
        ),
    }
}

/// Cỡ biểu tượng khay theo hệ số phóng của màn hình (16 px ở 100 %).
pub fn tray_size(scale: f64) -> u32 {
    let px = (16.0 * scale.clamp(1.0, 4.0)).round();
    // `clamp` giữ px trong [16, 64] ⇒ chuyển kiểu an toàn.
    px as u32
}

/// Trạng thái dùng chung giữa luồng kiểm, menu khay và lệnh Tauri.
#[derive(Default)]
pub struct Shared {
    inner: Mutex<Inner>,
}

#[derive(Default)]
struct Inner {
    state: Option<GateState>,
    last_check: Option<Instant>,
    running: bool,
}

impl Shared {
    /// Giành quyền chạy một lần kiểm (một lần một lúc). `only_if_older`: bỏ qua nếu lần kiểm cuối còn mới hơn mức này.
    pub fn begin(&self, only_if_older: Option<Duration>) -> bool {
        let Ok(mut g) = self.inner.lock() else {
            return false;
        };
        if g.running {
            return false;
        }
        if let (Some(min), Some(last)) = (only_if_older, g.last_check)
            && last.elapsed() < min
        {
            return false;
        }
        g.running = true;
        true
    }

    pub fn finish(&self, state: GateState) {
        if let Ok(mut g) = self.inner.lock() {
            g.state = Some(state);
            g.last_check = Some(Instant::now());
            g.running = false;
        }
    }

    pub fn state(&self) -> GateState {
        self.inner
            .lock()
            .ok()
            .and_then(|g| g.state.clone())
            .unwrap_or_else(|| GateState::unknown("unknown", None))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doc_json_cli_bon_ca_huy_hieu() {
        let s = parse_check_output(
            r#"{"version":"26.12.0101","gate":"update_required","latest":"26.12.1501","url":"https://github.com/tsumind-org/tsuguard/releases/latest","behind":1,"badge":"warning","sticky":false,"error":null}"#,
        );
        let s = s.unwrap_or_else(|| GateState::unknown("x", None));
        assert_eq!((s.badge, s.behind), (Some(Badge::Warning), Some(1)));
        let s = parse_check_output(
            "dòng log\n{\"gate\":\"update_required\",\"latest\":\"26.12.1501\",\"behind\":3,\"badge\":\"critical\"}\n",
        )
        .unwrap_or_else(|| GateState::unknown("x", None));
        assert_eq!((s.badge, s.behind), (Some(Badge::Critical), Some(3)));
        // k = 0 ⇒ không huy hiệu; trường badge lệch với gate ⇒ bỏ.
        for line in [
            r#"{"gate":"current","latest":"26.12.1501","badge":null}"#,
            r#"{"gate":"current","badge":"critical","behind":4}"#,
            r#"{"gate":"unknown"}"#,
            r#"{"gate":"not_applicable"}"#,
        ] {
            let s = parse_check_output(line).unwrap_or_else(|| GateState::unknown("x", None));
            assert_eq!((s.badge, s.behind), (None, None), "{line}");
        }
        // CLI cũ thiếu `badge` mà khoá ⇒ vàng.
        let s = parse_check_output(r#"{"gate":"update_required"}"#)
            .unwrap_or_else(|| GateState::unknown("x", None));
        assert_eq!(s.badge, Some(Badge::Warning));
        // Rác / cổng lạ ⇒ không đọc (khay coi như không rõ).
        for bad in [
            "",
            "không phải json",
            r#"{"gate":"locked"}"#,
            r#"{"gate":7}"#,
        ] {
            assert!(parse_check_output(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn trang_cap_nhat_chi_trang_tin_cay() {
        let mut s = GateState::unknown("update_required", None);
        s.url = Some("https://github.com/tsumind-org/tsuguard/releases/tag/v26.12.1501".into());
        assert!(s.update_page().ends_with("/tag/v26.12.1501"));
        for bad in [
            "https://github.com/evil/tsuguard/releases",
            "http://tsumind.com/",
            "javascript:alert(1)",
        ] {
            s.url = Some(bad.into());
            assert_eq!(s.update_page(), RELEASES_URL, "{bad}");
        }
    }

    #[test]
    fn tim_cli_duong_dan_co_dinh_khong_path() {
        let exe = Path::new("/opt/tsuguard");
        let home = Path::new("/home/a");
        let list = cli_candidates(Some(exe), Some(home));
        assert_eq!(list.first(), Some(&exe.join(CLI_NAME)));
        assert!(list.iter().all(|p| p.is_absolute()));
        if cfg!(unix) {
            assert!(list.contains(&home.join(".local/bin").join(CLI_NAME)));
            assert!(list.contains(&home.join(".cargo/bin").join(CLI_NAME)));
        }
        assert!(cli_candidates(None, None).is_empty());
    }

    #[test]
    fn duong_dan_xuat_hop_le() {
        let abs = if cfg!(windows) {
            r"C:\Users\a\du-lieu.tsubak"
        } else {
            "/home/a/du-lieu.tsubak"
        };
        assert!(valid_export_path(abs));
        assert!(valid_export_path(&abs.replace(".tsubak", ".TSUBAK")));
        for bad in [
            "du-lieu.tsubak",
            "-o.tsubak",
            "/home/a/du-lieu.zip",
            "/home/a/x\n.tsubak",
        ] {
            assert!(!valid_export_path(bad), "{bad}");
        }
    }

    #[test]
    fn chon_co_bieu_tuong() {
        assert_eq!(tray_size(1.0), 16);
        assert_eq!(tray_size(1.25), 20);
        assert_eq!(tray_size(1.5), 24);
        assert_eq!(tray_size(2.0), 32);
        assert_eq!(tray_size(9.0), 64);
        assert_eq!(tray_size(0.5), 16);
        // Cỡ lạ ⇒ bản lớn hơn gần nhất; mọi bản là PNG.
        for (b, hc) in [(Badge::Warning, false), (Badge::Critical, true)] {
            for size in [16, 18, 28, 40, 64, 200] {
                assert!(tray_badge_png(b, hc, size).starts_with(b"\x89PNG"));
            }
        }
        assert_ne!(
            tray_badge_png(Badge::Warning, false, 16),
            tray_badge_png(Badge::Critical, false, 16)
        );
    }

    #[test]
    fn chi_mot_lan_kiem_mot_luc_va_bo_qua_khi_con_moi() {
        let s = Shared::default();
        assert!(s.begin(None));
        assert!(!s.begin(None), "đang chạy thì không chạy chồng");
        s.finish(GateState::unknown("current", None));
        assert!(
            !s.begin(Some(RECHECK_ON_OPEN)),
            "vừa kiểm ⇒ mở cửa sổ không kiểm lại"
        );
        assert!(s.begin(Some(Duration::ZERO)));
        s.finish(GateState::unknown("current", None));
        assert_eq!(s.state().gate, "current");
    }

    /// Chạy CLI thật (tiến trình con) với hạn giờ: dùng `sh` có sẵn trên Linux/WSL.
    #[cfg(unix)]
    #[test]
    fn chay_cli_doc_stdout_stdin_va_het_gio() -> Result<(), String> {
        let sh = Path::new("/bin/sh");
        let out = run_cli(
            sh,
            &["-c", "cat; echo loi >&2; exit 3"],
            Some(b"abc"),
            CHECK_TIMEOUT,
        )?;
        assert_eq!(
            (out.success, out.stdout.as_str(), out.stderr.trim()),
            (false, "abc", "loi")
        );
        let slow = run_cli(sh, &["-c", "sleep 5"], None, Duration::from_millis(300));
        assert!(slow.is_err());
        Ok(())
    }

    /// Modal khoá hiển thị NGUYÊN VĂN `lock_text_in` (APP_INTEGRITY 2.2) - cả vi lẫn en; chỉ khi cổng khoá.
    #[test]
    fn json_cong_mang_van_ban_khoa_nguyen_van() {
        let s = parse_check_output(
            r#"{"version":"26.12.0101","gate":"update_required","latest":"26.12.1501","behind":1,"badge":"warning"}"#,
        )
        .unwrap_or_else(|| GateState::unknown("x", None));
        for lang in [Lang::Vi, Lang::En] {
            let want = lock_text_in(lang, "26.12.0101", "26.12.1501");
            let j = s.to_json(lang);
            assert_eq!(j["lock"]["title"], want.title);
            assert_eq!(j["lock"]["body"], want.body.as_str());
            assert_eq!(j["lock"]["update_now"], want.update_now);
            assert_eq!(j["lock"]["export"], want.export);
            // Đúng hai nút: không trường nút nào khác.
            assert_eq!(j["lock"].as_object().map(|o| o.len()), Some(4));
        }
        for line in [
            r#"{"gate":"current","latest":"26.12.1501"}"#,
            r#"{"gate":"unknown"}"#,
        ] {
            let s = parse_check_output(line).unwrap_or_else(|| GateState::unknown("x", None));
            assert!(s.to_json(Lang::Vi)["lock"].is_null(), "{line}");
        }
        assert!(GateState::unknown("no_cli", None).to_json(Lang::En)["lock"].is_null());
    }

    /// Nghiệm thu Phase PK: "bản cũ thấy yêu cầu cập nhật" - khay đọc MẪU CHUNG mà test CLI (`update_cmd.rs`
    /// `hop_dong_json_khop_mau_chung`) chứng minh CLI in ra ⇒ đúng huy hiệu, modal nguyên văn, đúng hai nút.
    #[test]
    fn hop_dong_mau_chung_ra_huy_hieu_va_modal() {
        let doc = |ten: &str| {
            let path = format!(
                "{}/../../../testdata/hop-dong/update-check-{ten}.json",
                env!("CARGO_MANIFEST_DIR")
            );
            let t = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
            parse_check_output(&format!("dòng log trước\n{t}"))
                .unwrap_or_else(|| panic!("khay không đọc được mẫu {ten}"))
        };
        for (ten, badge, behind) in [
            ("vang", Badge::Warning, 1),
            ("do", Badge::Critical, 3),
            ("khoa-dinh", Badge::Critical, 2),
        ] {
            let s = doc(ten);
            assert_eq!((s.badge, s.behind), (Some(badge), Some(behind)), "{ten}");
            for lang in [Lang::Vi, Lang::En] {
                let want = lock_text_in(lang, "26.12.0101", "26.12.1501");
                let j = s.to_json(lang);
                assert_eq!(j["lock"]["title"], want.title, "{ten}");
                assert_eq!(j["lock"]["body"], want.body.as_str(), "{ten}");
                assert_eq!(j["lock"]["update_now"], want.update_now, "{ten}");
                assert_eq!(j["lock"]["export"], want.export, "{ten}");
                assert_eq!(
                    j["lock"].as_object().map(|o| o.len()),
                    Some(4),
                    "{ten}: đúng hai nút"
                );
            }
        }
        for ten in ["moi-nhat", "khong-ro"] {
            let s = doc(ten);
            assert_eq!((s.badge, s.behind), (None, None), "{ten}");
            assert!(s.to_json(Lang::Vi)["lock"].is_null(), "{ten}: không khoá");
        }
    }

    #[test]
    fn doc_ket_qua_xuat_nhieu_dong_va_mot_dong() {
        let pretty = "{\n  \"out\": \"/tmp/a.tsubak\",\n  \"encrypted\": true,\n  \"bytes\": 25,\n  \"files\": []\n}\n";
        let v = parse_export_output(pretty).unwrap_or_default();
        assert_eq!(v["encrypted"], true);
        let v = parse_export_output("log\n{\"out\":\"/tmp/a.tsubak\",\"bytes\":3}\n")
            .unwrap_or_default();
        assert_eq!(v["bytes"], 3);
        for bad in ["", "}", "[1]", "không phải json"] {
            assert!(parse_export_output(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn them_duoi_tsubak_khi_thieu() {
        let (p, added) = with_tsubak_ext(PathBuf::from("/tmp/du-lieu"));
        assert_eq!((p, added), (PathBuf::from("/tmp/du-lieu.tsubak"), true));
        let (p, added) = with_tsubak_ext(PathBuf::from("/tmp/A.TSUBAK"));
        assert_eq!((p, added), (PathBuf::from("/tmp/A.TSUBAK"), false));
        let (p, added) = with_tsubak_ext(PathBuf::from("/tmp/a.zip"));
        assert_eq!((p, added), (PathBuf::from("/tmp/a.zip.tsubak"), true));
        // Tên gợi ý chỉ là tên (chưa có thư mục) ⇒ chưa phải nơi lưu hợp lệ.
        assert!(!valid_export_path(default_export_name(Lang::Vi)));
    }
}
