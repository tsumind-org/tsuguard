//! Bộ quét: thư mục, vùng staged, lịch sử git. Mọi đầu ra là [`Finding`] đã che.

mod fs;
mod git;
mod signals;

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use rayon::prelude::*;
use serde::Serialize;

use crate::config::{Config, Origin};
use crate::finding::{FileContext, Finding, Source, severity};
use crate::rules::{Confidence, Engine, Hit, Kind};
use crate::secret::{FingerprintKey, Masked, Secret};
use crate::validate::validate;

/// Thống kê một lần quét (không chứa dữ liệu nhạy cảm).
#[derive(Debug, Default, Clone, Serialize)]
pub struct Stats {
    pub files: usize,
    pub bytes: u64,
    pub binary: usize,
    pub too_large: usize,
    pub unreadable: usize,
    /// Phát hiện bị bỏ qua do allowlist người dùng (`.tsuguard.toml`, `.gitleaksignore`).
    pub allowed: usize,
    pub commits: usize,
    /// Tệp/thư mục chỉ có trên đám mây, bỏ qua nội dung ([`crate::cloud`]).
    pub cloud_only: usize,
}

#[derive(Debug, Default, Serialize)]
pub struct Report {
    pub findings: Vec<Finding>,
    pub stats: Stats,
    /// Tệp quá lớn bị bỏ qua nội dung (vẫn xét luật theo tên tệp).
    pub too_large: Vec<String>,
    /// Tệp/thư mục chỉ có trên đám mây (OneDrive, Phone Link...): không đọc để khỏi tải về qua mạng.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cloud_only: Vec<String>,
    pub errors: Vec<String>,
    /// Chế độ nghiêm: phát hiện mà chỉ cấu hình **repo** (`.tsuguard.toml`, `.gitleaksignore`, `scan.exclude` của repo)
    /// bỏ qua. Chính sách quyết định có được bỏ qua thật không (ADR-0007).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub repo_suppressed: Vec<Finding>,
}

pub struct Scanner {
    engine: Engine,
    key: FingerprintKey,
    pub config: Config,
}

/// Luật đánh dấu cả tệp: vân tay theo (luật, đường dẫn), không có bản che, mỗi tệp một phát hiện.
fn file_level(kind: Kind, rule_id: &str) -> bool {
    matches!(
        kind,
        Kind::DatabaseDump | Kind::BrowserProfile | Kind::Keystore
    ) || rule_id == "tsuguard-minisign-secret-key"
}

struct Where<'a> {
    path: &'a str,
    line_offset: usize,
    ctx: FileContext,
    source: Source,
    commit: Option<&'a str>,
}

/// Chỉ cho fuzz: phân tích patch từ byte tuỳ ý, trả số đoạn dòng thêm.
#[doc(hidden)]
pub fn fuzz_parse_patch(data: &[u8]) -> usize {
    let mut n = 0;
    let _ = git::parse_patch(data, |_| n += 1);
    n
}

/// Gốc repo git chứa `dir` (gọi `git` chỉ đọc), nếu có.
pub fn repo_root(dir: &Path) -> Option<PathBuf> {
    git::toplevel(dir)
}

/// Thư mục gần nhất có `.git` chứa `dir`, chưa qua git xác nhận: chỉ để biết hai thư mục có chung repo không.
pub fn nearest_git_holder(dir: &Path) -> Option<PathBuf> {
    git::candidate(dir)?
}

/// Như [`repo_root`], nhưng chỉ gọi git khi gốc repo là thư mục cha và có ít nhất một tệp trong `names`. `None` = không
/// có gì để đọc ở gốc repo (hoặc git từ chối repo của chủ khác). `core.worktree` trỏ ra ngoài cây thư mục và repo có
/// `HEAD` hỏng nằm trong repo khác không được xét: chỉ mất cấu hình repo, không nới luật.
pub fn repo_root_with(dir: &Path, names: &[&str]) -> Option<PathBuf> {
    if let Some(top) = git::candidate(dir) {
        let top = top.filter(|t| dir.canonicalize().ok().as_ref() != Some(t))?;
        if !names.iter().any(|n| git::may_exist(&top.join(n))) {
            return None;
        }
    }
    git::toplevel(dir)
}

