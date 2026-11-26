//! Bộ luật tương thích gitleaks + engine quét (ADR-0004, phương án B).
//!
//! Luồng: lọc từ khoá aho-corasick (không phân biệt hoa thường) → regex của luật ứng viên → entropy Shannon →
//! allowlist toàn cục/theo luật (`regexTarget`, `condition`, `stopwords`). Luật chỉ có `path` khớp theo tên tệp, kể cả
//! tệp nhị phân. Giá trị bắt được nằm trong [`Secret`], không bao giờ rời khỏi engine dưới dạng in được.

mod regex_compat;

use std::collections::HashMap;

use aho_corasick::{AhoCorasick, AhoCorasickBuilder, MatchKind};
use regex::bytes::Regex;
use serde::{Deserialize, Serialize};

pub use regex_compat::{compile, go_to_rust};

use crate::secret::Secret;

/// Bộ luật gitleaks ghim (MIT, `rules/NOTICE.md`).
pub const GITLEAKS_TOML: &str = include_str!("../../../../rules/gitleaks-v8.30.1.toml");
pub const GITLEAKS_SHA256: &str =
    "e163e53b9e7e8a8511e77271e2b323ed057759542a6d988258afe3a1fa329caf";
/// Luật riêng Tsu Guard.
pub const TSUGUARD_TOML: &str = include_str!("../../../../rules/tsuguard.toml");

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Confidence {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    Credential,
    PrivateKey,
    SigningKey,
    DatabaseUri,
    DatabaseDump,
    BrowserProfile,
    Keystore,
    PersonalPath,
}

#[derive(Deserialize, Default)]
struct RawAllow {
    #[serde(default)]
    regexes: Vec<String>,
    #[serde(default)]
    paths: Vec<String>,
    #[serde(default)]
    stopwords: Vec<String>,
    #[serde(default, rename = "regexTarget")]
    regex_target: Option<String>,
    #[serde(default)]
    condition: Option<String>,
}

#[derive(Deserialize)]
struct RawRule {
    id: String,
    #[serde(default)]
    description: String,
    regex: Option<String>,
    path: Option<String>,
    entropy: Option<f64>,
    #[serde(default)]
    keywords: Vec<String>,
    #[serde(rename = "secretGroup")]
    secret_group: Option<usize>,
    #[serde(default)]
    allowlists: Vec<RawAllow>,
    #[serde(default, rename = "tsuguardKind")]
    kind: Option<Kind>,
    #[serde(default, rename = "tsuguardConfidence")]
    confidence: Option<Confidence>,
}

#[derive(Deserialize)]
struct RawConfig {
    #[serde(default)]
    allowlist: RawAllow,
    #[serde(default)]
    rules: Vec<RawRule>,
}

#[derive(Clone, Copy)]
enum Target {
    Secret,
    Match,
    Line,
}

struct Allow {
    regexes: Vec<Regex>,
    paths: Vec<Regex>,
    stopwords: Vec<Vec<u8>>,
    target: Target,
    and: bool,
}

/// Một luật đã biên dịch.
pub struct Rule {
    pub id: String,
    pub description: String,
    pub kind: Kind,
    /// Độ tin cậy gốc trước lớp kiểm hình thức.
    pub confidence: Confidence,
    regex: Option<Regex>,
    path: Option<Regex>,
    entropy: Option<f64>,
    secret_group: Option<usize>,
    allows: Vec<Allow>,
}

impl Rule {
    /// Luật chỉ xét tên tệp (không có regex nội dung).
    pub fn is_path_only(&self) -> bool {
        self.regex.is_none() && self.path.is_some()
    }

    /// Luật "chung chung" (bắt theo tên biến): nhường cho luật cụ thể khi trùng vị trí.
    pub fn is_generic(&self) -> bool {
        self.rank() < 2
    }

    /// Hạng khi hai luật bắt chồng lên nhau: cụ thể (2) > luật chung của Tsu Guard (1) > `generic-api-key` (0).
    fn rank(&self) -> u8 {
        match self.id.as_str() {
            "generic-api-key" => 0,
            "tsuguard-generic-password" | "tsuguard-env-password" => 1,
            _ => 2,
        }
    }
}

