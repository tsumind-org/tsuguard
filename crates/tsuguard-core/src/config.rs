//! Cấu hình quét + danh sách bỏ qua: `.tsuguard.toml` (repo), `$TSUGUARD_HOME/config.toml` (toàn cục) và
//! `.gitleaksignore` (tương thích gitleaks: `tệp:luật:dòng` hoặc `commit:tệp:luật:dòng`).
//!
//! Mỗi thiết lập nhớ **nguồn** ([`Origin`]): cấu hình người dùng hay cấu hình repo (nằm trong chính repo bị quét, không
//! đáng tin). Ở chế độ nghiêm (cổng pre-push ra đích public, ADR-0007) phát hiện bị cấu hình repo bỏ qua không bị xoá
//! mà được trả riêng để chính sách quyết định; repo không hạ được `max_file_bytes`.

use std::collections::HashSet;
use std::path::Path;

use regex::bytes::Regex;
use serde::Deserialize;

use crate::finding::Finding;
pub use crate::policy::Origin;
use crate::policy::{Policy, RawPolicy};
use crate::rules::compile;
use crate::secret::Fingerprint;

pub const DEFAULT_MAX_FILE_BYTES: u64 = 10 * 1024 * 1024;

/// Số tệp thêm mới trong một lượt commit/push coi là bất thường (R2: ~4000 tệp profile Chromium).
pub const DEFAULT_MAX_NEW_FILES: usize = 300;