/// Tệp `rel` (đường dẫn tương đối, dấu `/`) có đang được git theo dõi trong repo `root` không. Chỉ đọc.
pub fn git_tracked(root: &Path, rel: &str) -> bool {
    git::run(root, &["ls-files", "--error-unmatch", "--", rel]).is_ok()
}

/// Tệp `rel` có bị gitignore (theo mọi nguồn: `.gitignore`, `info/exclude`, `core.excludesFile`) không. Chỉ đọc.
pub fn git_ignored(root: &Path, rel: &str) -> bool {
    git::run(root, &["check-ignore", "-q", "--no-index", "--", rel]).is_ok()
}

impl Scanner {
    pub fn new(engine: Engine, key: FingerprintKey, config: Config) -> Self {
        Self {
            engine,
            key,
            config,
        }
    }

    pub fn engine(&self) -> &Engine {
        &self.engine
    }

    /// Đổi cấu hình (daemon: mỗi repo một `.tsuguard.toml`) mà không dựng lại bộ luật.
    pub fn set_config(&mut self, config: Config) {
        self.config = config;
    }

    fn to_finding(&self, hit: Hit, data: &[u8], w: &Where) -> Option<Finding> {
        let rule = self.engine.rule(hit.rule);
        let confidence = match &hit.secret {
            Some(s) => validate(&rule.id, s, data).apply(rule.confidence)?,
            None => rule.confidence,
        };
        let whole_file = file_level(rule.kind, &rule.id) || hit.secret.is_none();
        let (fingerprint, masked) = if whole_file {
            let id = Secret::new(format!("tsuguard-file\0{}\0{}", rule.id, w.path).as_bytes());
            (self.key.fingerprint(&id), None)
        } else {
            let s = hit.secret.as_ref()?;
            (self.key.fingerprint(s), Some(Masked::of(s)))
        };
        // `hit.secret` bị drop (zeroize) khi ra khỏi hàm.
        Some(Finding {
            rule: rule.id.clone(),
            description: rule.description.clone(),
            kind: rule.kind,
            confidence,
            severity: severity(rule.kind, confidence, &w.ctx, w.source),
            source: w.source,
            path: w.path.to_owned(),
            line: if hit.line == 0 {
                0
            } else {
                hit.line + w.line_offset
            },
            column: hit.column,
            commit: w.commit.map(str::to_owned),
            masked,
            fingerprint,
            context: w.ctx,
        })
    }

    fn content(&self, data: &[u8], w: &Where) -> Vec<Finding> {
        let mut seen_file_level = HashSet::new();
        self.engine
            .scan(w.path, data)
            .into_iter()
            .filter(|h| {
                let r = self.engine.rule(h.rule);
                !file_level(r.kind, &r.id) || seen_file_level.insert(h.rule)
            })
            .filter_map(|h| self.to_finding(h, data, w))
            .collect()
    }

    fn by_path(&self, w: &Where) -> Vec<Finding> {
        self.engine
            .scan_path(w.path)
            .into_iter()
            .filter_map(|h| self.to_finding(h, b"", w))
            .collect()
    }

    /// Quét một đoạn nội dung bất kỳ (dùng cho hook ở P2, test). Không xét ngữ cảnh git.
    pub fn scan_bytes(&self, path: &str, data: &[u8]) -> Vec<Finding> {
        let w = Where {
            path,
            line_offset: 0,
            ctx: FileContext::default(),
            source: Source::File,
            commit: None,
        };
        let mut out = self.by_path(&w);
        out.extend(self.content(data, &w));
        out
    }

    fn finish(&self, mut report: Report) -> Report {
        // `scan.exclude` áp cho mọi chế độ (thư mục đã lọc lúc duyệt; staged/lịch sử lọc ở đây).
        let mut kept = Vec::with_capacity(report.findings.len());
        for f in std::mem::take(&mut report.findings) {
            let (origin, allow) = match self.config.exclusion_origin(&f.path) {
                Some(o) => (Some(o), false),
                None => (self.config.allow_origin(&f), true),
            };
            match origin {
                None => kept.push(f),
                Some(Origin::Repo) if self.config.strict => report.repo_suppressed.push(f),
                Some(_) => report.stats.allowed += usize::from(allow),
            }
        }
        report.findings = kept;
        let key = |a: &Finding| (a.path.clone(), a.line, a.column, a.rule.clone());
        report.findings.sort_by_key(key);
        report.repo_suppressed.sort_by_key(key);
        report.too_large.sort();
        report.cloud_only.sort();
        report
    }