/// Lỗi biên dịch một luật/allowlist (luật đó bị bỏ, các luật khác vẫn chạy).
#[derive(Debug, Clone)]
pub struct RuleError {
    pub rule: String,
    pub message: String,
}

/// Một phát hiện thô của engine. Vị trí tính trong đoạn được quét.
#[derive(Debug)]
pub struct Hit {
    pub rule: usize,
    /// `None` với luật chỉ xét tên tệp hoặc luật đánh dấu cả tệp.
    pub secret: Option<Secret>,
    /// Dòng (đếm từ 1, 0 = cả tệp) và cột byte (đếm từ 1).
    pub line: usize,
    pub column: usize,
    /// Khoảng byte của secret trong đoạn (để khử trùng lặp, kiểm hình thức).
    pub span: (usize, usize),
}

pub struct Engine {
    global: Allow,
    rules: Vec<Rule>,
    always: Vec<usize>,
    path_rules: Vec<usize>,
    keywords: AhoCorasick,
    keyword_rules: Vec<Vec<usize>>,
}

impl Engine {
    /// Bộ luật mặc định: gitleaks ghim + luật Tsu Guard.
    pub fn builtin() -> Result<(Self, Vec<RuleError>), String> {
        Self::from_sources(&[GITLEAKS_TOML, TSUGUARD_TOML])
    }

    /// Nạp nhiều tệp TOML theo thứ tự; luật trùng `id` thì bản sau thay bản trước, allowlist toàn cục cộng dồn.
    pub fn from_sources(sources: &[&str]) -> Result<(Self, Vec<RuleError>), String> {
        let mut errors = Vec::new();
        let mut global = Allow {
            regexes: Vec::new(),
            paths: Vec::new(),
            stopwords: Vec::new(),
            target: Target::Secret,
            and: false,
        };
        let mut raw_rules: Vec<RawRule> = Vec::new();
        for text in sources {
            let raw: RawConfig = toml::from_str(text).map_err(|e| e.to_string())?;
            let g = compile_allow(&raw.allowlist, &mut errors, "allowlist toàn cục");
            global.regexes.extend(g.regexes);
            global.paths.extend(g.paths);
            global.stopwords.extend(g.stopwords);
            for r in raw.rules {
                raw_rules.retain(|x| x.id != r.id);
                raw_rules.push(r);
            }
        }
        let mut rules = Vec::new();
        let mut always = Vec::new();
        let mut path_rules = Vec::new();
        let mut patterns: Vec<String> = Vec::new();
        let mut keyword_rules: Vec<Vec<usize>> = Vec::new();
        let mut slot_of: HashMap<String, usize> = HashMap::new();
        for r in raw_rules {
            let mut fail = |what: &str, e: String| {
                errors.push(RuleError {
                    rule: r.id.clone(),
                    message: format!("{what}: {e}"),
                })
            };
            let regex = match r.regex.as_deref().map(compile) {
                Some(Ok(re)) => Some(re),
                Some(Err(e)) => {
                    fail("regex", e);
                    continue;
                }
                None => None,
            };
            let path = match r.path.as_deref().map(compile) {
                Some(Ok(re)) => Some(re),
                Some(Err(e)) => {
                    fail("path", e);
                    continue;
                }
                None => None,
            };
            if regex.is_none() && path.is_none() {
                continue;
            }
            let allows = r
                .allowlists
                .iter()
                .map(|a| compile_allow(a, &mut errors, &r.id))
                .collect();
            let idx = rules.len();
            if regex.is_none() {
                path_rules.push(idx);
            } else if r.keywords.is_empty() {
                always.push(idx);
            }
            if regex.is_some() {
                for k in &r.keywords {
                    let k = k.to_lowercase();
                    let slot = *slot_of.entry(k.clone()).or_insert_with(|| {
                        patterns.push(k);
                        keyword_rules.push(Vec::new());
                        keyword_rules.len() - 1
                    });
                    keyword_rules[slot].push(idx);
                }
            }
            let (kind, confidence) = classify(&r, regex.is_some());
            rules.push(Rule {
                id: r.id,
                description: r.description,
                kind: r.kind.unwrap_or(kind),
                confidence: r.confidence.unwrap_or(confidence),
                regex,
                path,
                entropy: r.entropy,
                secret_group: r.secret_group,
                allows,
            });
        }
        let keywords = AhoCorasickBuilder::new()
            .ascii_case_insensitive(true)
            .match_kind(MatchKind::Standard)
            .build(&patterns)
            .map_err(|e| e.to_string())?;
        Ok((
            Self {
                global,
                rules,
                always,
                path_rules,
                keywords,
                keyword_rules,
            },
            errors,
        ))
    }

