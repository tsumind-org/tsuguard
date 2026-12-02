//! Daemon người dùng (P3). Một tiến trình, các luồng:
//!
//! - **S4**: theo dõi tệp ⇒ quét ⇒ cảnh báo R4.
//! - **S8**: tư thế máy định kỳ ⇒ ghi lịch sử (HMAC) ⇒ cảnh báo phát hiện mới, task đổi trạng thái, DLL hệ thống hỏng.
//! - **IPC**: Unix socket 600 (`status`, `alerts`).
//! - **Vòng chính**: SQLite (khử trùng lặp theo nơi) ⇒ khử trùng lặp theo vân tay ⇒ giới hạn tần suất ⇒ thông báo ⇒ ghi
//!   lịch sử kèm kênh đã báo (không tới được màn hình thì lịch sử là nơi giữ - không im lặng).
//!
//! Systemd `--user` giữ tiến trình sống (`Restart=on-failure`); xem `unit()`.

use crate::alert::Alert;
use crate::ipc::{self, Request};
use crate::keystore::HistoryAuth;
use crate::notifier::{Channel, Notifier};
use crate::queue::{Deduper, RateLimiter};
use crate::sensor8::{self, TaskWatch};
use crate::store::Store;
use crate::watch::{self, FileWatch};
use crate::{clipboard, consent};
use serde::Serialize;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};
use tsuguard_core::history::{self, Event};
use tsuguard_core::rules::Engine;
use tsuguard_core::scan::Scanner;
use tsuguard_core::secret::FingerprintKey;

const DEDUPE_WINDOW: Duration = Duration::from_secs(10 * 60);
const RATE_MAX: usize = 5;
const RATE_WINDOW: Duration = Duration::from_secs(60);
const QUIET: Duration = Duration::from_millis(300);
const MAX_ERRORS: usize = 20;

pub struct Options {
    pub roots: Vec<PathBuf>,
    /// `None` = tắt S8 (test).
    pub posture_every: Option<Duration>,
    /// S7 + S9 báo cáo tuần; `None` = tắt (test).
    pub audit_every: Option<Duration>,
    pub socket: PathBuf,
    pub store: PathBuf,
    pub history: PathBuf,
    pub fingerprint_key: PathBuf,
    pub auth: HistoryAuth,
    pub notifier: Notifier,
    pub stop: Arc<AtomicBool>,
    /// Tệp đồng ý (`consent.json`).
    pub consent: PathBuf,
    /// Nguồn đọc clipboard cho S6; `None` = máy không đọc được clipboard (S6 không chạy dù đã đồng ý).
    pub clipboard: Option<Box<dyn clipboard::Source>>,
}

#[derive(Debug, Default, Clone, Serialize)]
pub struct Status {
    pub version: &'static str,
    pub pid: u32,
    pub started: i64,
    pub roots: Vec<String>,
    pub watched_dirs: usize,
    pub key_backend: String,
    pub alerts_seen: u64,
    pub notifications: u64,
    pub suppressed: u64,
    pub notifier_restarts: usize,
    pub last_delivery: Option<String>,
    pub last_latency_ms: Option<u128>,
    pub last_posture: Option<i64>,
    pub last_posture_findings: Option<usize>,
    pub last_audit: Option<i64>,
    pub last_audit_items: Option<usize>,
    /// S6: `tắt (chưa đồng ý)` | `bật (<nguồn>)` | `đã đồng ý nhưng máy không đọc được clipboard`.
    pub clipboard: String,
    pub errors: Vec<String>,
}

type Shared = Arc<Mutex<Status>>;

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

fn push_error(status: &Shared, error: String) {
    let mut s = lock(status);
    s.errors.push(error);
    let excess = s.errors.len().saturating_sub(MAX_ERRORS);
    s.errors.drain(..excess);
}

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