/// Thư mục luôn bỏ qua khi quét thư mục (PLAN mục 2.1: ngân sách hiệu năng).
pub const DEFAULT_SKIP_DIRS: &[&str] = &[
    "target",
    "node_modules",
    ".git",
    "build",
    ".venv",
    "__pycache__",
];

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawConfig {
    #[serde(default)]
    scan: RawScan,
    #[serde(default)]
    allow: Vec<RawAllow>,
    #[serde(default)]
    policy: RawPolicy,
    #[serde(default)]
    posture: RawPosture,
    #[serde(default)]
    audit: RawAudit,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawAudit {
    #[serde(default)]
    safe_dirs: Vec<String>,
    build_dir_gb: Option<u64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPosture {
    #[serde(default)]
    project_roots: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawScan {
    max_file_bytes: Option<u64>,
    max_new_files: Option<usize>,
    #[serde(default)]
    exclude: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawAllow {
    fingerprint: Option<String>,
    /// Thuật toán của `fingerprint` (Phase PN). Thiếu = `hmac-sha256-128` (mọi vân tay trước PN).
    fingerprint_alg: Option<String>,
    rule: Option<String>,
    path: Option<String>,
    #[allow(dead_code)]
    reason: Option<String>,
}

#[derive(Debug)]
struct AllowEntry {
    fingerprint: Option<Fingerprint>,
    rule: Option<String>,
    path: Option<Regex>,
    origin: Origin,
}

/// Cấu hình đã gộp (toàn cục + repo).
#[derive(Debug)]
pub struct Config {
    user_max_file_bytes: u64,
    repo_max_file_bytes: Option<u64>,
    /// Ngưỡng R2; repo chỉ được hạ (siết).
    pub max_new_files: usize,
    exclude: Vec<(Regex, Origin)>,
    allow: Vec<AllowEntry>,
    /// `.gitleaksignore`: (commit tuỳ chọn, tệp, luật, dòng). Luôn là nguồn repo.
    gitleaks_ignore: HashSet<String>,
    pub policy: Policy,
    /// Chế độ nghiêm (cổng ra đích public): xem doc mô-đun.
    pub strict: bool,
    /// Thư mục gốc dự án để `posture` tìm repo tắt cổng Git (chỉ cấu hình người dùng).
    pub project_roots: Vec<String>,
    /// S7: thư mục "kho an toàn" cho khoá ký, ngoài `~/.ssh`, `~/.gnupg` (chỉ cấu hình người dùng).
    pub audit_safe_dirs: Vec<String>,
    /// S9: ngưỡng một thư mục build (GiB); `None` = mặc định.
    pub audit_build_dir_gb: Option<u64>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            user_max_file_bytes: DEFAULT_MAX_FILE_BYTES,
            repo_max_file_bytes: None,
            max_new_files: DEFAULT_MAX_NEW_FILES,
            exclude: Vec::new(),
            allow: Vec::new(),
            gitleaks_ignore: HashSet::new(),
            policy: Policy::default(),
            strict: false,
            project_roots: Vec::new(),
            audit_safe_dirs: Vec::new(),
            audit_build_dir_gb: None,
        }
    }
}

impl Config {
    /// Gộp TOML như cấu hình **người dùng**.
    pub fn merge_toml(&mut self, text: &str, label: &str) -> Result<(), String> {
        self.merge_toml_from(text, label, Origin::User)
    }

    /// Gộp một tệp TOML vào cấu hình. Lỗi cú pháp ⇒ `Err` (người dùng phải biết cấu hình bị bỏ).
    pub fn merge_toml_from(&mut self, text: &str, label: &str, from: Origin) -> Result<(), String> {
        let origin = label;
        let raw: RawConfig = toml::from_str(text).map_err(|e| format!("{origin}: {e}"))?;
        if let Some(m) = raw.scan.max_file_bytes {
            match from {
                Origin::Repo => self.repo_max_file_bytes = Some(m),
                _ => self.user_max_file_bytes = m,
            }
        }
        if let Some(n) = raw.scan.max_new_files {
            self.max_new_files = match from {
                Origin::Repo => self.max_new_files.min(n),
                _ => n,
            };
        }
        self.policy.merge(raw.policy, from, origin)?;
        if from != Origin::Repo {
            self.project_roots.extend(raw.posture.project_roots);
            self.audit_safe_dirs.extend(raw.audit.safe_dirs);
            if raw.audit.build_dir_gb.is_some() {
                self.audit_build_dir_gb = raw.audit.build_dir_gb;
            }
        }
        for p in raw.scan.exclude {
            self.exclude.push((
                compile(&p).map_err(|e| format!("{origin}: scan.exclude: {e}"))?,
                from,
            ));
        }
        for a in raw.allow {
            if let Some(alg) = a.fingerprint_alg.as_deref()
                && alg != crate::secret::FINGERPRINT_ALG
            {
                return Err(format!(
                    "{origin}: allow.fingerprint_alg = {alg:?} lạ (bản này chỉ hiểu {:?}) - không dùng mục này",
                    crate::secret::FINGERPRINT_ALG
                ));
            }
            if a.fingerprint_alg.is_some() && a.fingerprint.is_none() {
                return Err(format!(
                    "{origin}: allow.fingerprint_alg cần đi kèm fingerprint"
                ));
            }
            let fingerprint =
                match a.fingerprint.as_deref() {
                    Some(f) => Some(Fingerprint::parse(f).ok_or_else(|| {
                        format!("{origin}: allow.fingerprint phải là 32 ký tự hex")
                    })?),
                    None => None,
                };
            let path = match a.path.as_deref() {
                Some(p) => Some(compile(p).map_err(|e| format!("{origin}: allow.path: {e}"))?),
                None => None,
            };
            if fingerprint.is_none() && a.rule.is_none() && path.is_none() {
                return Err(format!(
                    "{origin}: mục [[allow]] rỗng (cần fingerprint, rule hoặc path)"
                ));
            }
            self.allow.push(AllowEntry {
                fingerprint,
                rule: a.rule,
                path,
                origin: from,
            });
        }
        Ok(())
    }

    /// Giới hạn kích thước tệp hiệu lực. Chế độ nghiêm: repo chỉ được nâng, không được hạ.
    pub fn max_file_bytes(&self) -> u64 {
        match self.repo_max_file_bytes {
            Some(r) if self.strict => r.max(self.user_max_file_bytes),
            Some(r) => r,
            None => self.user_max_file_bytes,
        }
    }

    /// Đọc tệp người dùng nếu có (không có thì bỏ qua).
    pub fn merge_file(&mut self, path: &Path) -> Result<(), String> {
        self.merge_file_from(path, Origin::User)
    }

    /// Đọc tệp nếu có, ghi nhận nguồn.
    pub fn merge_file_from(&mut self, path: &Path, from: Origin) -> Result<(), String> {
        match std::fs::read_to_string(path) {
            Ok(text) => self.merge_toml_from(&text, &path.display().to_string(), from),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!("{}: {e}", path.display())),
        }
    }

    /// `.gitleaksignore`: mỗi dòng một mục, `#` là chú thích.
    pub fn merge_gitleaksignore(&mut self, path: &Path) {
        if let Ok(text) = std::fs::read_to_string(path) {
            for line in text.lines() {
                let line = line.trim();
                if !line.is_empty() && !line.starts_with('#') {
                    self.gitleaks_ignore.insert(line.to_owned());
                }
            }
        }
    }

    pub fn excluded(&self, path: &str) -> bool {
        self.exclusion_origin(path).is_some()
    }

    /// Nguồn của mẫu `scan.exclude` khớp `path` (ưu tiên người dùng).
    pub fn exclusion_origin(&self, path: &str) -> Option<Origin> {
        let mut found = None;
        for (r, o) in &self.exclude {
            if r.is_match(path.as_bytes()) {
                if *o != Origin::Repo {
                    return Some(*o);
                }
                found = Some(*o);
            }
        }
        found
    }

    /// Phát hiện có nằm trong danh sách bỏ qua không.
    pub fn is_allowed(&self, f: &Finding) -> bool {
        self.allow_origin(f).is_some()
    }

    /// Nguồn của mục bỏ qua khớp phát hiện (ưu tiên người dùng).
    pub fn allow_origin(&self, f: &Finding) -> Option<Origin> {
        let matches = |a: &&AllowEntry| {
            a.fingerprint.as_ref().is_none_or(|fp| *fp == f.fingerprint)
                && a.rule.as_deref().is_none_or(|r| r == f.rule)
                && a.path
                    .as_ref()
                    .is_none_or(|p| p.is_match(f.path.as_bytes()))
        };
        if let Some(a) = self
            .allow
            .iter()
            .filter(|a| a.origin != Origin::Repo)
            .find(matches)
        {
            return Some(a.origin);
        }
        let short = format!("{}:{}:{}", f.path, f.rule, f.line);
        let ignored = self.gitleaks_ignore.contains(&short)
            || f.commit
                .as_ref()
                .is_some_and(|c| self.gitleaks_ignore.contains(&format!("{c}:{short}")));
        (ignored || self.allow.iter().any(|a| matches(&a))).then_some(Origin::Repo)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::finding::{FileContext, Severity, Source};
    use crate::rules::{Confidence, Kind};

    fn finding(fp: &Fingerprint) -> Finding {
        Finding {
            rule: "github-pat".into(),
            description: String::new(),
            kind: Kind::Credential,
            confidence: Confidence::High,
            severity: Severity::High,
            source: Source::File,
            path: "docs/a.md".into(),
            line: 3,
            column: 1,
            commit: None,
            masked: None,
            fingerprint: fp.clone(),
            context: FileContext::default(),
        }
    }

    #[test]
    fn allow_by_fingerprint_rule_path_and_gitleaksignore() -> Result<(), String> {
        let fp = Fingerprint::parse(&"ab".repeat(16)).ok_or("fp")?;
        let other = Fingerprint::parse(&"cd".repeat(16)).ok_or("fp")?;
        let mut c = Config::default();
        c.merge_toml(
            &format!("[[allow]]\nfingerprint = \"{fp}\"\nreason = \"mẫu\"\n"),
            "t",
        )?;
        assert!(c.is_allowed(&finding(&fp)));
        assert!(!c.is_allowed(&finding(&other)));
        let mut c = Config::default();
        c.merge_toml(
            "[[allow]]\nrule = \"github-pat\"\npath = '''^docs/'''\n",
            "t",
        )?;
        assert!(c.is_allowed(&finding(&other)));
        // Thuật toán vân tay: đúng ⇒ nhận; lạ ⇒ lỗi rõ; thiếu ⇒ mặc định (dữ liệu cũ).
        let mut d = Config::default();
        d.merge_toml(
            &format!("[[allow]]\nfingerprint = \"{fp}\"\nfingerprint_alg = \"hmac-sha256-128\"\n"),
            "t",
        )?;
        assert!(d.is_allowed(&finding(&fp)));
        let alien = d
            .merge_toml(
                &format!("[[allow]]\nfingerprint = \"{fp}\"\nfingerprint_alg = \"blake3-128\"\n"),
                "t",
            )
            .err()
            .unwrap_or_default();
        assert!(alien.contains("lạ"), "{alien}");
        assert!(
            d.merge_toml(
                "[[allow]]\nrule = \"x\"\nfingerprint_alg = \"hmac-sha256-128\"\n",
                "t"
            )
            .is_err()
        );
        let mut c = Config::default();
        c.gitleaks_ignore.insert("docs/a.md:github-pat:3".into());
        assert!(c.is_allowed(&finding(&other)));
        Ok(())
    }

    #[test]
    fn bad_config_is_an_error() {
        let mut c = Config::default();
        assert!(c.merge_toml("[[allow]]\n", "t").is_err());
        assert!(
            c.merge_toml("[[allow]]\nfingerprint = \"xyz\"\n", "t")
                .is_err()
        );
        assert!(c.merge_toml("[scan]\nunknown = 1\n", "t").is_err());
        assert!(c.merge_toml("[scan]\nexclude = ['(']\n", "t").is_err());
        assert!(
            c.merge_toml("[policy.push_public]\nhigh = \"maybe\"\n", "t")
                .is_err()
        );
    }

    #[test]
    fn origins_and_strict_limits() -> Result<(), String> {
        let fp = Fingerprint::parse(&"ab".repeat(16)).ok_or("fp")?;
        let mut c = Config::default();
        c.merge_toml_from(
            "[scan]\nmax_file_bytes = 0\nmax_new_files = 5000\nexclude = ['^docs/']\n[[allow]]\nrule = \"github-pat\"\n",
            "repo",
            Origin::Repo,
        )?;
        assert_eq!(c.allow_origin(&finding(&fp)), Some(Origin::Repo));
        assert_eq!(c.exclusion_origin("docs/a.md"), Some(Origin::Repo));
        assert_eq!(
            c.max_new_files, DEFAULT_MAX_NEW_FILES,
            "repo không được nâng ngưỡng R2"
        );
        assert_eq!(c.max_file_bytes(), 0);
        c.strict = true;
        assert_eq!(
            c.max_file_bytes(),
            DEFAULT_MAX_FILE_BYTES,
            "chế độ nghiêm: repo không hạ được"
        );
        c.merge_toml(
            "[[allow]]\nfingerprint = \"abababababababababababababababab\"\n",
            "user",
        )?;
        assert_eq!(c.allow_origin(&finding(&fp)), Some(Origin::User));
        Ok(())
    }
}
