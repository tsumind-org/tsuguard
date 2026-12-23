//! S7 - kiểm định kỳ (chỉ đọc): lịch sử git mọi repo trong thư mục dự án, quyền tệp bí mật, vị trí khoá ký (R3), dump
//! CSDL (R5), độ phủ `.gitignore`. Kết quả là [`AuditItem`] - chỉ đường dẫn + mô tả, **không bao giờ** chứa nội dung tệp
//! hay giá trị secret (tệp bí mật chỉ đọc siêu dữ liệu; tệp nghi khoá/dump chỉ đọc vài KB đầu để phân loại, không lưu).
//! Phần `gh` (repo public/private) bỏ qua ở chặng 1 (ADR-0002).

use std::io::Read;
use std::path::{Path, PathBuf};

use serde::Serialize;
use tsuguard_core::finding::Severity as ScanSeverity;
use tsuguard_core::ioc::Severity;
use tsuguard_core::scan::{Scanner, git_ignored, git_tracked, repo_root};

/// Thư mục không đi vào khi duyệt `~`: bộ nhớ đệm, phụ thuộc, sản phẩm build (to, không phải nơi người dùng để khoá).
const SKIP_DIRS: &[&str] = &[
    ".git",
    "node_modules",
    "target",
    ".cache",
    ".rustup",
    ".npm",
    ".pnpm-store",
    ".yarn",
    ".nvm",
    ".pub-cache",
    ".dart_tool",
    ".gradle",
    ".m2",
    ".vscode-server",
    ".cursor-server",
    "snap",
    ".venv",
    "venv",
    "__pycache__",
    "site-packages",
    ".next",
    "Trash",
];
/// Thư mục con của `~/.cargo` cần bỏ (registry/git rất to); `~/.cargo/credentials.toml` vẫn được kiểm.
const SKIP_CARGO: &[&str] = &["registry", "git", "bin"];
const MAX_DEPTH: usize = 10;
const MAX_ENTRIES: usize = 2_000_000;
const SNIFF_BYTES: usize = 64 * 1024;

