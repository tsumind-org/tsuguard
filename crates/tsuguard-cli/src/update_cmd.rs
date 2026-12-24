//! `tsuguard update status|check|install` - đường mạng DUY NHẤT của sản phẩm (ADR-0013; ADR-0008 bộ quy ước E1/E2).
//!
//! E1: một GET bản kê + một GET chữ ký tới `tsumind.com`, header duy nhất `X-Tsu-App`. E2: GET mô tả gói `tsuguard_<V>_update-windows-x64.json(.sig)` và
//! bộ cài từ GitHub Releases (theo chuyển hướng CHỈ tới `UPDATE_HOSTS`), không header nào. Không cookie, không
//! User-Agent, không định danh máy. Mọi quyết định nằm trong `tsuguard_core::update` (thuần, có test).

use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tsuguard_agent::paths;
use tsuguard_core::update::{
    self, AppVersion, Channel, DOWNLOAD_PAGE, Gate, Manifest, apply, is_trusted_page, keys,
    manifest, release,
};

const USAGE: &str = "cách dùng: tsuguard update status [--json] | check [--json] | install [--download-only] [--progress-json] [--tray <khay>]";
/// Hạn mỗi lần GET của E1 (APP_INTEGRITY 2.2: 5 giây).
const E1_TIMEOUT: Duration = Duration::from_secs(5);
/// Hạn tải gói (E2).
const E2_TIMEOUT: Duration = Duration::from_secs(600);
const MAX_HOPS: usize = 5;

pub fn run(args: &[String]) -> Result<ExitCode, String> {
    let json = args.iter().any(|a| a == "--json");
    match args.first().map(String::as_str) {
        Some("status") => {
            let ctx = Ctx::current();
            let c = ctx.cached(now());
            report(&ctx, &c, None, json)
        }
        Some("check") => {
            let ctx = Ctx::current();
            let c = ctx.cached(now());
            match ctx.check(c.stale.as_ref().map(|m| m.issued_at)) {
                Ok(fresh) => report(
                    &ctx,
                    &Cached {
                        live: Some(fresh.clone()),
                        stale: Some(fresh),
                    },
                    None,
                    json,
                ),
                // Lỗi mạng/bản kê hỏng: dùng bản đệm (còn hạn, hoặc khoá dính), KHÔNG khoá vì lỗi (APP_INTEGRITY 2.2).
                Err(e) => report(&ctx, &c, Some(&e), json),
            }
        }
        Some("install") => install(&InstallOpts::parse(args.get(1..).unwrap_or_default())?),
        Some("finish") => finish(args.get(1..).unwrap_or_default()),
        _ => Err(USAGE.into()),
    }
}

/// Mã thoát khi lệnh bị từ chối vì phải cập nhật (ADR-0013 mục 2.4).
pub const EXIT_UPDATE_REQUIRED: u8 = 4;

/// Chặn lệnh tương tác khi bản kê có chữ ký (còn hạn, hoặc khoá dính) nói có bản mới. Không mạng. Lệnh bảo vệ, cập
/// nhật, gỡ cài đặt, xuất dữ liệu luôn chạy (`update::allowed_when_locked`). Trả `Some(mã)` = đã từ chối.
pub fn enforce(command: &str, sub: Option<&str>) -> Option<ExitCode> {
    if update::allowed_when_locked(command, sub) {
        return None;
    }
    let ctx = Ctx::current();
    let Gate::UpdateRequired {
        current,
        latest,
        url,
        ..
    } = ctx.cached_gate()
    else {
        return None;
    };
    let (title, body) = update::lock_text(current, latest);
    eprintln!(
        "⛔ {title}\n   {body}\n   Cập nhật ngay: {}\n   Vẫn dùng được: tsuguard update | uninstall | history | export (xuất dữ liệu). \
         Cổng Git, hook và daemon vẫn bảo vệ máy trong lúc chờ.",
        ctx.update_hint(&url)
    );
    Some(ExitCode::from(EXIT_UPDATE_REQUIRED))
}

/// Một dòng nhắc cho cổng Git (stderr, Git hiện cho người dùng) - không đổi quyết định chặn/cho qua của cổng.
pub fn hook_notice() {
    let ctx = Ctx::current();
    if let Gate::UpdateRequired {
        current,
        latest,
        url,
        ..
    } = ctx.cached_gate()
    {
        eprintln!(
            "tsuguard: ⛔ Tsu Guard {current} đã cũ - cần cập nhật lên {latest} ({}). Cổng vẫn đang bảo vệ.",
            ctx.update_hint(&url)
        );
    }
}

#[derive(Default)]
struct Cached {
    live: Option<Manifest>,
    stale: Option<Manifest>,
}

struct Ctx {
    version: Option<AppVersion>,
    channel: Channel,
    platform: &'static str,
    /// Bản kê đã ký + chữ ký (giữ khoá dính ADR-0013 mục 2.4) - thư mục dữ liệu, không phải bộ đệm.
    dir: PathBuf,
    /// Bộ cài tải về - bộ đệm xoá được (`INSTALL_LOCATIONS.md`, Phase DP-0003).
    downloads: PathBuf,
}

impl Ctx {
    fn current() -> Self {
        let exe = paths::current_exe()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();
        Self {
            version: build_version(),
            channel: Channel::from_exe_path(&exe),
            platform: if cfg!(windows) { "windows" } else { "linux" },
            dir: paths::data_dir().join("update"),
            downloads: paths::cache_dir().join("update"),
        }
    }

    fn gate(&self, manifest: Option<&Manifest>) -> Gate {
        update::decide(manifest, self.version, self.channel, self.platform)
    }

