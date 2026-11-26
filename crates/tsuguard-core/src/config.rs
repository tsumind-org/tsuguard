//! Cấu hình quét + danh sách bỏ qua: `.tsuguard.toml` (repo), `$TSUGUARD_HOME/config.toml` (toàn cục) và
//! `.gitleaksignore` (tương thích gitleaks: `tệp:luật:dòng` hoặc `commit:tệp:luật:dòng`).
//!
//! P1 chỉ có phần quét + bỏ qua. Chính sách chặn/cảnh báo (PLAN mục 8.2) thêm ở P2.

use std::collections::HashSet;
use std::path::Path;

use regex::bytes::Regex;
use serde::Deserialize;

use crate::finding::Finding;
use crate::rules::compile;
use crate::secret::Fingerprint;

pub const DEFAULT_MAX_FILE_BYTES: u64 = 10 * 1024 * 1024;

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
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawScan {
    max_file_bytes: Option<u64>,
    #[serde(default)]
    exclude: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawAllow {
    fingerprint: Option<String>,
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
}

/// Cấu hình đã gộp (toàn cục + repo).
#[derive(Debug)]
pub struct Config {
    pub max_file_bytes: u64,
    pub exclude: Vec<Regex>,
    allow: Vec<AllowEntry>,
    /// `.gitleaksignore`: (commit tuỳ chọn, tệp, luật, dòng).
    gitleaks_ignore: HashSet<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            max_file_bytes: DEFAULT_MAX_FILE_BYTES,
            exclude: Vec::new(),
            allow: Vec::new(),
            gitleaks_ignore: HashSet::new(),
        }
    }
}

impl Config {
    /// Gộp một tệp TOML vào cấu hình. Lỗi cú pháp ⇒ `Err` (người dùng phải biết cấu hình bị bỏ).
    pub fn merge_toml(&mut self, text: &str, origin: &str) -> Result<(), String> {
        let raw: RawConfig = toml::from_str(text).map_err(|e| format!("{origin}: {e}"))?;
        if let Some(m) = raw.scan.max_file_bytes {
            self.max_file_bytes = m;
        }
        for p in raw.scan.exclude {
            self.exclude
                .push(compile(&p).map_err(|e| format!("{origin}: scan.exclude: {e}"))?);
        }
        for a in raw.allow {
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
            });
        }
        Ok(())
    }

    /// Đọc tệp nếu có (không có thì bỏ qua).
    pub fn merge_file(&mut self, path: &Path) -> Result<(), String> {
        match std::fs::read_to_string(path) {
            Ok(text) => self.merge_toml(&text, &path.display().to_string()),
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
        self.exclude.iter().any(|r| r.is_match(path.as_bytes()))
    }

    /// Phát hiện có nằm trong danh sách bỏ qua không.
    pub fn is_allowed(&self, f: &Finding) -> bool {
        let short = format!("{}:{}:{}", f.path, f.rule, f.line);
        if self.gitleaks_ignore.contains(&short) {
            return true;
        }
        if let Some(c) = &f.commit
            && self.gitleaks_ignore.contains(&format!("{c}:{short}"))
        {
            return true;
        }
        self.allow.iter().any(|a| {
            a.fingerprint.as_ref().is_none_or(|fp| *fp == f.fingerprint)
                && a.rule.as_deref().is_none_or(|r| r == f.rule)
                && a.path
                    .as_ref()
                    .is_none_or(|p| p.is_match(f.path.as_bytes()))
        })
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
    }
}
