//! S4 - theo dõi tệp trong các thư mục gốc dự án (`project_roots` của `config.toml` người dùng).
//!
//! - Mỗi thư mục một watch không đệ quy (inotify), bỏ thư mục nặng/sinh ra (`.git`, `node_modules`, `target`...); thư mục
//!   mới tạo được thêm ngay. Trần số watch để không làm cạn `max_user_watches` của máy.
//! - Gộp sự kiện: tệp chỉ được quét khi đã yên `quiet` (trình soạn thảo ghi nhiều lần).
//! - Quét tệp + ngữ cảnh git; CHỈ báo khi tệp nằm trong repo và **không** bị gitignore (R4), mức ≥ trung bình.

use crate::alert::Alert;
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::{Duration, Instant};
use tsuguard_core::finding::Severity;
use tsuguard_core::scan::Scanner;

const SKIP_DIRS: &[&str] = &[
    ".git",
    "node_modules",
    "target",
    ".venv",
    "venv",
    "__pycache__",
    ".next",
    ".cache",
    ".gradle",
    ".tox",
    ".mypy_cache",
    ".pytest_cache",
    ".turbo",
    ".svelte-kit",
];
const MAX_WATCHES: usize = 100_000;

pub struct FileWatch {
    watcher: RecommendedWatcher,
    rx: Receiver<notify::Result<Event>>,
    roots: Vec<PathBuf>,
    pending: HashMap<PathBuf, Instant>,
    quiet: Duration,
    pub watched: usize,
    pub errors: Vec<String>,
}

/// Chỉ xét phần đường dẫn BÊN DƯỚI thư mục gốc theo dõi (gốc có thể nằm dưới một thư mục tên `target`...).
fn skipped(roots: &[PathBuf], path: &Path) -> bool {
    let relative = roots
        .iter()
        .filter_map(|r| path.strip_prefix(r).ok())
        .min_by_key(|r| r.components().count());
    relative.is_none_or(|rel| {
        rel.components()
            .any(|c| SKIP_DIRS.iter().any(|s| c.as_os_str() == *s))
    })
}

impl FileWatch {
    pub fn new(roots: &[PathBuf], quiet: Duration) -> Result<Self, String> {
        let (tx, rx) = channel();
        let watcher = notify::recommended_watcher(move |event| {
            let _ = tx.send(event);
        })
        .map_err(|e| format!("không khởi tạo được theo dõi tệp: {e}"))?;
        let mut watch = Self {
            watcher,
            rx,
            roots: roots.to_vec(),
            pending: HashMap::new(),
            quiet,
            watched: 0,
            errors: Vec::new(),
        };
        for root in roots {
            if root.is_dir() {
                watch.add_tree(root);
            } else {
                watch
                    .errors
                    .push(format!("thư mục gốc không tồn tại: {}", root.display()));
            }
        }
        Ok(watch)
    }

    /// Thêm một gốc theo dõi NÔNG (ổ ngoài qua 9p/USB: duyệt hết cây lúc khởi động quá chậm). Thư mục mới tạo bên
    /// dưới vẫn được thêm như gốc thường.
    pub fn add_shallow(&mut self, dir: &Path, depth: usize, cap: usize) {
        if !self.roots.iter().any(|r| r == dir) {
            self.roots.push(dir.to_path_buf());
        }
        let walker = walkdir::WalkDir::new(dir)
            .max_depth(depth)
            .follow_links(false)
            .into_iter()
            .filter_entry(|e| {
                e.file_type().is_dir() && !SKIP_DIRS.iter().any(|s| e.file_name() == *s)
            });
        for entry in walker.flatten().take(cap) {
            if self.watched >= MAX_WATCHES {
                return;
            }
            match self
                .watcher
                .watch(entry.path(), RecursiveMode::NonRecursive)
            {
                Ok(()) => self.watched += 1,
                Err(e) => self.errors.push(format!("{}: {e}", entry.path().display())),
            }
        }
    }

    fn add_tree(&mut self, dir: &Path) {
        let walker = walkdir::WalkDir::new(dir)
            .max_open(tsuguard_core::MAX_OPEN_DIRS)
            .follow_links(false)
            .into_iter()
            .filter_entry(|e| {
                e.file_type().is_dir() && !SKIP_DIRS.iter().any(|s| e.file_name() == *s)
            });
        for entry in walker.flatten() {
            if self.watched >= MAX_WATCHES {
                self.errors.push(format!(
                    "đạt trần {MAX_WATCHES} thư mục theo dõi - phần còn lại của {} không được theo dõi",
                    dir.display()
                ));
                return;
            }
            match self
                .watcher
                .watch(entry.path(), RecursiveMode::NonRecursive)
            {
                Ok(()) => self.watched += 1,
                Err(e) => self.errors.push(format!("{}: {e}", entry.path().display())),
            }
        }
    }