/// Tệp bí mật đã biết (tương đối với `~`): chỉ kiểm quyền.
const KNOWN_SECRET_FILES: &[&str] = &[
    ".netrc",
    ".git-credentials",
    ".aws/credentials",
    ".config/gh/hosts.yml",
    ".cargo/credentials.toml",
    ".cargo/credentials",
    ".npmrc",
    ".pypirc",
    ".docker/config.json",
    ".pgpass",
    ".my.cnf",
];
/// Thư mục chứa bí mật phải là 700 (Windows: chỉ chủ sở hữu theo ACL).
#[cfg(unix)]
// TMNC-EXCEPTION: thư mục cấu hình cũ có thể còn bí mật ⇒ vẫn phải kiểm
const SECRET_DIRS: &[&str] = &[".ssh", ".gnupg", ".config/tsumind", ".config/tsudev"]; // TMNC-EXCEPTION: như trên
#[cfg(windows)]
const SECRET_DIRS: &[&str] = &[".ssh", ".gnupg", "AppData/Roaming/gnupg"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditKind {
    /// Secret trong lịch sử git (S7).
    RepoHistory,
    /// `.gitignore` không phủ mẫu tệp nhạy cảm.
    GitignoreGap,
    /// `url.<x>.insteadOf` viết lại remote mạng thành đường dẫn cục bộ (THREAT_MODEL T-T4).
    RemoteRewrite,
    /// Tệp/thư mục bí mật quyền quá rộng.
    SecretPermissions,
    /// Khoá ký/khoá riêng nằm ngoài kho an toàn (R3).
    SigningKey,
    /// Dump CSDL (R5).
    DatabaseDump,
    /// S9: thư mục build vượt ngưỡng (R7).
    BuildDir,
    /// S9: VHDX của WSL chưa sparse (R7).
    VhdxNotSparse,
    /// Secret trong cây làm việc của worktree phụ (`git worktree add`), tệp chưa gitignore (Phase PD b).
    WorktreeFile,
    /// Bí mật chép KHÔNG mã hoá ra ổ ngoài hoặc vào bản nén (Phase PD, `SECURITY_BASELINE` 12.2).
    UnencryptedCopy,
}

impl AuditKind {
    pub fn label_vi(self) -> &'static str {
        match self {
            AuditKind::RepoHistory => "secret trong lịch sử git",
            AuditKind::GitignoreGap => "`.gitignore` thiếu mẫu",
            AuditKind::RemoteRewrite => "remote bị viết lại (insteadOf)",
            AuditKind::SecretPermissions => "quyền tệp bí mật",
            AuditKind::SigningKey => "khoá ký/khoá riêng",
            AuditKind::DatabaseDump => "dump CSDL",
            AuditKind::BuildDir => "thư mục build lớn",
            AuditKind::VhdxNotSparse => "VHDX WSL chưa sparse",
            AuditKind::UnencryptedCopy => "bí mật chép không mã hoá",
            AuditKind::WorktreeFile => "secret trong worktree phụ",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AuditItem {
    pub kind: AuditKind,
    pub severity: Severity,
    /// Đường dẫn (hoặc repo) liên quan.
    pub subject: String,
    pub detail: String,
    /// Lệnh gợi ý - Tsu Guard KHÔNG tự chạy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggestion: Option<String>,
}

#[derive(Debug, Default, Serialize)]
pub struct AuditReport {
    pub items: Vec<AuditItem>,
    pub errors: Vec<String>,
    pub repos: Vec<String>,
    pub entries_seen: usize,
    /// Bỏ qua có chủ đích (vd. phần `gh` ở chặng 1).
    pub skipped: Vec<String>,
    /// Tệp/thư mục chỉ có trên đám mây (OneDrive, Phone Link `CrossDevice`...): không mở, không đi vào - mở là Windows
    /// tải về qua mạng ([`tsuguard_core::cloud`]).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cloud_only: Vec<String>,
}

pub struct AuditOptions {
    pub home: PathBuf,
    /// Thư mục gốc chứa repo (mặc định `~/projects`).
    pub roots: Vec<PathBuf>,
    /// Kho an toàn cho khoá (ngoài `~/.ssh`, `~/.gnupg`).
    pub safe_dirs: Vec<PathBuf>,
    /// Quét lịch sử git (chậm nhất); tắt bằng `--no-history`.
    pub history: bool,
    /// Ổ ngoài/ổ rời cần duyệt tìm bí mật chép không mã hoá (mặc định: [`crate::exposure::current_mounts`]).
    pub mounts: Vec<crate::exposure::Mount>,
}

impl AuditOptions {
    fn is_safe(&self, path: &Path) -> bool {
        // Kho do công cụ tự quản (không phải nơi người dùng tự để khoá): kho chứng thư .NET, CA của mitmproxy.
        let defaults = [
            self.home.join(".ssh"),
            self.home.join(".gnupg"),
            self.home.join(".dotnet/corefx/cryptography"),
            self.home.join(".mitmproxy"),
        ];
        defaults
            .iter()
            .chain(self.safe_dirs.iter())
            .any(|d| path.starts_with(d))
    }
}

/// Chạy S7 phần duyệt tệp + `.gitignore` (lịch sử git chạy trong [`weekly`], cần bộ quét có khoá vân tay).
pub fn run(opts: &AuditOptions) -> AuditReport {
    let mut report = AuditReport {
        skipped: vec![
            "trạng thái public/private của repo qua `gh` - bỏ qua ở chặng 1 (ADR-0002)".into(),
        ],
        ..Default::default()
    };
    let repos = find_repos(&opts.roots, &mut report.errors);
    report.repos = repos.iter().map(|r| r.display().to_string()).collect();
    walk_home(opts, &mut report);
    crate::exposure::scan_mounts(
        &opts.mounts,
        &mut report.items,
        &mut report.errors,
        &mut report.cloud_only,
    );
    check_known_secrets(opts, &mut report);
    if let Some(first) = report.cloud_only.first() {
        report.skipped.push(format!(
            "{} tệp/thư mục chỉ có trên đám mây (OneDrive, Phone Link...) - không đọc để khỏi tải về qua mạng (vd. {first})",
            report.cloud_only.len()
        ));
    }
    for repo in &repos {
        gitignore_gaps(repo, &mut report.items);
        insteadof_rewrites(repo, &mut report.items);
    }
    report.items.sort_by(|a, b| {
        b.severity
            .cmp(&a.severity)
            .then(a.kind.cmp(&b.kind))
            .then(a.subject.cmp(&b.subject))
    });
    report
}

/// Repo git dưới các gốc (độ sâu ≤ 3, không đi vào repo con).
pub fn find_repos(roots: &[PathBuf], errors: &mut Vec<String>) -> Vec<PathBuf> {
    let mut repos = Vec::new();
    for root in roots {
        if !root.is_dir() {
            errors.push(format!("không có thư mục dự án {}", root.display()));
            continue;
        }
        let mut walker = walkdir::WalkDir::new(root).max_depth(3).into_iter();
        while let Some(entry) = walker.next() {
            let Ok(entry) = entry else { continue };
            if !entry.file_type().is_dir() {
                continue;
            }
            let name = entry.file_name().to_string_lossy();
            if SKIP_DIRS.contains(&name.as_ref()) {
                walker.skip_current_dir();
                continue;
            }
            if entry.path().join(".git").exists() {
                repos.push(entry.path().to_path_buf());
                walker.skip_current_dir();
            }
        }
    }
    repos.sort();
    repos
}

fn walk_home(opts: &AuditOptions, report: &mut AuditReport) {
    let cargo = opts.home.join(".cargo");
    let mut walker = walkdir::WalkDir::new(&opts.home)
        .max_depth(MAX_DEPTH)
        .follow_links(false)
        .into_iter();
    while let Some(entry) = walker.next() {
        let Ok(entry) = entry else { continue };
        report.entries_seen += 1;
        if report.entries_seen > MAX_ENTRIES {
            report.errors.push(format!(
                "dừng duyệt {} sau {MAX_ENTRIES} mục (giới hạn)",
                opts.home.display()
            ));
            return;
        }
        let path = entry.path();
        let name = entry.file_name().to_string_lossy();
        if entry.depth() > 0
            && entry
                .metadata()
                .is_ok_and(|m| tsuguard_core::cloud::is_cloud_only(&m))
        {
            report.cloud_only.push(path.display().to_string());
            if entry.file_type().is_dir() {
                walker.skip_current_dir();
            }
            continue;
        }
        if entry.file_type().is_dir() {
            let skip = SKIP_DIRS.contains(&name.as_ref())
                || (path.parent() == Some(cargo.as_path()) && SKIP_CARGO.contains(&name.as_ref()))
                || (name == "share" && path.parent().is_some_and(|p| p.ends_with(".local")));
            if skip && entry.depth() > 0 {
                walker.skip_current_dir();
            }
            continue;
        }
        if !entry.file_type().is_file() {
            continue;
        }
        let lower = name.to_lowercase();
        if let Some(what) = signing_key_kind(&lower, path).filter(|_| !is_test_fixture(path)) {
            signing_key_item(opts, path, what, &mut report.items);
        } else if let Some(what) = dump_kind(&lower, path) {
            dump_item(path, what, &mut report.items);
        } else if is_env_file(&lower) {
            permissions_item(path, "tệp .env", &mut report.items);
        } else if crate::exposure::archive_name(&lower) {
            match crate::exposure::check_file(path, false) {
                Ok(Some(item)) => report.items.push(item),
                Ok(None) => {}
                Err(e) => report.errors.push(format!("{}: {e}", path.display())),
            }
        }
    }
}

/// Khoá mẫu trong dữ liệu test của SDK/thư viện (vd. `flutter_tools/test/data/.../dummy-key.pem`): không phải khoá thật.
pub fn is_test_fixture(path: &Path) -> bool {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let fake_name = ["dummy", "example", "sample", "fake", "test"]
        .iter()
        .any(|w| name.contains(w));
    let test_dir = path.components().any(|c| {
        matches!(
            c.as_os_str().to_string_lossy().to_lowercase().as_str(),
            "test" | "tests" | "testdata" | "test_data" | "fixtures" | "__fixtures__" | "testing"
        )
    });
    fake_name || test_dir
}

pub(crate) fn is_env_file(lower: &str) -> bool {
    let env = lower == ".env"
        || lower.starts_with(".env.")
        || lower.ends_with(".env")
        || lower == ".dev.vars";
    let sample = ["example", "sample", "template", "dist", "defaults"]
        .iter()
        .any(|s| lower.ends_with(s));
    env && !sample
}

/// Đọc tối đa `SNIFF_BYTES` byte đầu (không theo symlink - người gọi đã lọc tệp thường).
fn sniff(path: &Path) -> Vec<u8> {
    let mut buf = Vec::new();
    if tsuguard_core::cloud::path_is_cloud_only(path) {
        return buf;
    }
    if let Ok(file) = std::fs::File::open(path) {
        let _ = file.take(SNIFF_BYTES as u64).read_to_end(&mut buf);
    }
    buf
}

/// Loại khoá theo tên tệp, hoặc theo nội dung với đuôi mơ hồ (`.key`, `.pem`, `.asc`...). `None` = không phải khoá.
pub fn signing_key_kind(lower: &str, path: &Path) -> Option<&'static str> {
    if lower == "debug.keystore" {
        return None; // khoá debug Android công khai, không phải bí mật
    }
    if matches!(
        lower,
        "id_rsa" | "id_ecdsa" | "id_ed25519" | "id_dsa" | "id_ecdsa_sk" | "id_ed25519_sk"
    ) {
        return Some("khoá SSH riêng");
    }
    let ext = lower.rsplit_once('.').map(|(_, e)| e).unwrap_or("");
    match ext {
        "jks" | "keystore" => return Some("kho khoá Java/Android"),
        "p12" | "pfx" => return Some("chứng thư + khoá riêng PKCS#12"),
        "snk" => return Some("khoá ký .NET"),
        _ => {}
    }
    let ambiguous = matches!(ext, "key" | "pem" | "asc" | "gpg" | "sec" | "minisign")
        || lower == "updater.key"
        || lower.ends_with(".key.txt");
    if !ambiguous {
        return None;
    }
    let head = sniff(path);
    let text = String::from_utf8_lossy(&head[..head.len().min(4096)]);
    if text.contains("BEGIN PGP PRIVATE KEY BLOCK") {
        Some("khoá GPG riêng")
    } else if text.contains("PRIVATE KEY-----") {
        Some("khoá riêng PEM")
    } else if text.contains("minisign encrypted secret key")
        || text.contains("rsign encrypted secret key")
        || text.contains("minisign secret key")
        // khoá updater Tauri = base64 của văn bản minisign "untrusted comment: ..."
        || text.trim_start().starts_with("dW50cnVzdGVkIGNvbW1lbnQ6")
    {
        Some("khoá ký minisign/updater")
    } else {
        None
    }
}

fn signing_key_item(opts: &AuditOptions, path: &Path, what: &str, items: &mut Vec<AuditItem>) {
    let shown = path.display().to_string();
    if let Some((root, rel)) = in_repo(path) {
        if git_tracked(&root, &rel) {
            items.push(AuditItem {
                kind: AuditKind::SigningKey,
                severity: Severity::Critical,
                subject: shown.clone(),
                detail: format!(
                    "{what} ĐANG ĐƯỢC GIT THEO DÕI trong {} - coi như đã lộ, thu hồi/xoay khoá",
                    root.display()
                ),
                suggestion: Some(format!(
                    "git -C {} rm --cached -- {rel}   # rồi xoay khoá",
                    sh_quote(&root.display().to_string())
                )),
            });
        } else if !git_ignored(&root, &rel) {
            items.push(AuditItem {
                kind: AuditKind::SigningKey,
                severity: Severity::High,
                subject: shown.clone(),
                detail: format!(
                    "{what} trong repo {} và KHÔNG bị gitignore - một `git add .` là lộ",
                    root.display()
                ),
                suggestion: Some(
                    "chuyển khoá ra kho an toàn (ngoài repo) hoặc thêm vào .gitignore".into(),
                ),
            });
        }
    }
    if !opts.is_safe(path)
        && !items
            .iter()
            .any(|i| i.subject == shown && i.kind == AuditKind::SigningKey)
    {
        items.push(AuditItem {
            kind: AuditKind::SigningKey,
            severity: Severity::High,
            subject: shown.clone(),
            detail: format!("{what} nằm ngoài kho an toàn (~/.ssh, ~/.gnupg, [audit] safe_dirs)"),
            suggestion: Some("chuyển vào kho an toàn (thư mục 700, tệp 600) hoặc khai thư mục này ở [audit] safe_dirs".into()),
        });
    }
    permissions_item(path, what, items);
}

/// Dump CSDL: đuôi rõ ràng, hoặc `.sql` có dấu hiệu dump (dữ liệu, không chỉ schema/migration).
pub fn dump_kind(lower: &str, path: &Path) -> Option<&'static str> {
    if [
        ".dump", ".pgdump", ".sql.gz", ".sql.zst", ".sql.xz", ".sql.bz2", ".bson.gz",
    ]
    .iter()
    .any(|e| lower.ends_with(e))
    {
        return Some("tệp dump CSDL");
    }
    if !lower.ends_with(".sql") {
        return None;
    }
    let head = sniff(path);
    let text = String::from_utf8_lossy(&head);
    let marker = text.contains("-- PostgreSQL database dump")
        || text.contains("-- MySQL dump")
        || text.contains("-- MariaDB dump")
        || text.contains("-- Dumping data for table")
        || (text.contains("COPY ") && text.contains("FROM stdin;"))
        || (text.matches("INSERT INTO").count() >= 20 && !in_migrations(path));
    marker.then_some("dump SQL có dữ liệu")
}

/// Migration/seed có `INSERT` là dữ liệu mẫu có chủ đích; chỉ coi là dump khi có tiêu đề dump rõ ràng.
fn in_migrations(path: &Path) -> bool {
    path.components().any(|c| {
        matches!(
            c.as_os_str().to_string_lossy().to_lowercase().as_str(),
            "migrations" | "migration" | "migrate" | "seeds" | "seed" | "seeders" | "fixtures"
        )
    })
}

fn dump_item(path: &Path, what: &str, items: &mut Vec<AuditItem>) {
    let shown = path.display().to_string();
    let (severity, detail) = match in_repo(path) {
        Some((root, rel)) if git_tracked(&root, &rel) => (
            Severity::Critical,
            format!(
                "{what} ĐANG ĐƯỢC GIT THEO DÕI trong {} - dữ liệu thật có thể đã lộ",
                root.display()
            ),
        ),
        Some((root, rel)) if !git_ignored(&root, &rel) => (
            Severity::High,
            format!("{what} trong repo {} và KHÔNG bị gitignore", root.display()),
        ),
        _ => (
            Severity::Medium,
            format!(
                "{what} nằm trên máy - nếu chứa dữ liệu thật: mã hoá (age) hoặc xoá khi xong việc"
            ),
        ),
    };
    items.push(AuditItem {
        kind: AuditKind::DatabaseDump,
        severity,
        subject: shown.clone(),
        detail,
        suggestion: Some(format!(
            "age -p -o {0}.age {0} && shred -u {0}",
            sh_quote(&shown)
        )),
    });
    permissions_item(path, what, items);
}

fn in_repo(path: &Path) -> Option<(PathBuf, String)> {
    let root = repo_root(path.parent()?)?;
    let rel = match path.strip_prefix(&root) {
        Ok(rel) => rel.to_path_buf(),
        // Windows: đường dẫn quét có thể mang tên ngắn 8.3 (`C:\Users\RUNNER~1\...` từ %TEMP%) còn git trả tên dài ⇒ so trên
        // bản đã chuẩn hoá (như `scan`), nếu không tệp bị git theo dõi sẽ bị xếp nhầm thành "ngoài repo" (CI Windows 03/12/2026).
        Err(_) => {
            let path = std::fs::canonicalize(path).ok()?;
            let root = std::fs::canonicalize(&root).ok()?;
            path.strip_prefix(&root).ok()?.to_path_buf()
        }
    };
    Some((root, rel.to_string_lossy().replace('\\', "/")))
}

/// Tệp bí mật nhóm/người khác đọc được ⇒ cao. Unix: mode (NTFS qua `/mnt/*` bỏ qua chmod - khi đó báo vị trí sai);
/// Windows: DACL cho nhóm rộng đọc (ADR-0012).
fn permissions_item(path: &Path, what: &str, items: &mut Vec<AuditItem>) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let Ok(meta) = std::fs::symlink_metadata(path) else {
            return;
        };
        let mode = meta.permissions().mode() & 0o777;
        if mode & 0o077 != 0 {
            let shown = path.display().to_string();
            items.push(AuditItem {
                kind: AuditKind::SecretPermissions,
                severity: Severity::High,
                subject: shown.clone(),
                detail: format!("{what} có quyền {mode:o} (người khác đọc được) - cần 600"),
                suggestion: Some(format!("chmod 600 {}", sh_quote(&shown))),
            });
        }
    }
    #[cfg(windows)]
    if let Some(item) = acl_item(path, what, Severity::High) {
        items.push(item);
    }
    #[cfg(not(any(unix, windows)))]
    let _ = (path, what, items);
}