    /// Bản kê đã đệm: `live` = còn hạn; `stale` = chỉ qua chữ ký (bỏ qua hạn) - làm sàn chống phát lại và giữ khoá dính.
    fn cached(&self, now: i64) -> Cached {
        let (Ok(bytes), Ok(sig)) = (
            std::fs::read(self.dir.join("versions.json")),
            std::fs::read(self.dir.join("versions.json.sig")),
        ) else {
            return Cached::default();
        };
        let stale =
            manifest::verify_signature_only(&bytes, &sig, update::PRODUCT, keys::VERSIONS).ok();
        let live = manifest::verify(&bytes, &sig, update::PRODUCT, now, None, keys::VERSIONS).ok();
        Cached { live, stale }
    }

    /// Cổng hiệu lực từ bản đệm (có khoá dính), không mạng.
    fn cached_gate(&self) -> Gate {
        let c = self.cached(now());
        update::decide_sticky(
            c.live.as_ref(),
            c.stale.as_ref(),
            self.version,
            self.channel,
            self.platform,
        )
    }

    /// E1: tải bản kê + chữ ký, kiểm, rồi mới ghi đệm (cặp ghi cùng nhau).
    fn check(&self, floor: Option<i64>) -> Result<Manifest, String> {
        let agent = agent(E1_TIMEOUT);
        let header = self
            .version
            .map(|v| update::app_header_value(v, self.channel, self.platform));
        let bytes = get(
            &agent,
            update::MANIFEST_URL,
            manifest::MAX_MANIFEST_BYTES as u64,
            header.as_deref(),
            false,
        )?;
        let sig = get(
            &agent,
            update::SIGNATURE_URL,
            update::jws::MAX_SIGNATURE_BYTES as u64,
            header.as_deref(),
            false,
        )?;
        let parsed = manifest::verify(&bytes, &sig, update::PRODUCT, now(), floor, keys::VERSIONS)
            .map_err(|e| format!("bỏ bản kê vừa tải: {e}"))?;
        paths::create_private_dir(&self.dir)
            .map_err(|e| format!("tạo {}: {e}", self.dir.display()))?;
        // Chữ ký trước, bản kê sau: lỡ dừng giữa chừng thì cặp lệch ⇒ chữ ký sai ⇒ bỏ (không bao giờ khoá nhầm).
        paths::write_private_atomic(&self.dir.join("versions.json.sig"), &sig)
            .map_err(|e| e.to_string())?;
        paths::write_private_atomic(&self.dir.join("versions.json"), &bytes)
            .map_err(|e| e.to_string())?;
        Ok(parsed)
    }

    /// Cách cập nhật theo kênh.
    fn update_hint(&self, url: &str) -> String {
        match self.channel {
            Channel::Scoop => "scoop update tsuguard".into(),
            Channel::Github if keys::RELEASE.is_empty() => url.into(),
            Channel::Github => format!(
                "tsuguard update install  (hoặc winget upgrade tsumind.TsuGuard, hoặc {url})"
            ),
        }
    }
}

/// Phiên bản của bản dựng. `TSUGUARD_GATE_TEST_VERSION` đặt LÚC DỰNG (không phải lúc chạy) cho test cổng phát hành
/// "bản cũ thấy yêu cầu cập nhật" (APP_INTEGRITY 6, 8.1).
fn build_version() -> Option<AppVersion> {
    AppVersion::from_semver(
        option_env!("TSUGUARD_GATE_TEST_VERSION").unwrap_or(env!("CARGO_PKG_VERSION")),
    )
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}

/// Một dòng JSON của `update check --json` - hợp đồng với khay (`apps/tray/src-tauri/src/update_gate.rs`). Mẫu chung
/// ở `testdata/hop-dong/update-check-*.json`: test hai phía đọc cùng tệp ⇒ đổi một bên mà quên bên kia thì đỏ.
fn check_json(
    version: &str,
    channel: &str,
    platform: &str,
    gate: &Gate,
    manifest: Option<(i64, i64)>,
    error: Option<&str>,
    sticky: bool,
) -> serde_json::Value {
    let (state, latest, url) = match gate {
        Gate::NotApplicable(_) => ("not_applicable", None, None),
        Gate::Unknown => ("unknown", None, None),
        Gate::Current { latest } => ("current", latest.map(|v| v.to_string()), None),
        Gate::UpdateRequired { latest, url, .. } => (
            "update_required",
            Some(latest.to_string()),
            Some(url.clone()),
        ),
    };
    serde_json::json!({
        "version": version, "channel": channel, "platform": platform,
        "gate": state, "latest": latest, "url": url,
        // APP_INTEGRITY 2.6: `behind` = k, `badge` = "warning" | "critical" | null (khay chỉ đọc, không tự đếm).
        "behind": match gate { Gate::UpdateRequired { behind, .. } => Some(*behind), _ => None },
        "badge": gate.badge().map(update::Badge::as_str),
        "manifest_issued_at": manifest.map(|m| m.0), "manifest_expires_at": manifest.map(|m| m.1),
        "error": error, "sticky": sticky,
    })
}