pub fn run(options: Options) -> Result<(), String> {
    let Options {
        roots,
        posture_every,
        audit_every,
        socket,
        store,
        history: history_path,
        fingerprint_key,
        auth,
        mut notifier,
        stop,
        consent: consent_path,
        clipboard: clipboard_source,
    } = options;
    let store = Arc::new(Mutex::new(
        Store::open(&store).map_err(|e| format!("SQLite {}: {e}", store.display()))?,
    ));
    let auth = Arc::new(auth);
    let status: Shared = Arc::new(Mutex::new(Status {
        version: env!("CARGO_PKG_VERSION"),
        pid: std::process::id(),
        started: now(),
        roots: roots.iter().map(|r| r.display().to_string()).collect(),
        key_backend: auth.backend.label_vi().into(),
        ..Status::default()
    }));

    let consents = Arc::new(Mutex::new(consent::load(&consent_path)));
    let clip_enabled: clipboard::Enabled =
        Arc::new(AtomicBool::new(lock(&consents).clipboard_active()));
    let clip_source_name = clipboard_source.as_ref().map(|s| s.name().to_owned());
    set_clipboard_status(&status, &clip_enabled, clip_source_name.as_deref());

    // IPC trước: daemon thứ hai dừng ngay ở đây.
    let handler: ipc::Handler = {
        let consents = Arc::clone(&consents);
        let clip_enabled = Arc::clone(&clip_enabled);
        let clip_source_name = clip_source_name.clone();
        let status = Arc::clone(&status);
        let store = Arc::clone(&store);
        let auth = Arc::clone(&auth);
        let history_path = history_path.clone();
        Arc::new(move |request| match request {
            Request::Ping => serde_json::json!({ "pong": true }),
            Request::Status => serde_json::to_value(&*lock(&status)).unwrap_or_default(),
            Request::Alerts { limit } => match lock(&store).recent(limit.min(500)) {
                Ok(alerts) => serde_json::json!({ "alerts": alerts }),
                Err(e) => serde_json::json!({ "error": e.to_string() }),
            },
            Request::AddGitignore { id } => perform(
                UserAction::Gitignore,
                id,
                &store,
                &status,
                &auth,
                &history_path,
            ),
            Request::MarkFalsePositive { id } => perform(
                UserAction::FalsePositive,
                id,
                &store,
                &status,
                &auth,
                &history_path,
            ),
            Request::Consent => consent_reply(&lock(&consents), clip_source_name.is_some()),
            Request::SetConsent {
                sensor,
                granted,
                privacy_version,
            } => {
                let mut c = lock(&consents);
                let mut next = c.clone();
                let result = consent::apply(&mut next, &sensor, granted, privacy_version, now())
                    .and_then(|()| {
                        consent::save(&consent_path, &next)
                            .map_err(|e| format!("{}: {e}", consent_path.display()))
                    });
                let outcome = match &result {
                    Ok(()) if granted => "đã bật".to_owned(),
                    Ok(()) => "đã tắt".to_owned(),
                    Err(e) => format!("từ chối: {e}"),
                };
                audit(
                    "consent",
                    &consent_path.display().to_string(),
                    &format!("{sensor} (văn bản v{})", privacy_version.unwrap_or(0)),
                    &outcome,
                    &status,
                    &auth,
                    &history_path,
                );
                match result {
                    Ok(()) => {
                        *c = next;
                        clip_enabled.store(c.clipboard_active(), Ordering::Relaxed);
                        set_clipboard_status(&status, &clip_enabled, clip_source_name.as_deref());
                        let mut v = consent_reply(&c, clip_source_name.is_some());
                        v["ok"] = serde_json::json!(true);
                        v
                    }
                    Err(e) => serde_json::json!({ "error": e }),
                }
            }
        })
    };
    let ipc_thread = ipc::serve(&socket, handler, Arc::clone(&stop))
        .map_err(|e| format!("IPC {}: {e}", socket.display()))?;

    let (tx, rx) = channel::<Alert>();
    let mut threads = vec![ipc_thread];
    threads.push(spawn_s4(
        roots,
        fingerprint_key.clone(),
        tx.clone(),
        Arc::clone(&status),
        Arc::clone(&stop),
    )?);
    if let Some(every) = posture_every {
        threads.push(spawn_s8(
            every,
            history_path.clone(),
            Arc::clone(&auth),
            tx.clone(),
            Arc::clone(&status),
            Arc::clone(&stop),
        ));
    }
    if let Some(every) = audit_every {
        threads.push(spawn_s7(
            every,
            tx.clone(),
            Arc::clone(&status),
            Arc::clone(&stop),
        ));
    }
    if let Some(source) = clipboard_source {
        threads.push(spawn_s6(
            source,
            fingerprint_key,
            Arc::clone(&clip_enabled),
            tx.clone(),
            Arc::clone(&status),
            Arc::clone(&stop),
        )?);
    }
    drop(tx);

    if let Err(e) = notifier.warm_up() {
        push_error(&status, format!("khởi động toast: {e}"));
    }
    let mut dedupe = Deduper::new(DEDUPE_WINDOW);
    // Mỗi cảm biến một hạn mức: lượt S8 đầu (nhiều dấu hiệu cũ) không được nuốt cảnh báo secret S4 khẩn hơn.
    let mut limiters: HashMap<String, RateLimiter> = HashMap::new();
    while !stop.load(Ordering::Relaxed) {
        match rx.recv_timeout(Duration::from_secs(1)) {
            Ok(alert) => handle(
                &alert,
                &store,
                &status,
                &auth,
                &history_path,
                &mut dedupe,
                limiters
                    .entry(alert.sensor.clone())
                    .or_insert_with(|| RateLimiter::new(RATE_MAX, RATE_WINDOW)),
                &mut notifier,
            ),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
        let now_instant = Instant::now();
        for (sensor, limiter) in &mut limiters {
            if let Some(count) = limiter.take_summary(now_instant) {
                let summary = Alert::system(
                    &format!("summary|{sensor}|{}", now()),
                    "Tsu Guard: nhiều cảnh báo",
                    &format!(
                        "{count} cảnh báo {sensor} khác đã được gộp. Chạy `tsuguard agent alerts` để xem."
                    ),
                );
                deliver(&summary, &status, &auth, &history_path, &mut notifier, None);
            }
        }
    }
    stop.store(true, Ordering::Relaxed);
    for thread in threads {
        let _ = thread.join();
    }
    let _ = std::fs::remove_file(&socket);
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn handle(
    alert: &Alert,
    store: &Mutex<Store>,
    status: &Shared,
    auth: &HistoryAuth,
    history_path: &std::path::Path,
    dedupe: &mut Deduper,
    limiter: &mut RateLimiter,
    notifier: &mut Notifier,
) {
    let new = match lock(store).record(alert, now()) {
        Ok(new) => new,
        Err(e) => {
            push_error(status, format!("SQLite: {e}"));
            true
        }
    };
    if !new {
        return;
    }
    lock(status).alerts_seen += 1;
    let instant = Instant::now();
    let delivery = if !dedupe.first(&alert.key, instant) {
        "dedup"
    } else if !limiter.allow(instant) {
        lock(status).suppressed += 1;
        "suppressed"
    } else {
        return deliver(alert, status, auth, history_path, notifier, Some(store));
    };
    if let Err(e) = lock(store).set_delivery(alert, delivery) {
        push_error(status, format!("SQLite: {e}"));
    }
    record_alert(alert, delivery, status, auth, history_path);
}

fn deliver(
    alert: &Alert,
    status: &Shared,
    auth: &HistoryAuth,
    history_path: &std::path::Path,
    notifier: &mut Notifier,
    store: Option<&Mutex<Store>>,
) {
    let id = format!("{}-{}", now(), lock(status).notifications);
    let delivery = notifier.send(&id, alert);
    {
        let mut s = lock(status);
        if delivery.channel != Channel::None {
            s.notifications += 1;
        }
        s.notifier_restarts = notifier.restarts;
        s.last_delivery = Some(delivery.channel.as_str().into());
        s.last_latency_ms = Some(delivery.latency.as_millis());
    }
    for error in delivery.errors {
        push_error(status, error);
    }
    if let Some(store) = store
        && let Err(e) = lock(store).set_delivery(alert, delivery.channel.as_str())
    {
        push_error(status, format!("SQLite: {e}"));
    }
    record_alert(alert, delivery.channel.as_str(), status, auth, history_path);
}

#[derive(Clone, Copy)]
enum UserAction {
    Gitignore,
    FalsePositive,
}

impl UserAction {
    fn name(self) -> &'static str {
        match self {
            UserAction::Gitignore => "add_gitignore",
            UserAction::FalsePositive => "mark_false_positive",
        }
    }

    fn resolution(self) -> &'static str {
        match self {
            UserAction::Gitignore => "gitignored",
            UserAction::FalsePositive => "false_positive",
        }
    }
}