/// Windows: nhóm rộng (Everyone, Users...) đọc được theo DACL ⇒ mục cảnh báo. Không đọc được ACL ⇒ im lặng (như
/// `symlink_metadata` lỗi ở nhánh Unix).
#[cfg(windows)]
fn acl_item(path: &Path, what: &str, severity: Severity) -> Option<AuditItem> {
    let readers = tsuguard_winacl::broad_readers_of(path).ok()?;
    if readers.is_empty() {
        return None;
    }
    let shown = path.display().to_string();
    Some(AuditItem {
        kind: AuditKind::SecretPermissions,
        severity,
        subject: shown.clone(),
        detail: format!(
            "{what} cho nhóm {} đọc được (ACL) - cần chỉ chủ sở hữu",
            readers.join(", ")
        ),
        // cmd.exe; PowerShell thay `%USERNAME%` bằng `$env:USERNAME`. Tsu Guard không tự sửa ACL.
        suggestion: Some(format!(
            "icacls \"{shown}\" /inheritance:r /grant:r \"%USERNAME%:F\""
        )),
    })
}

fn check_known_secrets(opts: &AuditOptions, report: &mut AuditReport) {
    for rel in KNOWN_SECRET_FILES {
        let path = opts.home.join(rel);
        if path.is_file() {
            permissions_item(&path, "tệp thông tin xác thực", &mut report.items);
        }
    }
    #[cfg(unix)]
    for rel in SECRET_DIRS {
        use std::os::unix::fs::PermissionsExt;
        let dir = opts.home.join(rel);
        let Ok(meta) = std::fs::symlink_metadata(&dir) else {
            continue;
        };
        let mode = meta.permissions().mode() & 0o777;
        if meta.is_dir() && mode & 0o077 != 0 {
            let shown = dir.display().to_string();
            report.items.push(AuditItem {
                kind: AuditKind::SecretPermissions,
                severity: Severity::Medium,
                subject: shown.clone(),
                detail: format!("thư mục chứa bí mật có quyền {mode:o} - cần 700"),
                suggestion: Some(format!("chmod 700 {}", sh_quote(&shown))),
            });
        }
    }
    #[cfg(windows)]
    for rel in SECRET_DIRS {
        let dir = opts.home.join(rel);
        if dir.is_dir()
            && let Some(item) = acl_item(&dir, "thư mục chứa bí mật", Severity::Medium)
        {
            report.items.push(item);
        }
    }
}