fn report(ctx: &Ctx, c: &Cached, error: Option<&str>, json: bool) -> Result<ExitCode, String> {
    let gate = update::decide_sticky(
        c.live.as_ref(),
        c.stale.as_ref(),
        ctx.version,
        ctx.channel,
        ctx.platform,
    );
    let sticky = c.live.is_none() && matches!(gate, Gate::UpdateRequired { .. });
    let manifest = c
        .live
        .as_ref()
        .or(if sticky { c.stale.as_ref() } else { None });
    let code = if matches!(gate, Gate::UpdateRequired { .. }) {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    };
    let version = ctx.version.map_or_else(
        || format!("{} (tự dựng)", env!("CARGO_PKG_VERSION")),
        |v| v.to_string(),
    );
    if json {
        let out = check_json(
            &version,
            ctx.channel.as_str(),
            ctx.platform,
            &gate,
            manifest.map(|m| (m.issued_at, m.expires_at)),
            error,
            sticky,
        );
        println!("{out}");
        return Ok(code);
    }
    println!(
        "Tsu Guard {version} · kênh {} · {}",
        ctx.channel.as_str(),
        ctx.platform
    );
    if let Some(e) = error {
        println!(
            "⚠ Không kiểm được bản kê lúc này ({e}) - dùng bản đã đệm nếu còn hạn; không khoá vì lỗi mạng."
        );
    }
    if let Some(m) = manifest {
        println!(
            "Bản kê phiên bản: ký lúc {} · hết hạn {}",
            stamp(m.issued_at),
            stamp(m.expires_at)
        );
    }
    if sticky {
        println!(
            "🔒 Khoá dính: bản kê đã hết hạn/không tải được nhưng đã có chữ ký báo bản mới - giữ khoá tới khi cập nhật."
        );
    }
    match gate {
        Gate::NotApplicable(why) => println!("Cổng phiên bản không áp: {why}."),
        Gate::Unknown => println!(
            "Chưa có bản kê còn hạn - chạy `tsuguard update check` (một GET tới tsumind.com)."
        ),
        Gate::Current { latest: Some(l) } => println!("✅ Đang dùng bản mới nhất (bản kê: {l})."),
        Gate::Current { latest: None } => {
            println!("✅ Bản kê không liệt kê bản mới hơn cho kênh/nền tảng này.")
        }
        Gate::UpdateRequired {
            current,
            latest,
            url,
            behind,
        } => {
            let (title, body) = update::lock_text(current, latest);
            println!(
                "⛔ {title} - {} (chậm {behind} bản)\n   {body}\n   Cập nhật ngay: {}",
                update::Badge::from_behind(behind).label(),
                ctx.update_hint(&url)
            );
            println!(
                "   (Cổng Git, hook và daemon vẫn bảo vệ bình thường trong lúc chờ cập nhật.)"
            );
        }
    }
    Ok(code)
}

fn stamp(secs: i64) -> String {
    jiff::Timestamp::from_second(secs).map_or_else(
        |_| secs.to_string(),
        |t| t.strftime("%Y-%m-%d %H:%M UTC").to_string(),
    )
}

/// Tuỳ chọn `update install`.
#[derive(Debug, Default, PartialEq, Eq)]
struct InstallOpts {
    download_only: bool,
    /// Khay gọi: in tiến trình dạng JSON mỗi dòng, nhận `cancel` qua stdin.
    progress_json: bool,
    /// Khay cần mở lại sau khi cài (đường dẫn tệp khay đang chạy).
    tray: Option<PathBuf>,
}

impl InstallOpts {
    fn parse(args: &[String]) -> Result<Self, String> {
        let mut o = Self::default();
        let mut it = args.iter();
        while let Some(a) = it.next() {
            match a.as_str() {
                "--download-only" => o.download_only = true,
                "--progress-json" => o.progress_json = true,
                "--tray" => o.tray = Some(PathBuf::from(it.next().ok_or(USAGE)?)),
                _ => return Err(USAGE.into()),
            }
        }
        Ok(o)
    }
}

/// Tên tệp khay được phép mở lại (không chạy tệp tuỳ ý qua `--tray`).
const TRAY_STEM: &str = "tsuguard-tray";

fn valid_tray(p: &Path) -> bool {
    p.is_absolute() && p.file_stem().is_some_and(|s| s == TRAY_STEM)
}

/// Đầu ra của `install`: dòng chữ cho người, hoặc JSON mỗi dòng cho khay (hợp đồng `apps/tray/src-tauri/src/update_gate.rs`).
struct Out {
    json: bool,
    last_pct: Option<u64>,
}

impl Out {
    fn event(&self, v: serde_json::Value) {
        if self.json {
            println!("{v}");
            let _ = std::io::stdout().flush();
        }
    }

    fn step(&mut self, s: apply::Step) {
        match s {
            apply::Step::Verifying => {
                self.event(step_json(s));
                if !self.json {
                    println!("Đang kiểm chữ ký gói phát hành…");
                }
            }
            apply::Step::Downloading { done, total } => {
                let pct = done.saturating_mul(100).checked_div(total).unwrap_or(0);
                if self.last_pct == Some(pct) {
                    return;
                }
                self.last_pct = Some(pct);
                self.event(step_json(s));
                if !self.json {
                    print!("\rĐang tải: {pct}% ({} / {} KB)", done / 1024, total / 1024);
                    let _ = std::io::stdout().flush();
                }
            }
            apply::Step::Verified => {
                self.event(step_json(s));
                if !self.json {
                    println!("\n✅ Gói đạt chữ ký + SHA-256 + phiên bản mới hơn.");
                }
            }
        }
    }

    /// Lỗi: khay hiện một câu theo `kind` + Thử lại + Tải thủ công (KHÔNG tự mở trình duyệt - APP_INTEGRITY 2.7).
    fn fail(&self, kind: &str, detail: &str, manual: &str) -> Result<ExitCode, String> {
        if self.json {
            self.event(error_json(kind, detail, manual));
            Ok(ExitCode::from(1))
        } else {
            Err(format!("{detail}. Tải thủ công: {manual}"))
        }
    }
}