/// Lệnh ghi từ khay: lấy cảnh báo theo `id` (đường dẫn do S4 ghi, không từ client), thực hiện, đánh dấu đã xử lý,
/// ghi nhật ký kiểm toán vào lịch sử HMAC (cả khi bị từ chối).
fn perform(
    action: UserAction,
    id: i64,
    store: &Mutex<Store>,
    status: &Shared,
    auth: &HistoryAuth,
    history_path: &std::path::Path,
) -> serde_json::Value {
    let alert = match lock(store).get(id) {
        Ok(Some(alert)) => alert,
        Ok(None) => return serde_json::json!({ "error": "không có cảnh báo này" }),
        Err(e) => return serde_json::json!({ "error": format!("SQLite: {e}") }),
    };
    let Some(path) = alert
        .alert
        .path
        .clone()
        .filter(|_| alert.alert.sensor == "S4")
    else {
        return serde_json::json!({ "error": "chỉ áp dụng cho cảnh báo secret trong tệp (S4)" });
    };
    let result = match action {
        UserAction::Gitignore => crate::actions::add_gitignore(&path),
        UserAction::FalsePositive => crate::actions::mark_false_positive(&path, &alert.alert.key),
    };
    let (file, outcome, reply) = match &result {
        Ok(done) => {
            if let Err(e) = lock(store).resolve(id, action.resolution(), now()) {
                push_error(status, format!("SQLite: {e}"));
            }
            let outcome = match done.outcome {
                crate::actions::Outcome::Added => "đã thêm",
                crate::actions::Outcome::AlreadyPresent => "đã có sẵn",
            };
            (
                done.file.display().to_string(),
                outcome.to_owned(),
                serde_json::json!({ "ok": true, "result": done }),
            )
        }
        Err(e) => (
            String::new(),
            format!("từ chối: {e}"),
            serde_json::json!({ "error": e }),
        ),
    };
    let target = match action {
        UserAction::Gitignore => path,
        UserAction::FalsePositive => format!("vân tay {} ({path})", alert.alert.key),
    };
    audit(
        action.name(),
        &file,
        &target,
        &outcome,
        status,
        auth,
        history_path,
    );
    reply
}