/// Mẫu tệp nhạy cảm mà mỗi repo nên gitignore (đường dẫn thử, không cần tồn tại).
const GITIGNORE_PROBES: &[(&str, &str)] = &[
    (".env", ".env"),
    (".env.local", ".env.*"),
    (".dev.vars", ".dev.vars"),
    ("tsuguard-probe.pem", "*.pem"),
    ("tsuguard-probe.key", "*.key"),
    ("tsuguard-probe.jks", "*.jks / *.keystore"),
    ("tsuguard-probe.p12", "*.p12 / *.pfx"),
    ("tsuguard-probe.dump", "*.dump"),
    ("tsuguard-probe.sql.gz", "*.sql.gz"),
];

fn gitignore_gaps(repo: &Path, items: &mut Vec<AuditItem>) {
    let missing: Vec<&str> = GITIGNORE_PROBES
        .iter()
        .filter(|(probe, _)| !git_ignored(repo, probe))
        .map(|(_, pattern)| *pattern)
        .collect();
    if missing.is_empty() {
        return;
    }
    let env_missing = missing.first() == Some(&".env");
    items.push(AuditItem {
        kind: AuditKind::GitignoreGap,
        severity: if env_missing {
            Severity::Medium
        } else {
            Severity::Low
        },
        subject: repo.display().to_string(),
        detail: format!("`.gitignore` chưa phủ: {}", missing.join(", ")),
        suggestion: Some(
            "thêm các mẫu trên vào .gitignore (xem bộ quy ước GITIGNORE_POLICY.md)".into(),
        ),
    });
}