/// Sự kiện tiến trình - hợp đồng với khay, mẫu chung `testdata/hop-dong/update-install-events.jsonl`.
fn step_json(s: apply::Step) -> serde_json::Value {
    match s {
        apply::Step::Verifying => serde_json::json!({"event": "progress", "stage": "verifying"}),
        apply::Step::Downloading { done, total } => {
            serde_json::json!({"event": "progress", "stage": "downloading", "done": done, "total": total})
        }
        apply::Step::Verified => serde_json::json!({"event": "progress", "stage": "verified"}),
    }
}

fn error_json(kind: &str, detail: &str, manual: &str) -> serde_json::Value {
    serde_json::json!({"event": "error", "kind": kind, "detail": detail, "manual_url": manual})
}

/// Khay gửi `cancel` qua stdin; stdin đóng (khay chết) cũng là huỷ.
fn watch_cancel(flag: Arc<AtomicBool>) {
    std::thread::spawn(move || {
        let mut line = String::new();
        let stdin = std::io::stdin();
        loop {
            line.clear();
            match stdin.read_line(&mut line) {
                Ok(0) | Err(_) => break,
                Ok(_) if line.trim() == "cancel" => break,
                Ok(_) => {}
            }
        }
        flag.store(true, Ordering::SeqCst);
    });
}

/// `Fetch` thật: E2 qua `open`/`get` (kiểm miền mọi bước chuyển hướng).
struct Http(ureq::Agent);

impl apply::Fetch for Http {
    fn bytes(&mut self, url: &str, cap: u64) -> Result<Vec<u8>, String> {
        get(&self.0, url, cap, None, true)
    }
    fn stream(&mut self, url: &str) -> Result<Box<dyn std::io::Read + '_>, String> {
        Ok(Box::new(
            open(&self.0, url, None, true)?.into_body().into_reader(),
        ))
    }
}

/// E2: tải gói đã ký + kiểm (lõi `update::apply`), rồi giao cho `update finish` cài ngầm (APP_INTEGRITY 2.7).
fn install(opts: &InstallOpts) -> Result<ExitCode, String> {
    let ctx = Ctx::current();
    let mut out = Out {
        json: opts.progress_json,
        last_pct: None,
    };
    if ctx.platform != "windows" {
        return out.fail(
            "unsupported",
            "chỉ chạy trên Windows; bản trong WSL cập nhật bằng `tsuguard.exe wsl sync` (ADR-0011)",
            DOWNLOAD_PAGE,
        );
    }
    if let Some(t) = &opts.tray
        && !valid_tray(t)
    {
        return Err(format!(
            "--tray phải là đường dẫn tuyệt đối tới {TRAY_STEM}"
        ));
    }
    let floor = ctx.cached(now()).stale.map(|m| m.issued_at);
    let fresh = match ctx.check(floor) {
        Ok(m) => m,
        Err(e) => return out.fail("network", &e, DOWNLOAD_PAGE),
    };
    let Gate::UpdateRequired {
        current,
        latest,
        url,
        ..
    } = ctx.gate(Some(&fresh))
    else {
        out.event(serde_json::json!({"event": "current"}));
        if !opts.progress_json {
            println!("✅ Không có bản mới hơn để cài.");
        }
        return Ok(ExitCode::SUCCESS);
    };
    let manual = if is_trusted_page(&url) {
        url.as_str()
    } else {
        DOWNLOAD_PAGE
    };
    let cancel = Arc::new(AtomicBool::new(false));
    if opts.progress_json {
        watch_cancel(cancel.clone());
    }
    if ctx.channel == Channel::Scoop {
        // Tệp do Scoop quản lý ⇒ không tự ghi đè; khay gọi ngầm `scoop update` sau khi thoát, CLI chỉ in lệnh.
        let (Some(tray), Some(scoop)) = (&opts.tray, scoop_cmd()) else {
            println!("Bản này cài bằng Scoop - cập nhật bằng: scoop update tsuguard");
            return Ok(ExitCode::from(1));
        };
        let dir = ctx.downloads.join(latest.to_string());
        apply::clean_root(&ctx.downloads);
        return handoff(
            &mut out,
            &dir,
            &["--scoop".into(), scoop.into_os_string()],
            Some(tray),
            opts.progress_json,
            manual,
        );
    }
    if keys::RELEASE.is_empty() {
        return out.fail(
            "unavailable",
            "bản dựng này chưa ghim khoá ký gói phát hành nên không tự tải gói (ADR-0013 mục 5)",
            manual,
        );
    }
    paths::create_private_dir(&ctx.downloads)
        .map_err(|e| format!("tạo {}: {e}", ctx.downloads.display()))?;
    let plan = apply::Plan {
        keys: keys::RELEASE,
        latest,
        current,
        base: format!("{}/v{latest}", update::DOWNLOAD_BASE),
        root: ctx.downloads.clone(),
    };
    let mut http = Http(agent(E2_TIMEOUT));
    let ready = match apply::apply(&plan, &mut http, &cancel, &mut |s| out.step(s)) {
        Ok(r) => r,
        Err(e) => return out.fail(e.kind.as_str(), &e.detail, manual),
    };
    if opts.download_only {
        println!("✅ Đã tải và kiểm: {}", ready.installer.display());
        return Ok(ExitCode::SUCCESS);
    }
    let f = &ready.release.installer;
    let dir = ready
        .installer
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default();
    let args = [
        "--installer".into(),
        ready.installer.clone().into_os_string(),
        "--sha256".into(),
        f.sha256.clone().into(),
        "--size".into(),
        f.size.to_string().into(),
    ];
    handoff(
        &mut out,
        &dir,
        &args,
        opts.tray.as_ref(),
        opts.progress_json,
        manual,
    )
}