/// Ghi một thao tác của người dùng vào nhật ký kiểm toán (lịch sử HMAC).
fn audit(
    action: &str,
    file: &str,
    target: &str,
    outcome: &str,
    status: &Shared,
    auth: &HistoryAuth,
    history_path: &std::path::Path,
) {
    let event = Event::Action {
        action: action.into(),
        file: file.into(),
        target: target.into(),
        outcome: outcome.into(),
    };
    match history::append_with(history_path, now(), &auth.auth(), |_| vec![event]) {
        Ok(appended) => {
            for error in appended.anchor_errors {
                push_error(status, format!("mốc neo: {error}"));
            }
        }
        Err(e) => push_error(status, format!("lịch sử: {e}")),
    }
}

fn consent_reply(c: &consent::Consents, available: bool) -> serde_json::Value {
    let mut v = c.to_json();
    v["clipboard"]["available"] = serde_json::json!(available);
    v
}

fn set_clipboard_status(status: &Shared, enabled: &AtomicBool, source: Option<&str>) {
    lock(status).clipboard = match (enabled.load(Ordering::Relaxed), source) {
        (false, _) => "tắt (chưa đồng ý)".into(),
        (true, Some(s)) => format!("bật ({s})"),
        (true, None) => "đã đồng ý nhưng máy không đọc được clipboard".into(),
    };
}

fn spawn_s6(
    source: Box<dyn clipboard::Source>,
    fingerprint_key: PathBuf,
    enabled: clipboard::Enabled,
    tx: Sender<Alert>,
    status: Shared,
    stop: Arc<AtomicBool>,
) -> Result<std::thread::JoinHandle<()>, String> {
    let (engine, _rule_errors) = Engine::builtin()?;
    let key = FingerprintKey::load_or_create(&fingerprint_key)
        .map_err(|e| format!("khoá vân tay: {e}"))?;
    let scanner = Scanner::new(engine, key, crate::config::user_config());
    Ok(std::thread::spawn(move || {
        clipboard::run_loop(
            source,
            &scanner,
            &enabled,
            &stop,
            &tx,
            clipboard::INTERVAL,
            |e| push_error(&status, e),
        );
    }))
}