fn is_network_url(u: &str) -> bool {
    (u.contains("://") && !u.starts_with("file://")) || (u.contains('@') && u.contains(':'))
}

/// Cặp `(khoá, giá trị)` từ `git config --get-regexp`: `url.<thay>.insteadof <tiền tố>` mà tiền tố là URL mạng còn `<thay>`
/// là đường dẫn cục bộ ⇒ pre-push sẽ thấy remote "cục bộ" và hạ mức (T-T4).
pub fn local_rewrites(config_lines: &str) -> Vec<(String, String)> {
    config_lines
        .lines()
        .filter_map(|line| {
            let (key, prefix) = line.split_once(' ')?;
            let lower = key.to_lowercase();
            let base = lower.strip_prefix("url.").and_then(|r| {
                r.strip_suffix(".insteadof")
                    .or_else(|| r.strip_suffix(".pushinsteadof"))
            })?;
            let base = &key[4..4 + base.len()];
            (is_network_url(prefix.trim()) && !is_network_url(base))
                .then(|| (base.to_owned(), prefix.trim().to_owned()))
        })
        .collect()
}

fn insteadof_rewrites(repo: &Path, items: &mut Vec<AuditItem>) {
    let Ok(out) = std::process::Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["config", "--get-regexp", r"^url\..*\.(push)?insteadof$"])
        .output()
    else {
        return;
    };
    for (base, prefix) in local_rewrites(&String::from_utf8_lossy(&out.stdout)) {
        items.push(AuditItem {
            kind: AuditKind::RemoteRewrite,
            severity: Severity::Medium,
            subject: repo.display().to_string(),
            detail: format!("remote mạng `{prefix}` bị viết lại thành đường dẫn cục bộ `{base}` - cổng pre-push sẽ coi là cục bộ"),
            suggestion: Some(format!(
                "git -C {} config --show-origin --get-regexp '^url\\.'   # gỡ nếu không phải bạn đặt",
                sh_quote(&repo.display().to_string())
            )),
        });
    }
}