/// `scoop.cmd` của chính bản cài Scoop này (`...\scoop\apps\tsuguard\<bản>\tsuguard.exe` ⇒ `...\scoop\shims\scoop.cmd`).
/// Không tra `PATH`.
fn scoop_cmd() -> Option<PathBuf> {
    let exe = paths::current_exe().ok()?;
    let text = exe.to_string_lossy().replace('/', "\\");
    let at = text.to_ascii_lowercase().find("\\scoop\\apps\\")?;
    let root = text.get(..at + "\\scoop".len())?;
    let cmd = PathBuf::from(format!("{root}\\shims\\scoop.cmd"));
    cmd.is_file().then_some(cmd)
}

/// Chép chính CLI vào thư mục tải rồi chạy bản chép `update finish` (tệp đang chạy trong thư mục cài không ghi đè được).
/// Bản chép chờ stdin đóng (khay + CLI này đã thoát) rồi mới cài.
fn handoff(
    out: &mut Out,
    dir: &Path,
    args: &[std::ffi::OsString],
    tray: Option<&PathBuf>,
    from_tray: bool,
    manual: &str,
) -> Result<ExitCode, String> {
    let helper = dir.join(if cfg!(windows) {
        "tsuguard-update-helper.exe"
    } else {
        "tsuguard-update-helper"
    });
    let spawned = (|| {
        paths::create_private_dir(dir).map_err(|e| e.to_string())?;
        let me = paths::current_exe().map_err(|e| e.to_string())?;
        std::fs::copy(&me, &helper).map_err(|e| format!("chép {}: {e}", helper.display()))?;
        let mut cmd = std::process::Command::new(&helper);
        cmd.args(["update", "finish"]).args(args);
        if let Some(t) = tray {
            cmd.arg("--tray").arg(t);
        }
        // Từ khay: thừa hưởng stdin (ống của khay) ⇒ EOF khi khay thoát. Từ dòng lệnh: ống riêng, đóng khi CLI thoát.
        cmd.stdin(if from_tray {
            std::process::Stdio::inherit()
        } else {
            std::process::Stdio::piped()
        })
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
            cmd.creation_flags(CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP);
        }
        cmd.spawn().map_err(|e| format!("chạy bước cài: {e}"))
    })();
    if let Err(e) = spawned {
        let _ = std::fs::remove_dir_all(dir);
        return out.fail("disk", &e, manual);
    }
    out.event(serde_json::json!({"event": "handoff"}));
    if !from_tray {
        println!(
            "Đang cài ngầm bản mới (không cần làm gì thêm). Lệnh `tsuguard` dùng lại được sau khoảng một phút."
        );
    }
    Ok(ExitCode::SUCCESS)
}

/// Tuỳ chọn `update finish` (nội bộ - chỉ `handoff` gọi).
#[derive(Debug, Default)]
struct FinishOpts {
    installer: Option<PathBuf>,
    sha256: Option<String>,
    size: Option<u64>,
    scoop: Option<PathBuf>,
    tray: Option<PathBuf>,
}

impl FinishOpts {
    fn parse(args: &[String]) -> Result<Self, String> {
        let mut o = Self::default();
        let mut it = args.iter();
        let bad = || "update finish: đối số sai".to_string();
        while let Some(a) = it.next() {
            let v = it.next().ok_or_else(bad)?;
            match a.as_str() {
                "--installer" => o.installer = Some(v.into()),
                "--sha256" => o.sha256 = Some(v.clone()),
                "--size" => o.size = Some(v.parse().map_err(|_| bad())?),
                "--scoop" => o.scoop = Some(v.into()),
                "--tray" => o.tray = Some(v.into()),
                _ => return Err(bad()),
            }
        }
        if o.tray.as_deref().is_some_and(|t| !valid_tray(t)) {
            return Err(bad());
        }
        match (&o.installer, &o.scoop) {
            (Some(_), None) if o.sha256.is_some() && o.size.is_some() => Ok(o),
            (None, Some(s))
                if s.to_string_lossy()
                    .replace('/', "\\")
                    .to_ascii_lowercase()
                    .ends_with("\\scoop\\shims\\scoop.cmd") =>
            {
                Ok(o)
            }
            _ => Err(bad()),
        }
    }
}

/// Hạn cho bộ cài/Scoop chạy xong.
const FINISH_TIMEOUT: Duration = Duration::from_secs(15 * 60);

/// `update finish`: chờ stdin đóng ⇒ kiểm lại bộ cài ⇒ cài ngầm (`/S`, NSIS theo người dùng) hoặc `scoop update` ⇒ mở
/// lại khay (`--resume`, hoặc `--update-failed` khi không thành).
fn finish(args: &[String]) -> Result<ExitCode, String> {
    let opts = FinishOpts::parse(args)?;
    let _ = std::io::copy(&mut std::io::stdin().take(1 << 20), &mut std::io::sink());
    // Cho tiến trình vừa thoát nhả tệp thực thi.
    std::thread::sleep(Duration::from_millis(1500));
    let ok = finish_with(&opts, &paths::cache_dir().join("update"));
    if let Some(tray) = &opts.tray {
        relaunch(tray, ok.is_ok());
    }
    ok.map(|()| ExitCode::SUCCESS)
}