fn record_alert(
    alert: &Alert,
    delivery: &str,
    status: &Shared,
    auth: &HistoryAuth,
    history_path: &std::path::Path,
) {
    let event = Event::Alert {
        sensor: alert.sensor.clone(),
        severity: alert.severity.clone(),
        title: alert.title.clone(),
        body: alert.body.clone(),
        location: alert.location.clone(),
        delivery: delivery.into(),
    };
    match history::append_with(history_path, now(), &auth.auth(), |_| vec![event]) {
        Ok(appended) => {
            for error in appended.anchor_errors {
                push_error(status, format!("mốc neo: {error}"));
            }
        }
        Err(e) => push_error(status, format!("lịch sử: {e}")),
    }
}

/// Ổ ngoài: độ sâu + số thư mục theo dõi tối đa mỗi ổ (S4).
const MOUNT_WATCH_DEPTH: usize = 3;
const MOUNT_WATCH_DIRS: usize = 2_000;

fn spawn_s4(
    roots: Vec<PathBuf>,
    fingerprint_key: PathBuf,
    tx: Sender<Alert>,
    status: Shared,
    stop: Arc<AtomicBool>,
) -> Result<std::thread::JoinHandle<()>, String> {
    let (engine, _rule_errors) = Engine::builtin()?;
    let key = FingerprintKey::load_or_create(&fingerprint_key)
        .map_err(|e| format!("khoá vân tay: {e}"))?;
    let mut scanner = Scanner::new(engine, key, crate::config::user_config());
    let mut watch = FileWatch::new(&roots, QUIET)?;
    {
        let mut s = lock(&status);
        s.watched_dirs = watch.watched;
    }
    for error in watch.errors.drain(..) {
        push_error(&status, error);
    }
    Ok(std::thread::spawn(move || {
        // Phase PD (a): theo dõi NÔNG ổ ngoài đang gắn lúc khởi động, trong luồng này để không chặn daemon (9p chậm).
        // Ổ gắn sau, hoặc chép bằng Explorer (không sinh inotify), do S7 định kỳ bắt.
        let mounts = crate::exposure::current_mounts();
        for m in &mounts {
            watch.add_shallow(&m.path, MOUNT_WATCH_DEPTH, MOUNT_WATCH_DIRS);
        }
        while !stop.load(Ordering::Relaxed) {
            for path in watch.poll(Duration::from_millis(250)) {
                if crate::exposure::on_mount(&mounts, &path).is_some() {
                    match crate::exposure::check_file(&path, true) {
                        Ok(Some(item)) => {
                            if tx.send(Alert::from_exposure(&item)).is_err() {
                                return;
                            }
                        }
                        Ok(None) => {}
                        Err(e) => push_error(&status, format!("{}: {e}", path.display())),
                    }
                    continue;
                }
                for alert in watch::scan_file(&mut scanner, &path) {
                    if tx.send(alert).is_err() {
                        return;
                    }
                }
            }
            for error in watch.errors.drain(..) {
                push_error(&status, error);
            }
            lock(&status).watched_dirs = watch.watched;
        }
    }))
}

fn spawn_s8(
    every: Duration,
    history_path: PathBuf,
    auth: Arc<HistoryAuth>,
    tx: Sender<Alert>,
    status: Shared,
    stop: Arc<AtomicBool>,
) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let mut tasks = TaskWatch::default();
        loop {
            match sensor8::run(sensor8::BaselineMode::CompareOrCreate) {
                Ok(run) => {
                    let mut alerts = tasks.update(&run);
                    match history::record_scan(
                        &history_path,
                        &run.findings,
                        &run.probe_errors,
                        now(),
                        &auth.auth(),
                    ) {
                        Ok(delta) => {
                            alerts.extend(delta.opened.iter().map(Alert::from_posture));
                            for f in &delta.resolved {
                                alerts.push(Alert::system(
                                    &format!("resolved|{}", f.id),
                                    "Tsu Guard: dấu hiệu đã hết",
                                    &format!("{}: {} không còn thấy", f.kind.label_vi(), f.subject),
                                ));
                            }
                            if let Some(history::Integrity::Broken { line, reason }) =
                                delta.integrity_before
                            {
                                alerts.push(Alert::system(
                                    &format!("history-broken|{line}|{reason}"),
                                    "Tsu Guard: LỊCH SỬ BỊ SỬA",
                                    &format!(
                                        "Dòng {line}: {reason}. Giữ nguyên tệp làm bằng chứng."
                                    ),
                                ));
                            }
                            for error in delta.anchor_errors {
                                push_error(&status, format!("mốc neo: {error}"));
                            }
                        }
                        Err(e) => push_error(&status, format!("lịch sử: {e}")),
                    }
                    {
                        let mut s = lock(&status);
                        s.last_posture = Some(now());
                        s.last_posture_findings = Some(run.findings.len());
                    }
                    for alert in alerts {
                        if tx.send(alert).is_err() {
                            return;
                        }
                    }
                }
                Err(e) => push_error(&status, format!("S8: {e}")),
            }
            let until = Instant::now() + every;
            while Instant::now() < until {
                if stop.load(Ordering::Relaxed) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(500));
            }
        }
    })
}