    /// Quét thư mục (hoặc một tệp). Ngữ cảnh git (tracked/ignored) lấy theo repo gần nhất chứa tệp.
    pub fn scan_dir(&self, root: &Path) -> Report {
        self.scan_tree(root, true)
    }

    /// Quét nội dung sắp rời máy đã bung ra thư mục tạm (gói npm, crate, lớp ảnh Docker - S5): KHÔNG xét ngữ cảnh
    /// git. Thư mục tạm có thể nằm trong một repo đã gitignore nó, nhưng nội dung này sắp được phát hành nên không
    /// được hạ mức như tệp "chỉ nằm trên máy".
    pub fn scan_detached(&self, root: &Path) -> Report {
        self.scan_tree(root, false)
    }

    fn scan_tree(&self, root: &Path, git_context: bool) -> Report {
        let walk = fs::walk(root, &self.config);
        let mut roots: Vec<PathBuf> = if git_context {
            walk.repos.clone()
        } else {
            Vec::new()
        };
        let base = if root.is_file() {
            root.parent().unwrap_or(root)
        } else {
            root
        };
        if let Some(top) = git_context.then(|| git::toplevel(base)).flatten() {
            roots.push(top);
        }
        roots.sort();
        roots.dedup();
        let indexes: Vec<git::RepoIndex> = roots
            .par_iter()
            .filter_map(|r| git::RepoIndex::load(r).ok())
            .collect();
        let canon = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
        let canon_roots: Vec<PathBuf> = indexes.iter().map(|i| canon(&i.root)).collect();
        // Chuẩn hoá gốc quét một lần; đường dẫn tệp = gốc chuẩn + phần tương đối (không realpath từng tệp).
        let canon_base = canon(root);
        let single = root.is_file();
        let outcomes: Vec<(Vec<Finding>, fs::Content, &str)> = walk
            .files
            .par_iter()
            .map(|entry| {
                if self.engine.path_ignored(&entry.rel) {
                    return (Vec::new(), fs::Content::Skipped, entry.rel.as_str());
                }
                let abs = if single {
                    canon_base.clone()
                } else {
                    canon_base.join(&entry.rel)
                };
                // Repo sâu nhất chứa tệp.
                let repo = canon_roots
                    .iter()
                    .enumerate()
                    .filter(|(_, r)| abs.starts_with(r))
                    .max_by_key(|(_, r)| r.components().count());
                let ctx = match repo {
                    Some((i, r)) => {
                        let rel = fs::rel_string(abs.strip_prefix(r).unwrap_or(&abs));
                        FileContext {
                            in_repo: true,
                            tracked: Some(indexes[i].tracked(&rel)),
                            ignored: Some(indexes[i].ignored(&rel)),
                        }
                    }
                    None => FileContext::default(),
                };
                let w = Where {
                    path: &entry.rel,
                    line_offset: 0,
                    ctx,
                    source: Source::File,
                    commit: None,
                };
                let mut out = self.by_path(&w);
                let content = match fs::read_content(&entry.abs, self.config.max_file_bytes()) {
                    fs::Content::Text(data) => {
                        out.extend(self.content(&data, &w));
                        // Nội dung được giải phóng ngay tại đây, chỉ giữ độ dài.
                        fs::Content::TextLen(data.len() as u64)
                    }
                    other => other,
                };
                (out, content, entry.rel.as_str())
            })
            .collect();
        let mut report = Report {
            errors: walk.errors,
            stats: Stats {
                cloud_only: walk.cloud_only.len(),
                ..Default::default()
            },
            cloud_only: walk.cloud_only,
            ..Default::default()
        };
        for (found, content, rel) in outcomes {
            report.findings.extend(found);
            let st = &mut report.stats;
            match content {
                fs::Content::Skipped => continue,
                fs::Content::CloudOnly => {
                    report.stats.cloud_only += 1;
                    report.cloud_only.push(rel.to_owned());
                    continue;
                }
                fs::Content::TextLen(n) => st.bytes += n,
                fs::Content::Text(data) => st.bytes += data.len() as u64,
                fs::Content::Binary => st.binary += 1,
                fs::Content::TooLarge => {
                    st.too_large += 1;
                    report.too_large.push(rel.to_owned());
                }
                fs::Content::Unreadable(e) => {
                    st.unreadable += 1;
                    report.errors.push(format!("{rel}: {e}"));
                }
            }
            report.stats.files += 1;
        }
        self.finish(report)
    }