fn finish_with(opts: &FinishOpts, root: &Path) -> Result<(), String> {
    let mut cmd = if let Some(scoop) = &opts.scoop {
        let system = std::env::var_os("SystemRoot")
            .map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from);
        let mut c = std::process::Command::new(system.join("System32").join("cmd.exe"));
        c.arg("/d")
            .arg("/c")
            .arg(scoop)
            .args(["update", "tsuguard"]);
        c
    } else {
        let (Some(installer), Some(sha256), Some(size)) =
            (&opts.installer, &opts.sha256, opts.size)
        else {
            return Err("thiếu đối số".into());
        };
        // Chỉ chạy bộ cài nằm trong thư mục tải của chính Tsu Guard, và chỉ khi vẫn đúng bản đã kiểm.
        let canon = std::fs::canonicalize(installer).map_err(|e| e.to_string())?;
        let root = std::fs::canonicalize(root).map_err(|e| e.to_string())?;
        if !canon.starts_with(&root) {
            return Err("bộ cài nằm ngoài thư mục tải của Tsu Guard".into());
        }
        let name = canon
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        apply::recheck(
            &canon,
            &release::ReleaseFile {
                name,
                sha256: sha256.clone(),
                size,
            },
        )?;
        silent_installer(&canon)
    };
    cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let mut child = cmd.spawn().map_err(|e| format!("chạy bộ cài: {e}"))?;
    let start = std::time::Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(st)) if st.success() => return Ok(()),
            Ok(Some(st)) => return Err(format!("bộ cài thoát {st}")),
            Ok(None) if start.elapsed() < FINISH_TIMEOUT => {
                std::thread::sleep(Duration::from_millis(250))
            }
            Ok(None) => {
                let _ = child.kill();
                return Err("bộ cài quá hạn".into());
            }
            Err(e) => return Err(e.to_string()),
        }
    }
}

/// Bộ cài NSIS theo người dùng (`installMode: "currentUser"`), `/S` = im lặng: không cửa sổ, không UAC.
fn silent_installer(installer: &Path) -> std::process::Command {
    let mut c = std::process::Command::new(installer);
    c.arg("/S");
    c
}

fn relaunch(tray: &Path, ok: bool) {
    let mut c = std::process::Command::new(tray);
    c.arg(if ok { "--resume" } else { "--update-failed" })
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    let _ = c.spawn();
}

/// Agent HTTP: chỉ https, không tự theo chuyển hướng (tự theo trong `open` để kiểm miền), không User-Agent/Accept tự
/// động, proxy theo biến môi trường hoặc cấu hình proxy của Windows, chứng chỉ theo kho của hệ điều hành.
fn agent(timeout: Duration) -> ureq::Agent {
    // rustls 0.23.48 đánh dấu `ring::default_provider` lỗi thời vì thiếu trao đổi khoá hậu lượng tử (X25519MLKEM768). Giữ
    // `ring` có chủ đích (ADR-0013 mục 4.1): dữ liệu E1/E2 là bản kê + gói CÔNG KHAI, tính xác thực đến từ chữ ký Ed25519
    // của bản kê + sha256 của gói chứ không từ TLS, nên "thu trước, giải mã sau" không lộ gì; `aws-lc-rs` kéo thêm dựng
    // C (cmake/NASM trên MSVC) cho lợi ích bằng 0 ở đây.
    #[expect(
        deprecated,
        reason = "ADR-0013 mục 4.1: dữ liệu công khai đã ký, không cần trao đổi khoá hậu lượng tử"
    )]
    let provider = rustls::crypto::ring::default_provider();
    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::Rustls)
        .root_certs(ureq::tls::RootCerts::PlatformVerifier)
        .unversioned_rustls_crypto_provider(Arc::new(provider))
        .build();
    ureq::Agent::config_builder()
        .tls_config(tls)
        .https_only(true)
        .max_redirects(0)
        .http_status_as_error(false)
        .user_agent(ureq::config::AutoHeaderValue::None)
        .accept(ureq::config::AutoHeaderValue::None)
        .accept_encoding(ureq::config::AutoHeaderValue::None)
        .proxy(ureq::Proxy::try_from_env())
        .timeout_global(Some(timeout))
        .build()
        .new_agent()
}

/// GET có kiểm miền ở MỌI bước. `follow`: cho theo chuyển hướng (E2 - GitHub ⇒ release-assets); E1 thì không.
fn open(
    agent: &ureq::Agent,
    url: &str,
    app_header: Option<&str>,
    follow: bool,
) -> Result<ureq::http::Response<ureq::Body>, String> {
    let mut url = url.to_owned();
    for _ in 0..MAX_HOPS {
        if !update::is_update_url(&url) {
            return Err(format!("từ chối GET ngoài update_hosts: {}", host_of(&url)));
        }
        let mut req = agent.get(&url);
        if let Some(h) = app_header {
            req = req.header(update::APP_HEADER, h);
        }
        let resp = req
            .call()
            .map_err(|e| format!("GET {}: {e}", host_of(&url)))?;
        let status = resp.status().as_u16();
        if (300..400).contains(&status) && follow {
            let location = resp
                .headers()
                .get("location")
                .and_then(|v| v.to_str().ok())
                .ok_or_else(|| format!("{} trả {status} thiếu Location", host_of(&url)))?;
            url = location.to_owned();
            continue;
        }
        if status != 200 {
            return Err(format!("{} trả HTTP {status}", host_of(&url)));
        }
        return Ok(resp);
    }
    Err("quá nhiều lần chuyển hướng".into())
}