/// S7 + S9: báo cáo tuần. Tới hạn = báo cáo mới nhất cũ hơn `every` (đếm cả lần chạy tay `tsuguard audit`). Một thông báo
/// tóm tắt mỗi lần; chi tiết nằm trong tệp Markdown (600).
fn spawn_s7(
    every: Duration,
    tx: Sender<Alert>,
    status: Shared,
    stop: Arc<AtomicBool>,
) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let dir = crate::audit::reports_dir();
        loop {
            let due_at = crate::audit::last_report_time(&dir)
                .map_or(0, |t| t.saturating_add(every.as_secs() as i64));
            if now() >= due_at {
                let config = crate::config::user_config();
                let (opts, threshold) = crate::audit::default_options(&config);
                let mut scanner = tsuguard_core::rules::Engine::builtin()
                    .ok()
                    .zip(
                        FingerprintKey::load_or_create(
                            &crate::paths::data_dir().join("fingerprint.key"),
                        )
                        .ok(),
                    )
                    .map(|((engine, _), key)| {
                        tsuguard_core::scan::Scanner::new(engine, key, config)
                    });
                if scanner.is_none() {
                    push_error(
                        &status,
                        "S7: không mở được bộ quét/khoá vân tay - bỏ phần lịch sử git".into(),
                    );
                }
                let weekly = crate::audit::weekly(&opts, threshold, scanner.as_mut());
                let date = crate::audit::date_utc(now());
                let text = crate::audit::render_markdown(&weekly, &date);
                match crate::audit::write_report(&dir, &date, &text) {
                    Ok(path) => {
                        let high = weekly.count_at_least(tsuguard_core::ioc::Severity::High);
                        let total = weekly.all_items().count();
                        {
                            let mut s = lock(&status);
                            s.last_audit = Some(now());
                            s.last_audit_items = Some(total);
                        }
                        if total > 0 {
                            let mut alert = Alert::system(
                                &format!("audit|{date}"),
                                "Tsu Guard: báo cáo kiểm định kỳ",
                                &format!(
                                    "{total} mục ({high} cao/nghiêm trọng). Xem {}",
                                    path.display()
                                ),
                            );
                            alert.sensor = "S7".into();
                            if tx.send(alert).is_err() {
                                return;
                            }
                        }
                    }
                    Err(e) => push_error(&status, format!("S7: không ghi được báo cáo: {e}")),
                }
            }
            // Kiểm lại mỗi giờ (máy ngủ/thức làm lệch đồng hồ đơn điệu); dừng nhanh khi có lệnh dừng.
            let until = Instant::now() + Duration::from_secs(3600).min(every);
            while Instant::now() < until {
                if stop.load(Ordering::Relaxed) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(500));
            }
        }
    })
}

/// Unit systemd `--user`. Không chứa bí mật; `ExecStart` là đường dẫn tuyệt đối của chính tệp chạy.
pub fn unit(exe: &std::path::Path) -> String {
    format!(
        "[Unit]
Description=Tsu Guard - theo dõi secret và tư thế máy (chạy cục bộ)
Documentation=file://{doc}

[Service]
Type=simple
ExecStart={exe} daemon
Restart=on-failure
RestartSec=10
# Chỉ đọc máy; chỉ ghi dữ liệu của chính nó.
NoNewPrivileges=yes
PrivateTmp=yes
UMask=0077

[Install]
WantedBy=default.target
",
        exe = exe.display(),
        doc = "/usr/share/doc/tsuguard/README.md"
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_restarts_and_runs_daemon() {
        let unit = super::unit(std::path::Path::new("/opt/tsuguard/bin/tsuguard"));
        assert!(unit.contains("ExecStart=/opt/tsuguard/bin/tsuguard daemon\n"));
        assert!(unit.contains("Restart=on-failure"));
        assert!(unit.contains("UMask=0077"));
        assert!(unit.contains("WantedBy=default.target"));
    }
}