fn history(repo: &Path, scanner: &Scanner, report: &mut AuditReport) {
    match scanner.scan_history(repo, true) {
        Ok(found) => {
            let serious: Vec<_> = found
                .findings
                .iter()
                .filter(|f| f.severity >= ScanSeverity::Medium)
                .collect();
            if serious.is_empty() {
                return;
            }
            let worst = serious
                .iter()
                .map(|f| f.severity)
                .max()
                .unwrap_or(ScanSeverity::Medium);
            let mut where_: Vec<String> = serious
                .iter()
                .take(5)
                .map(|f| {
                    let commit = f
                        .commit
                        .as_deref()
                        .map(|c| &c[..c.len().min(10)])
                        .unwrap_or("?");
                    format!("{} ({} @ {commit})", f.path, f.rule)
                })
                .collect();
            if serious.len() > 5 {
                where_.push(format!("… và {} chỗ khác", serious.len() - 5));
            }
            report.items.push(AuditItem {
                kind: AuditKind::RepoHistory,
                severity: match worst {
                    ScanSeverity::Critical => Severity::Critical,
                    ScanSeverity::High => Severity::High,
                    _ => Severity::Medium,
                },
                subject: repo.display().to_string(),
                detail: format!("{} phát hiện trong lịch sử: {}", serious.len(), where_.join("; ")),
                suggestion: Some(format!(
                    "tsuguard scan --history --all {}   # xem chi tiết (đã che); secret thật ⇒ thu hồi trước, không tự xoá lịch sử",
                    sh_quote(&repo.display().to_string())
                )),
            });
        }
        Err(e) => report
            .errors
            .push(format!("lịch sử {}: {e}", repo.display())),
    }
}

/// Worktree PHỤ của `repo` (bỏ worktree chính, bản `prunable`/đã mất thư mục). Worktree hay bị quên và có thể nằm ngoài
/// `project_roots` (sự cố `ubnd-wt-*`: token trong tài liệu/test của worktree).
pub fn linked_worktrees(repo: &Path) -> Vec<PathBuf> {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(repo)
        .args([
            "-c",
            "core.fsmonitor=false",
            "worktree",
            "list",
            "--porcelain",
        ])
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output();
    match out {
        Ok(o) if o.status.success() => parse_worktrees(&String::from_utf8_lossy(&o.stdout))
            .into_iter()
            .filter(|p| p.is_dir())
            .collect(),
        _ => Vec::new(),
    }
}

/// Phân tích `git worktree list --porcelain`: khối đầu là worktree chính (bỏ), khối `bare`/`prunable` bỏ.
/// Git for Windows in `C:/a/b` ⇒ dựng lại theo thành phần để có dấu phân cách gốc (`C:\a\b`), khớp đường dẫn khác.
pub fn parse_worktrees(text: &str) -> Vec<PathBuf> {
    text.split("\n\n")
        .filter(|b| !b.trim().is_empty())
        .skip(1)
        .filter(|b| !b.lines().any(|l| l == "bare" || l.starts_with("prunable")))
        .filter_map(|b| {
            b.lines()
                .find_map(|l| l.strip_prefix("worktree "))
                .map(|p| Path::new(p).components().collect::<PathBuf>())
        })
        .collect()
}

/// Tệp/thư mục tài liệu hoặc test (nơi token hay bị dán vào - mô tả cho người đọc báo cáo).
fn doc_or_test(path: &str) -> bool {
    let p = path.to_lowercase();
    p.ends_with(".md")
        || p.ends_with(".txt")
        || p.split('/').any(|c| {
            matches!(
                c,
                "docs" | "doc" | "test" | "tests" | "spec" | "__tests__" | "e2e" | "logs"
            )
        })
}

fn worktree_files(wt: &Path, scanner: &mut Scanner, report: &mut AuditReport) {
    match crate::config::load_config(wt, None) {
        Ok(config) => scanner.set_config(config),
        Err(e) => {
            report
                .errors
                .push(format!("cấu hình {}: {e}", wt.display()));
            return;
        }
    }
    let found = scanner.scan_dir(wt);
    let serious: Vec<_> = found
        .findings
        .iter()
        .filter(|f| f.severity >= ScanSeverity::Medium && f.context.ignored != Some(true))
        .collect();
    if serious.is_empty() {
        return;
    }
    let worst = serious
        .iter()
        .map(|f| f.severity)
        .max()
        .unwrap_or(ScanSeverity::Medium);
    let docs = serious.iter().filter(|f| doc_or_test(&f.path)).count();
    let mut where_: Vec<String> = serious
        .iter()
        .take(5)
        .map(|f| format!("{}:{} ({})", f.path, f.line, f.rule))
        .collect();
    if serious.len() > 5 {
        where_.push(format!("… và {} chỗ khác", serious.len() - 5));
    }
    report.items.push(AuditItem {
        kind: AuditKind::WorktreeFile,
        severity: match worst {
            ScanSeverity::Critical => Severity::Critical,
            ScanSeverity::High => Severity::High,
            _ => Severity::Medium,
        },
        subject: wt.display().to_string(),
        detail: format!(
            "{} phát hiện trong cây làm việc chưa gitignore ({docs} trong tài liệu/test): {}",
            serious.len(),
            where_.join("; ")
        ),
        suggestion: Some(format!(
            "tsuguard scan {}   # xem chi tiết (đã che); secret thật ⇒ thu hồi trước, rồi xoá khỏi tệp; worktree bỏ rồi ⇒ git worktree remove",
            sh_quote(&wt.display().to_string())
        )),
    });
}