    /// Quét các dòng thêm mới trong vùng staged của repo chứa `dir` (pre-commit).
    pub fn scan_staged(&self, dir: &Path) -> Result<Report, String> {
        let top = git::toplevel(dir).ok_or("không phải repo git")?;
        let mut report = Report::default();
        let names = git::run(
            &top,
            &[
                "diff",
                "--cached",
                "--name-only",
                "-z",
                "--diff-filter=ACMRT",
            ],
        )?;
        let ctx = FileContext {
            in_repo: true,
            tracked: Some(true),
            ignored: None,
        };
        for name in names.split(|&b| b == 0).filter(|s| !s.is_empty()) {
            let path = String::from_utf8_lossy(name);
            report.stats.files += 1;
            report.findings.extend(self.by_path(&Where {
                path: &path,
                line_offset: 0,
                ctx,
                source: Source::Staged,
                commit: None,
            }));
        }
        let mut fragments = Vec::new();
        git::stream_patch(
            &top,
            &[
                "diff",
                "--cached",
                "-U0",
                "--no-color",
                "--no-ext-diff",
                "--no-textconv",
                "--diff-filter=ACMRT",
            ],
            |f| fragments.push(f),
        )?;
        report.findings.extend(self.scan_fragments(
            &fragments,
            ctx,
            Source::Staged,
            &mut report.stats,
        ));
        let sig = self.signals(&top, &["diff", "--cached"], &fragments, Source::Staged)?;
        report.findings.extend(sig);
        Ok(self.finish(report))
    }

    /// Tín hiệu R2 + chuỗi cung ứng cho một tập thay đổi (`diff --cached` hoặc `log <revs>`).
    fn signals(
        &self,
        top: &Path,
        base: &[&str],
        fragments: &[git::Fragment],
        source: Source,
    ) -> Result<Vec<Finding>, String> {
        let mut args = base.to_vec();
        args.extend([
            "--no-renames",
            "--raw",
            "--no-abbrev",
            "--numstat",
            "-z",
            "--no-color",
            "--no-ext-diff",
            "--no-textconv",
        ]);
        let out = git::run(top, &args)?;
        let changes = signals::parse_raw_numstat(&out);
        let ctx = FileContext {
            in_repo: true,
            tracked: Some(true),
            ignored: None,
        };
        let mut found = signals::evaluate(&changes, fragments, self.config.max_new_files);
        found.extend(self.zero_filled(top, &changes)?);
        Ok(found
            .into_iter()
            .map(|s| {
                let id = Secret::new(format!("tsuguard-signal\0{}\0{}", s.rule, s.path).as_bytes());
                let kind = if matches!(
                    s.rule,
                    "tsuguard-signal-bulk-add"
                        | "tsuguard-signal-personal-path"
                        | signals::ZERO_FILLED
                ) {
                    Kind::Anomaly
                } else {
                    Kind::SupplyChain
                };
                Finding {
                    rule: s.rule.to_owned(),
                    description: s.description,
                    kind,
                    confidence: Confidence::High,
                    severity: s.severity,
                    source,
                    path: s.path,
                    line: 0,
                    column: 0,
                    commit: None,
                    masked: None,
                    fingerprint: self.key.fingerprint(&id),
                    context: ctx,
                }
            })
            .collect())
    }

    /// D5 (`DISK_AND_WSL_SAFETY.md`): tệp thêm/sửa có kích thước > 0 nhưng toàn byte 0 - dấu hiệu hỏng ánh xạ khối/trim
    /// của hệ tệp (sự cố VHDX WSL 27-28/11/2026). Bỏ qua corpus fuzz đặt tên theo SHA-1 nội dung.
    fn zero_filled(
        &self,
        top: &Path,
        changes: &signals::Changes,
    ) -> Result<Vec<signals::Signal>, String> {
        let wanted: Vec<&(String, String)> = changes
            .blobs
            .iter()
            .filter(|(p, _)| !signals::content_named(p))
            .collect();
        let oids: Vec<&str> = wanted.iter().map(|(_, o)| o.as_str()).collect();
        let mut seen = HashSet::new();
        Ok(git::zero_filled(top, &oids)?
            .into_iter()
            .filter_map(|(i, size)| {
                let path = &wanted.get(i)?.0;
                seen.insert(path.clone())
                    .then(|| signals::zero_filled(path, size))
            })
            .collect())
    }