    pub fn rules(&self) -> &[Rule] {
        &self.rules
    }

    pub fn rule(&self, idx: usize) -> &Rule {
        &self.rules[idx]
    }

    /// Đường dẫn bị allowlist toàn cục bỏ qua (lockfile, `node_modules/`, ảnh...).
    pub fn path_ignored(&self, path: &str) -> bool {
        self.global
            .paths
            .iter()
            .any(|p| p.is_match(path.as_bytes()))
    }

    /// Luật chỉ xét tên tệp. `path` dùng `/`, tương đối với gốc quét.
    pub fn scan_path(&self, path: &str) -> Vec<Hit> {
        if self.path_ignored(path) {
            return Vec::new();
        }
        self.path_rules
            .iter()
            .filter(|&&i| {
                self.rules[i]
                    .path
                    .as_ref()
                    .is_some_and(|p| p.is_match(path.as_bytes()))
            })
            .map(|&i| Hit {
                rule: i,
                secret: None,
                line: 0,
                column: 0,
                span: (0, 0),
            })
            .collect()
    }

    /// Quét nội dung văn bản của một đoạn (`path` để xét allowlist/luật theo đường dẫn).
    pub fn scan(&self, path: &str, data: &[u8]) -> Vec<Hit> {
        if self.path_ignored(path) {
            return Vec::new();
        }
        let mut candidates = vec![false; self.rules.len()];
        let mut any = false;
        for &i in &self.always {
            candidates[i] = true;
            any = true;
        }
        for m in self.keywords.find_overlapping_iter(data) {
            for &i in &self.keyword_rules[m.pattern().as_usize()] {
                candidates[i] = true;
                any = true;
            }
        }
        if !any {
            return Vec::new();
        }
        let mut lines: Option<Vec<usize>> = None;
        let mut out = Vec::new();
        for (i, rule) in self.rules.iter().enumerate() {
            if !candidates[i] {
                continue;
            }
            let Some(re) = &rule.regex else { continue };
            if let Some(p) = &rule.path
                && !p.is_match(path.as_bytes())
            {
                continue;
            }
            for caps in re.captures_iter(data) {
                let Some(whole) = caps.get(0) else { continue };
                let secret = match rule.secret_group {
                    Some(g) => caps.get(g),
                    None => caps.iter().skip(1).flatten().find(|m| !m.is_empty()),
                }
                .unwrap_or(whole);
                let value = secret.as_bytes();
                if rule.entropy.is_some_and(|min| shannon(value) < min) {
                    continue;
                }
                let starts = lines.get_or_insert_with(|| line_starts(data));
                let line_no = starts.partition_point(|&s| s <= secret.start());
                let line_start = starts.get(line_no.saturating_sub(1)).copied().unwrap_or(0);
                let line_end = starts
                    .get(line_no)
                    .copied()
                    .unwrap_or(data.len())
                    .max(line_start);
                let ctx = Ctx {
                    path,
                    secret: value,
                    matched: whole.as_bytes(),
                    line: &data[line_start..line_end],
                };
                if allowed(&self.global, &ctx) || rule.allows.iter().any(|a| allowed(a, &ctx)) {
                    continue;
                }
                out.push(Hit {
                    rule: i,
                    secret: Some(Secret::new(value)),
                    line: line_no,
                    column: secret.start() - line_start + 1,
                    span: (secret.start(), secret.end()),
                });
            }
        }
        self.dedupe(out)
    }