fn get(
    agent: &ureq::Agent,
    url: &str,
    cap: u64,
    app_header: Option<&str>,
    follow: bool,
) -> Result<Vec<u8>, String> {
    let resp = open(agent, url, app_header, follow)?;
    let mut out = Vec::new();
    resp.into_body()
        .into_reader()
        .take(cap + 1)
        .read_to_end(&mut out)
        .map_err(|e| format!("đọc {}: {e}", host_of(url)))?;
    if out.len() as u64 > cap {
        return Err(format!("{} trả nội dung lớn hơn {cap} byte", host_of(url)));
    }
    Ok(out)
}

/// Chỉ miền để in (URL tải của GitHub mang chữ ký tạm trong query - không in).
fn host_of(url: &str) -> &str {
    url.strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .unwrap_or(url)
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Hợp đồng với khay: `check_json` ra đúng từng mẫu chung `testdata/hop-dong/` (khay đọc cùng các tệp này).
    #[test]
    fn hop_dong_json_khop_mau_chung() {
        let v = |s: &str| AppVersion::from_semver(s).unwrap_or_else(|| panic!("phiên bản {s}"));
        let url = "https://guard.tsumind.com/".to_string();
        let can = |behind| Gate::UpdateRequired {
            current: v("26.12.101"),
            latest: v("26.12.1501"),
            url: url.clone(),
            behind,
        };
        let m = Some((1_796_400_000, 1_797_004_800));
        let loi = Some("mạng: không kết nối được");
        for (ten, gate, manifest, error, sticky) in [
            ("vang", can(1), m, None, false),
            ("do", can(3), m, None, false),
            ("khoa-dinh", can(2), m, loi, true),
            (
                "moi-nhat",
                Gate::Current {
                    latest: Some(v("26.12.1501")),
                },
                m,
                None,
                false,
            ),
            ("khong-ro", Gate::Unknown, None, loi, false),
        ] {
            // Nhúng lúc dựng (chạy được cả bản dựng chéo trên Windows gốc, `scripts/test-windows.sh`).
            let text = match ten {
                "vang" => include_str!("../../../testdata/hop-dong/update-check-vang.json"),
                "do" => include_str!("../../../testdata/hop-dong/update-check-do.json"),
                "khoa-dinh" => {
                    include_str!("../../../testdata/hop-dong/update-check-khoa-dinh.json")
                }
                "moi-nhat" => include_str!("../../../testdata/hop-dong/update-check-moi-nhat.json"),
                "khong-ro" => include_str!("../../../testdata/hop-dong/update-check-khong-ro.json"),
                _ => panic!("chưa nhúng mẫu {ten}"),
            };
            let want: serde_json::Value =
                serde_json::from_str(text).unwrap_or_else(|_| panic!("đọc mẫu {ten}"));
            let got = check_json(
                "26.12.0101",
                "github",
                "windows",
                &gate,
                manifest,
                error,
                sticky,
            );
            assert_eq!(got, want, "mẫu {ten}");
            // CLI in đúng MỘT dòng (khay đọc dòng JSON cuối).
            assert!(!got.to_string().contains('\n'), "{ten}");
        }
    }

    #[test]
    fn khong_get_ngoai_update_hosts_ke_ca_http() {
        let a = agent(Duration::from_secs(1));
        for bad in [
            "https://evil.example/versions.json",
            "http://tsumind.com/x",
            "file:///etc/passwd",
        ] {
            let err = open(&a, bad, None, true).err().unwrap_or_default();
            assert!(err.contains("từ chối GET"), "{bad}: {err}");
        }
    }

    #[test]
    fn host_of_bo_query_va_duong_dan() {
        assert_eq!(
            host_of("https://release-assets.githubusercontent.com/a/b?sig=x"),
            "release-assets.githubusercontent.com"
        );
        assert_eq!(host_of("https://tsumind.com"), "tsumind.com");
    }

    /// Hợp đồng với khay: các dòng CLI in ra trùng mẫu chung (khay đọc cùng tệp - `update_gate::tests`).
    #[test]
    fn hop_dong_su_kien_cai_khop_mau_chung() {
        let want: Vec<serde_json::Value> =
            include_str!("../../../testdata/hop-dong/update-install-events.jsonl")
                .lines()
                .map(|l| serde_json::from_str(l).unwrap_or_default())
                .collect();
        let url = "https://guard.tsumind.com/";
        let got = vec![
            step_json(apply::Step::Verifying),
            step_json(apply::Step::Downloading {
                done: 0,
                total: 1000,
            }),
            step_json(apply::Step::Downloading {
                done: 1000,
                total: 1000,
            }),
            step_json(apply::Step::Verified),
            serde_json::json!({"event": "handoff"}),
            error_json("integrity", "SHA-256 của tệp tải về khác bản đã ký", url),
            serde_json::json!({"event": "current"}),
        ];
        assert_eq!(got, want);
        for v in &got {
            assert!(!v.to_string().contains('\n'));
        }
    }

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| (*x).to_string()).collect()
    }

    #[test]
    fn doi_so_install_va_finish_chat() {
        let o = InstallOpts::parse(&s(&["--progress-json", "--tray", "/opt/tsuguard-tray"]))
            .unwrap_or_default();
        assert!(o.progress_json && !o.download_only);
        assert_eq!(o.tray, Some(PathBuf::from("/opt/tsuguard-tray")));
        assert!(InstallOpts::parse(&s(&["--tray"])).is_err());
        assert!(InstallOpts::parse(&s(&["--la"])).is_err());
        // Khay chỉ đúng tên `tsuguard-tray`, đường dẫn tuyệt đối.
        assert!(valid_tray(Path::new(if cfg!(windows) {
            r"C:\P\tsuguard-tray.exe"
        } else {
            "/p/tsuguard-tray"
        })));
        assert!(!valid_tray(Path::new("tsuguard-tray")));
        assert!(!valid_tray(Path::new("/p/calc")));
        // finish: đủ bộ ba của bộ cài, hoặc đúng `shims\scoop.cmd`; khay lạ ⇒ từ chối.
        assert!(
            FinishOpts::parse(&s(&["--installer", "/x", "--sha256", "ab", "--size", "3"])).is_ok()
        );
        assert!(FinishOpts::parse(&s(&["--installer", "/x", "--sha256", "ab"])).is_err());
        assert!(FinishOpts::parse(&s(&["--scoop", r"C:\u\scoop\shims\scoop.cmd"])).is_ok());
        assert!(FinishOpts::parse(&s(&["--scoop", r"C:\evil.cmd"])).is_err());
        assert!(
            FinishOpts::parse(&s(&[
                "--scoop",
                r"C:\u\scoop\shims\scoop.cmd",
                "--tray",
                "/p/calc"
            ]))
            .is_err()
        );
        // Cài im lặng: đúng một cờ `/S` (NSIS theo người dùng - không cửa sổ, không UAC).
        let c = silent_installer(Path::new("setup.exe"));
        assert_eq!(
            c.get_args().collect::<Vec<_>>(),
            vec![std::ffi::OsStr::new("/S")]
        );
    }

    /// Ghi script qua tiến trình con (tránh ETXTBSY - xem `tests/common/mod.rs`).
    #[cfg(unix)]
    fn ghi_thuc_thi(path: &Path, body: &str) -> Result<(), String> {
        let mut child = std::process::Command::new("sh")
            .args(["-c", "cat > \"$1\" && chmod 700 \"$1\"", "sh"])
            .arg(path)
            .stdin(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| e.to_string())?;
        child
            .stdin
            .take()
            .ok_or("stdin")?
            .write_all(body.as_bytes())
            .map_err(|e| e.to_string())?;
        child
            .wait()
            .map_err(|e| e.to_string())?
            .success()
            .then_some(())
            .ok_or_else(|| "ghi".into())
    }

    #[cfg(unix)]
    fn cho_tep(p: &Path) -> Result<String, String> {
        for _ in 0..100 {
            if let Ok(t) = std::fs::read_to_string(p)
                && !t.is_empty()
            {
                return Ok(t);
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        Err(format!("không thấy {}", p.display()))
    }

    /// (a) phần cài: bộ cài đã kiểm chạy im lặng `/S` rồi khay mở lại `--resume`; bộ cài lỗi ⇒ `--update-failed`;
    /// bộ cài bị sửa hoặc ngoài thư mục tải ⇒ không chạy.
    #[cfg(unix)]
    #[test]
    fn a_cai_ngam_roi_mo_lai_khay() -> Result<(), String> {
        let root = std::env::temp_dir().join(format!("tsuguard-finish-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let dir = root.join("26.12.0201");
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let mark = root.join("da-cai");
        let setup = dir.join("tsuguard_26.12.0201_windows-x64-setup.exe");
        let body = format!("#!/bin/sh\nprintf '%s' \"$*\" > '{}'\n", mark.display());
        ghi_thuc_thi(&setup, &body)?;
        let tray_mark = root.join("khay");
        let tray = root.join("tsuguard-tray");
        ghi_thuc_thi(
            &tray,
            &format!(
                "#!/bin/sh\nprintf '%s' \"$*\" > '{}'\n",
                tray_mark.display()
            ),
        )?;
        let opts = |sha: String, inst: &Path| FinishOpts {
            installer: Some(inst.to_path_buf()),
            sha256: Some(sha),
            size: Some(body.len() as u64),
            scoop: None,
            tray: Some(tray.clone()),
        };
        let good = tsuguard_core::hash::sha256_hex(body.as_bytes());

        finish_with(&opts(good.clone(), &setup), &root)?;
        assert_eq!(cho_tep(&mark)?, "/S");
        relaunch(&tray, true);
        assert_eq!(cho_tep(&tray_mark)?, "--resume");
        let _ = std::fs::remove_file(&tray_mark);
        relaunch(&tray, false);
        assert_eq!(cho_tep(&tray_mark)?, "--update-failed");

        // SHA khác ⇒ không chạy.
        let _ = std::fs::remove_file(&mark);
        assert!(finish_with(&opts("0".repeat(64), &setup), &root).is_err());
        // Ngoài thư mục tải ⇒ không chạy.
        let other =
            std::env::temp_dir().join(format!("tsuguard-finish-ngoai-{}", std::process::id()));
        std::fs::create_dir_all(&other).map_err(|e| e.to_string())?;
        assert!(finish_with(&opts(good.clone(), &setup), &other).is_err());
        assert!(!mark.exists(), "bộ cài không được chạy");
        // Bộ cài thoát khác 0 ⇒ lỗi.
        let fail = dir.join("hong.exe");
        let fbody = "#!/bin/sh\nexit 3\n";
        ghi_thuc_thi(&fail, fbody)?;
        let o = FinishOpts {
            size: Some(fbody.len() as u64),
            ..opts(tsuguard_core::hash::sha256_hex(fbody.as_bytes()), &fail)
        };
        assert!(finish_with(&o, &root).is_err());
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&other);
        Ok(())
    }

    #[test]
    fn phien_ban_dung_doc_duoc_de_cong_ap() {
        // Phiên bản không theo khuôn YY.M.DDNN (vd. `0.1.0`) ⇒ `None` ⇒ cổng cập nhật tắt im lặng: bản phát hành không được rơi vào đó.
        if option_env!("TSUGUARD_GATE_TEST_VERSION").is_none() {
            assert!(build_version().is_some());
        }
    }
}