/// Trích dẫn an toàn cho shell POSIX (chỉ để hiển thị gợi ý).
pub fn sh_quote(s: &str) -> String {
    if !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"/._-~+:@".contains(&b))
    {
        s.to_owned()
    } else {
        format!("'{}'", s.replace('\'', r"'\''"))
    }
}

/// Báo cáo tuần = S7 + S9.
#[derive(Debug, Default, Serialize)]
pub struct Weekly {
    pub audit: AuditReport,
    pub hygiene: Vec<AuditItem>,
    pub build_total_bytes: u64,
    pub build_threshold_bytes: u64,
}

impl Weekly {
    pub fn all_items(&self) -> impl Iterator<Item = &AuditItem> {
        self.audit.items.iter().chain(self.hygiene.iter())
    }

    pub fn count_at_least(&self, severity: Severity) -> usize {
        self.all_items().filter(|i| i.severity >= severity).count()
    }
}

/// Tuỳ chọn mặc định từ cấu hình người dùng: gốc = `[posture] project_roots` hoặc `~/projects`.
pub fn default_options(config: &tsuguard_core::config::Config) -> (AuditOptions, u64) {
    let home = crate::paths::home_dir();
    let expand = |s: &String| match s.strip_prefix("~/") {
        Some(rest) => home.join(rest),
        None => PathBuf::from(s),
    };
    let mut roots: Vec<PathBuf> = config.project_roots.iter().map(expand).collect();
    if roots.is_empty() {
        roots.push(home.join("projects"));
    }
    let threshold = config
        .audit_build_dir_gb
        .unwrap_or(crate::hygiene::DEFAULT_BUILD_DIR_GB)
        .saturating_mul(1024 * 1024 * 1024);
    (
        AuditOptions {
            safe_dirs: config.audit_safe_dirs.iter().map(expand).collect(),
            home,
            roots,
            history: true,
            mounts: crate::exposure::current_mounts(),
        },
        threshold,
    )
}

/// Chạy S7 + S9. Lịch sử git dùng cấu hình của từng repo (allowlist `.tsuguard.toml`) như `tsuguard scan`.
pub fn weekly(opts: &AuditOptions, build_threshold: u64, scanner: Option<&mut Scanner>) -> Weekly {
    let mut report = run(opts);
    if let Some(scanner) = scanner {
        let repos: Vec<PathBuf> = report.repos.iter().map(PathBuf::from).collect();
        let mut worktrees_seen = std::collections::HashSet::new();
        for repo in repos {
            if opts.history {
                match crate::config::load_config(&repo, None) {
                    Ok(config) => {
                        scanner.set_config(config);
                        history(&repo, scanner, &mut report);
                    }
                    Err(e) => report
                        .errors
                        .push(format!("cấu hình {}: {e}", repo.display())),
                }
            }
            for wt in linked_worktrees(&repo) {
                if worktrees_seen.insert(wt.clone()) {
                    worktree_files(&wt, scanner, &mut report);
                }
            }
        }
    }
    let (mut hygiene, build_total) = crate::hygiene::build_dirs(&opts.roots, build_threshold);
    if let Some(host) = crate::probe::WindowsHost::detect() {
        hygiene.extend(crate::hygiene::vhdx(&host, &mut report.errors));
    }
    let order = |a: &AuditItem, b: &AuditItem| {
        b.severity
            .cmp(&a.severity)
            .then(a.kind.cmp(&b.kind))
            .then(a.subject.cmp(&b.subject))
    };
    report.items.sort_by(order);
    hygiene.sort_by(order);
    Weekly {
        audit: report,
        hygiene,
        build_total_bytes: build_total,
        build_threshold_bytes: build_threshold,
    }
}