    /// Luật chung chung nhường luật cụ thể khi khoảng secret chồng nhau; cùng luật cùng khoảng chỉ giữ một.
    fn dedupe(&self, mut hits: Vec<Hit>) -> Vec<Hit> {
        if hits.len() < 2 {
            return hits;
        }
        hits.sort_by_key(|h| (h.span.0, h.rule));
        let overlaps = |a: (usize, usize), b: (usize, usize)| a.0 < b.1 && b.0 < a.1;
        let ranked: Vec<((usize, usize), u8)> = hits
            .iter()
            .map(|h| (h.span, self.rules[h.rule].rank()))
            .collect();
        let mut seen = std::collections::HashSet::new();
        hits.retain(|h| {
            if !seen.insert((h.rule, h.span)) {
                return false;
            }
            let mine = self.rules[h.rule].rank();
            !ranked.iter().any(|&(s, r)| r > mine && overlaps(s, h.span))
        });
        hits
    }
}

/// Phân loại luật gitleaks (không có trường `tsuguard*`): luật bắt theo tiền tố riêng của nhà cung cấp ⇒ cao; luật
/// bắt theo tên biến (`[\w.-]{0,50}?(?i:...)`) ⇒ trung bình; `generic-api-key` ⇒ thấp.
fn classify(r: &RawRule, has_regex: bool) -> (Kind, Confidence) {
    let id = r.id.as_str();
    let kind = match id {
        "private-key" => Kind::PrivateKey,
        "pkcs12-file" => Kind::Keystore,
        _ => Kind::Credential,
    };
    let confidence = match id {
        "generic-api-key" => Confidence::Low,
        "private-key" => Confidence::Medium,
        _ if !has_regex => Confidence::Medium,
        _ => {
            let re = r.regex.as_deref().unwrap_or("");
            if re.starts_with(r"[\w.-]{0,50}?") || re.contains(r"(?i:[\w.-]{0,50}?") {
                Confidence::Medium
            } else {
                Confidence::High
            }
        }
    };
    (kind, confidence)
}

struct Ctx<'a> {
    path: &'a str,
    secret: &'a [u8],
    matched: &'a [u8],
    line: &'a [u8],
}

fn compile_allow(raw: &RawAllow, errors: &mut Vec<RuleError>, owner: &str) -> Allow {
    let mut list = |patterns: &[String]| {
        patterns
            .iter()
            .filter_map(|p| match compile(p) {
                Ok(r) => Some(r),
                Err(e) => {
                    errors.push(RuleError {
                        rule: owner.to_owned(),
                        message: format!("allowlist: {e}"),
                    });
                    None
                }
            })
            .collect::<Vec<_>>()
    };
    Allow {
        regexes: list(&raw.regexes),
        paths: list(&raw.paths),
        stopwords: raw
            .stopwords
            .iter()
            .filter(|s| !s.is_empty())
            .map(|s| s.to_lowercase().into_bytes())
            .collect(),
        target: match raw.regex_target.as_deref() {
            Some("match") => Target::Match,
            Some("line") => Target::Line,
            _ => Target::Secret,
        },
        and: raw.condition.as_deref() == Some("AND"),
    }
}

fn allowed(a: &Allow, c: &Ctx) -> bool {
    let target = match a.target {
        Target::Secret => c.secret,
        Target::Match => c.matched,
        Target::Line => c.line,
    };
    let mut checks = Vec::with_capacity(3);
    if !a.regexes.is_empty() {
        checks.push(a.regexes.iter().any(|r| r.is_match(target)));
    }
    if !a.paths.is_empty() {
        checks.push(a.paths.iter().any(|r| r.is_match(c.path.as_bytes())));
    }
    if !a.stopwords.is_empty() {
        let lower = c.secret.to_ascii_lowercase();
        checks.push(
            a.stopwords
                .iter()
                .any(|s| memchr::memmem::find(&lower, s).is_some()),
        );
    }
    if checks.is_empty() {
        return false;
    }
    if a.and {
        checks.iter().all(|&b| b)
    } else {
        checks.iter().any(|&b| b)
    }
}

fn line_starts(data: &[u8]) -> Vec<usize> {
    std::iter::once(0)
        .chain(memchr::memchr_iter(b'\n', data).map(|i| i + 1))
        .collect()
}