    /// Chờ tối đa `wait`; trả các tệp đã yên đủ lâu để quét.
    pub fn poll(&mut self, wait: Duration) -> Vec<PathBuf> {
        let deadline = Instant::now() + wait;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            match self.rx.recv_timeout(left) {
                Ok(Ok(event)) => self.on_event(event),
                Ok(Err(e)) => self.errors.push(format!("theo dõi tệp: {e}")),
                Err(RecvTimeoutError::Timeout) => break,
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
        let now = Instant::now();
        let ready: Vec<PathBuf> = self
            .pending
            .iter()
            .filter(|(_, t)| now.duration_since(**t) >= self.quiet)
            .map(|(p, _)| p.clone())
            .collect();
        for path in &ready {
            self.pending.remove(path);
        }
        ready
    }

    fn on_event(&mut self, event: Event) {
        if !matches!(event.kind, EventKind::Create(_) | EventKind::Modify(_)) {
            return;
        }
        for path in event.paths {
            if skipped(&self.roots, &path) {
                continue;
            }
            if path.is_dir() {
                if matches!(
                    event.kind,
                    EventKind::Create(_) | EventKind::Modify(notify::event::ModifyKind::Name(_))
                ) {
                    self.add_tree(&path);
                }
            } else if path.is_file() {
                self.pending.insert(path, Instant::now());
            }
        }
    }
}

/// Quét một tệp vừa đổi; trả cảnh báo R4 (tệp trong repo, không bị gitignore, mức ≥ trung bình).
pub fn scan_file(scanner: &mut Scanner, path: &Path) -> Vec<Alert> {
    scan_file_checked(scanner, path).0
}

/// Như [`scan_file`], kèm cờ kết quả có đầy đủ không: `false` khi không đọc được tệp hoặc chưa hỏi được git, lúc đó
/// danh sách rỗng KHÔNG có nghĩa là tệp sạch.
pub fn scan_file_checked(scanner: &mut Scanner, path: &Path) -> (Vec<Alert>, bool) {
    let base = path.parent().unwrap_or(path);
    let config =
        crate::config::load_config(base, None).unwrap_or_else(|_| crate::config::user_config());
    scanner.set_config(config);
    let report = scanner.scan_dir(path);
    let complete = report.errors.is_empty()
        && !report
            .findings
            .iter()
            .any(|f| f.context.in_repo && f.context.ignored.is_none());
    let alerts = report
        .findings
        .iter()
        .filter(|f| f.context.in_repo && f.context.ignored == Some(false))
        .filter(|f| f.severity >= Severity::Medium)
        .map(|f| Alert::from_secret(f, path))
        .collect();
    (alerts, complete)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skips_heavy_dirs_and_debounces() -> Result<(), String> {
        // Gốc nằm dưới một thư mục tên `target`: không được vì thế mà bỏ hết.
        let root = std::env::temp_dir().join(format!(
            "tsuguard-watch-{}/target/projects",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        for d in ["src", "node_modules/pkg", "target/debug"] {
            std::fs::create_dir_all(root.join(d)).map_err(|e| e.to_string())?;
        }
        let mut watch = FileWatch::new(std::slice::from_ref(&root), Duration::from_millis(200))?;
        assert_eq!(watch.watched, 2, "chỉ gốc + src");
        std::fs::write(root.join("src/a.txt"), "1").map_err(|e| e.to_string())?;
        std::fs::write(root.join("src/a.txt"), "2").map_err(|e| e.to_string())?;
        // Thư mục mới tạo được theo dõi ngay.
        std::fs::create_dir_all(root.join("new")).map_err(|e| e.to_string())?;
        std::thread::sleep(Duration::from_millis(100));
        let mut ready = watch.poll(Duration::from_millis(50));
        std::fs::write(root.join("new/b.txt"), "x").map_err(|e| e.to_string())?;
        let started = Instant::now();
        while ready.len() < 2 && started.elapsed() < Duration::from_secs(5) {
            ready.extend(watch.poll(Duration::from_millis(100)));
        }
        ready.sort();
        assert_eq!(ready, vec![root.join("new/b.txt"), root.join("src/a.txt")]);
        assert!(watch.errors.is_empty(), "{:?}", watch.errors);
        Ok(())
    }
}