    /// Quét các dòng thêm mới trong lịch sử (`HEAD` hoặc mọi ref với `all`). Mỗi (luật, tệp, vân tay) báo một lần,
    /// ở commit mới nhất còn chứa nó.
    pub fn scan_history(&self, dir: &Path, all: bool) -> Result<Report, String> {
        let revs: Vec<String> = if all {
            vec!["--all".into()]
        } else {
            Vec::new()
        };
        self.scan_log(dir, &revs, false)
    }

    /// Quét các commit trong dải `revs` (đối số `git log`, vd. `<cũ>..<mới>` hoặc `<mới> --not --remotes=origin`) kèm
    /// tín hiệu R2/chuỗi cung ứng - dùng cho pre-push. Người gọi phải kiểm `revs` (không nhận chuỗi từ nguồn lạ).
    pub fn scan_revs(&self, dir: &Path, revs: &[String]) -> Result<Report, String> {
        self.scan_log(dir, revs, true)
    }

    fn scan_log(&self, dir: &Path, revs: &[String], with_signals: bool) -> Result<Report, String> {
        let top = git::toplevel(dir).ok_or("không phải repo git")?;
        let mut report = Report::default();
        let ctx = FileContext {
            in_repo: true,
            tracked: Some(true),
            ignored: None,
        };
        let mut args = vec![
            "log",
            "-p",
            "-U0",
            "--no-color",
            "--no-ext-diff",
            "--no-textconv",
            "--format=%x00tsuguard-commit %H",
        ];
        args.extend(revs.iter().map(String::as_str));
        const BATCH: usize = 2048;
        let mut batch = Vec::with_capacity(BATCH);
        let mut seen: HashSet<(String, String, String)> = HashSet::new();
        let mut commits: HashSet<String> = HashSet::new();
        let mut paths_seen: HashSet<String> = HashSet::new();
        let mut manifests: Vec<git::Fragment> = Vec::new();
        let mut process = |batch: &mut Vec<git::Fragment>, report: &mut Report| {
            for f in batch.iter() {
                if with_signals && f.path.ends_with("package.json") {
                    manifests.push(git::Fragment {
                        commit: None,
                        path: f.path.clone(),
                        start_line: f.start_line,
                        text: f.text.clone(),
                    });
                }
                if let Some(c) = &f.commit {
                    commits.insert(c.clone());
                }
                if paths_seen.insert(f.path.clone()) {
                    report.findings.extend(self.by_path(&Where {
                        path: &f.path,
                        line_offset: 0,
                        ctx,
                        source: Source::History,
                        commit: f.commit.as_deref(),
                    }));
                }
            }
            let found = self.scan_fragments(batch, ctx, Source::History, &mut report.stats);
            report.findings.extend(found);
            batch.clear();
        };
        let stream = git::stream_patch(&top, &args, |f| {
            batch.push(f);
            if batch.len() >= BATCH {
                process(&mut batch, &mut report);
            }
        });
        // Commit chưa có dòng thêm nào (vd. repo rỗng) không phải lỗi.
        if let Err(e) = stream
            && !e.contains("does not have any commits")
        {
            return Err(e);
        }
        process(&mut batch, &mut report);
        report.stats.commits = commits.len();
        report
            .findings
            .retain(|f| seen.insert((f.rule.clone(), f.path.clone(), f.fingerprint.to_string())));
        if with_signals {
            let mut base = vec!["log", "--format=%x00C%H"];
            base.extend(revs.iter().map(String::as_str));
            let sig = self.signals(&top, &base, &manifests, Source::History)?;
            report.findings.extend(sig);
        }
        Ok(self.finish(report))
    }

    fn scan_fragments(
        &self,
        fragments: &[git::Fragment],
        ctx: FileContext,
        source: Source,
        stats: &mut Stats,
    ) -> Vec<Finding> {
        stats.bytes += fragments.iter().map(|f| f.text.len() as u64).sum::<u64>();
        fragments
            .par_iter()
            .flat_map_iter(|f| {
                let w = Where {
                    path: &f.path,
                    line_offset: f.start_line.saturating_sub(1),
                    ctx,
                    source,
                    commit: f.commit.as_deref(),
                };
                self.content(&f.text, &w)
            })
            .collect()
    }
}