/// Entropy Shannon (bit/ký tự) theo byte.
pub fn shannon(data: &[u8]) -> f64 {
    if data.is_empty() {
        return 0.0;
    }
    let mut counts = [0usize; 256];
    for &b in data {
        counts[b as usize] += 1;
    }
    let len = data.len() as f64;
    counts
        .iter()
        .filter(|&&c| c > 0)
        .map(|&c| {
            let p = c as f64 / len;
            -p * p.log2()
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hash::sha256_hex;

    fn engine() -> Engine {
        let Ok((e, errors)) = Engine::builtin() else {
            panic!("nạp luật lỗi");
        };
        assert!(errors.is_empty(), "luật lỗi: {errors:?}");
        e
    }

    #[test]
    fn ruleset_pinned_sha256() {
        assert_eq!(sha256_hex(GITLEAKS_TOML.as_bytes()), GITLEAKS_SHA256);
    }

    #[test]
    fn all_rules_compile() {
        let e = engine();
        assert!(e.rules().len() >= 222 + 10, "{}", e.rules().len());
    }

    #[test]
    fn finds_line_and_column_without_exposing_debug() {
        let e = engine();
        let token = ["xoxb-", "123456789012-1234567890123-", &"Ab1".repeat(8)].concat();
        let data = format!("a = 1\n  SLACK = \"{token}\"\n");
        let hits = e.scan("x.env", data.as_bytes());
        assert_eq!(hits.len(), 1, "{hits:?}");
        assert_eq!(e.rule(hits[0].rule).id, "slack-bot-token");
        assert_eq!((hits[0].line, hits[0].column), (2, 12));
        assert!(!format!("{hits:?}").contains(&token));
    }

    #[test]
    fn generic_yields_to_specific() {
        let e = engine();
        let token = ["glpat-", "aB3dE5gH7jK9mN1pQ2rS"].concat();
        let hits = e.scan("a.py", format!("api_token = \"{token}\"\n").as_bytes());
        let ids: Vec<_> = hits.iter().map(|h| e.rule(h.rule).id.as_str()).collect();
        assert_eq!(ids, ["gitlab-pat"]);
    }

    #[test]
    fn path_rules_and_global_path_allowlist() {
        let e = engine();
        let ids = |p: &str| -> Vec<String> {
            e.scan_path(p)
                .iter()
                .map(|h| e.rule(h.rule).id.clone())
                .collect()
        };
        assert_eq!(ids("lh/Default/Cookies"), ["tsuguard-browser-profile"]);
        assert_eq!(ids("app/release.jks"), ["tsuguard-keystore-file"]);
        assert_eq!(
            ids("backup/tsudev-truoc-drop.sql"),
            ["tsuguard-db-dump-file"]
        );
        assert!(ids("src/main.rs").is_empty());
        assert!(
            e.scan("node_modules/x/a.js", b"password = \"Zx9!kq2Lm#pw8Rt\"")
                .is_empty()
        );
    }

    #[test]
    fn placeholders_not_reported() {
        let e = engine();
        for line in [
            "password = \"${DB_PASSWORD}\"",
            "password = \"changeme\"",
            "DATABASE_URL=postgres://app:${PGPASS}@db:5432/app",
            "password = os.environ[\"DB_PASSWORD\"]",
        ] {
            let hits = e.scan("a.py", line.as_bytes());
            assert!(
                hits.is_empty(),
                "{line}: {:?}",
                hits.iter().map(|h| &e.rule(h.rule).id).collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn hostile_rules_rejected_not_panicking() {
        let bad = "[[rules]]\nid = \"x\"\nregex = '''(unclosed'''\n[[rules]]\nid = \"y\"\nregex = '''a+'''\nkeywords=[\"a\"]\n";
        let Ok((e, errors)) = Engine::from_sources(&[bad]) else {
            panic!("toml hợp lệ");
        };
        assert_eq!(errors.len(), 1);
        assert_eq!(e.rules().len(), 1);
        assert!(Engine::from_sources(&["not = [toml"]).is_err());
    }

    #[test]
    fn entropy_known_values() {
        assert_eq!(shannon(b""), 0.0);
        assert_eq!(shannon(b"aaaa"), 0.0);
        assert!((shannon(b"abcd") - 2.0).abs() < 1e-9);
    }
}