/// `YYYY-MM-DD` (UTC) từ giây Unix - không cần thư viện lịch.
pub fn date_utc(secs: i64) -> String {
    let days = secs.div_euclid(86_400);
    // Howard Hinnant, civil_from_days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

fn md_escape(s: &str) -> String {
    s.replace('|', "\\|").replace('\n', " ")
}

fn md_table(out: &mut String, items: &[&AuditItem]) {
    out.push_str("| Mức | Loại | Đối tượng | Chi tiết | Gợi ý (không tự chạy) |\n| --- | --- | --- | --- | --- |\n");
    for i in items {
        out.push_str(&format!(
            "| {} | {} | `{}` | {} | {} |\n",
            i.severity.label_vi(),
            i.kind.label_vi(),
            md_escape(&i.subject).replace('`', "'"),
            md_escape(&i.detail),
            i.suggestion
                .as_deref()
                .map(|s| format!("`{}`", md_escape(s).replace('`', "'")))
                .unwrap_or_default()
        ));
    }
}

/// Báo cáo Markdown. Chỉ đường dẫn + mô tả; không có nội dung tệp hay giá trị secret.
pub fn render_markdown(w: &Weekly, date: &str) -> String {
    let mut out = format!("# Tsu Guard - báo cáo kiểm định kỳ {date}\n\n");
    out.push_str(&format!(
        "- Repo đã kiểm: {} · mục đã duyệt trong `~`: {}\n- Nghiêm trọng/cao: {} · tổng: {}\n- Thư mục build: tổng ít nhất {} (ngưỡng báo {} mỗi thư mục)\n\n",
        w.audit.repos.len(),
        w.audit.entries_seen,
        w.count_at_least(Severity::High),
        w.all_items().count(),
        crate::hygiene::gib(w.build_total_bytes),
        crate::hygiene::gib(w.build_threshold_bytes),
    ));
    out.push_str("## S7 - kiểm định kỳ (lịch sử git, quyền tệp bí mật, khoá ký, dump CSDL, `.gitignore`)\n\n");
    let s7: Vec<&AuditItem> = w.audit.items.iter().collect();
    if s7.is_empty() {
        out.push_str("Không có mục nào.\n\n");
    } else {
        md_table(&mut out, &s7);
        out.push('\n');
    }
    out.push_str("## S9 - vệ sinh dev (chỉ báo)\n\n");
    let s9: Vec<&AuditItem> = w.hygiene.iter().collect();
    if s9.is_empty() {
        out.push_str("Không có mục nào.\n\n");
    } else {
        md_table(&mut out, &s9);
        out.push('\n');
    }
    out.push_str(&format!("> {}\n\n", crate::hygiene::CLEANUP_OWNER));
    if !w.audit.skipped.is_empty() || !w.audit.errors.is_empty() {
        out.push_str("## Không kiểm được / bỏ qua\n\n");
        for s in w.audit.skipped.iter().chain(w.audit.errors.iter()) {
            out.push_str(&format!("- {}\n", md_escape(s)));
        }
        out.push('\n');
    }
    out
}

pub fn reports_dir() -> PathBuf {
    crate::paths::data_dir().join("reports")
}

/// Ghi `audit-<ngày>.md` (600, thư mục 700); cùng ngày thì ghi đè.
pub fn write_report(dir: &Path, date: &str, text: &str) -> std::io::Result<PathBuf> {
    let path = dir.join(format!("audit-{date}.md"));
    crate::paths::write_private_atomic(&path, text.as_bytes())?;
    Ok(path)
}

/// Thời điểm (giây Unix) của báo cáo mới nhất, để daemon biết lúc nào tới hạn.
pub fn last_report_time(dir: &Path) -> Option<i64> {
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("audit-"))
        .filter_map(|e| e.metadata().ok()?.modified().ok())
        .filter_map(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .max()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_and_quoting() {
        assert_eq!(date_utc(0), "1970-01-01");
        assert_eq!(date_utc(1_798_243_200), "2026-12-26");
        assert_eq!(date_utc(951_782_400), "2000-02-29");
        assert_eq!(sh_quote("/a/b.txt"), "/a/b.txt");
        assert_eq!(sh_quote("/a b/it's"), r"'/a b/it'\''s'");
    }

    #[test]
    fn insteadof_local_rewrite_detection() {
        let lines = "url./srv/mirror/.insteadof https://github.com/\nurl.git@github.com:.insteadof https://github.com/\nurl.https://a.example/.pushinsteadof /local/x\n";
        assert_eq!(
            local_rewrites(lines),
            // GHLINK-MAY: dữ liệu test cấu hình insteadOf của Git
            vec![("/srv/mirror/".to_owned(), "https://github.com/".to_owned())]
        );
        assert!(local_rewrites("rác\nurl..insteadof\n").is_empty());
    }

    #[test]
    fn fixtures_and_migrations_are_not_real_keys_or_dumps() {
        assert!(is_test_fixture(Path::new(
            "/h/tools/flutter/packages/flutter_tools/test/data/tls_cert/dummy-key.pem"
        )));
        assert!(is_test_fixture(Path::new(
            "/h/sdk/Windows_TemporaryKey_test.pfx"
        )));
        assert!(!is_test_fixture(Path::new("/h/.config/app/upload.jks")));
        assert!(in_migrations(Path::new(
            "/h/p/backend/db/migrations/226_x.sql"
        )));
        assert!(!in_migrations(Path::new("/h/backup/prod.sql")));
    }

    #[test]
    fn worktree_list_parsing() {
        let text = "worktree /p/main\nHEAD abc\nbranch refs/heads/main\n\nworktree /p/wt-a\nHEAD def\ndetached\n\n\
worktree /p/wt-gone\nHEAD 123\nprunable gitdir file points to non-existent location\n\nworktree /p/wt b\nHEAD 9\n\n";
        assert_eq!(
            parse_worktrees(text),
            vec![PathBuf::from("/p/wt-a"), PathBuf::from("/p/wt b")]
        );
        assert!(
            doc_or_test("docs/PHASE_4.md")
                && doc_or_test("src/tests/x.rs")
                && !doc_or_test("src/main.rs")
        );
    }

    #[test]
    fn env_file_names() {
        for yes in [".env", ".env.local", "prod.env", ".dev.vars"] {
            assert!(is_env_file(yes), "{yes}");
        }
        for no in [
            ".env.example",
            ".env.sample",
            "env.rs",
            ".envrc.template",
            "environment",
        ] {
            assert!(!is_env_file(no), "{no}");
        }
    }
}
