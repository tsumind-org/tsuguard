//! Spike P0-2 - engine B: bộ luật TOML của gitleaks + lọc từ khoá aho-corasick + `regex` (Rust).
//!
//! Mã spike, KHÔNG phải mã sản phẩm: đo độ phủ/tốc độ/kích thước để chốt ADR-0004.
//! Không bao giờ in giá trị bí mật: báo cáo JSON chỉ có tệp, dòng, id luật.
//!
//! Dùng: `spike-engine-b <gitleaks.toml> <thư mục> [báo-cáo.json]`

use std::collections::HashMap;
use std::path::Path;
use std::time::Instant;

use aho_corasick::{AhoCorasick, AhoCorasickBuilder, MatchKind};
use rayon::prelude::*;
use regex::bytes::{Regex, RegexBuilder};
use serde::Deserialize;

const MAX_FILE_BYTES: u64 = 10 * 1024 * 1024;

/// (tệp tương đối, số byte, [(dòng, id luật)])
type FileResult = (String, usize, Vec<(usize, String)>);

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
    regex: Option<String>,
    path: Option<String>,
    entropy: Option<f64>,
    #[serde(default)]
    keywords: Vec<String>,
    #[serde(rename = "secretGroup")]
    secret_group: Option<usize>,
    #[serde(default)]
    allowlists: Vec<RawAllow>,
}

#[derive(Deserialize)]
struct RawConfig {
    #[serde(default)]
    allowlist: RawAllow,
    #[serde(default)]
    rules: Vec<RawRule>,
}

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

struct Rule {
    id: String,
    regex: Option<Regex>,
    path: Option<Regex>,
    entropy: Option<f64>,
    secret_group: Option<usize>,
    allows: Vec<Allow>,
}

struct Engine {
    global: Allow,
    rules: Vec<Rule>,
    /// Luật không có từ khoá: luôn chạy.
    always: Vec<usize>,
    keywords: AhoCorasick,
    keyword_rules: Vec<Vec<usize>>,
}

/// Go/RE2 coi `{` không mở một lượng từ hợp lệ (`{n}`, `{n,}`, `{n,m}`) là ký tự thường; crate `regex` báo lỗi.
/// Thoát những `{` đó (và `}` tương ứng) để giữ đúng nghĩa của Go.
fn go_to_rust(pattern: &str) -> String {
    let chars: Vec<char> = pattern.chars().collect();
    let mut out = String::with_capacity(pattern.len() + 8);
    let mut i = 0;
    let mut in_class = false;
    let mut literal_open = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' && i + 1 < chars.len() {
            out.push(c);
            out.push(chars[i + 1]);
            i += 2;
            continue;
        }
        match c {
            '[' if !in_class => in_class = true,
            ']' if in_class => in_class = false,
            '{' if !in_class => {
                let rest: String = chars[i + 1..].iter().take_while(|&&x| x != '}').collect();
                let closed = chars[i + 1..].contains(&'}');
                let quantifier = closed
                    && !rest.is_empty()
                    && rest.split(',').count() <= 2
                    && rest.split(',').next().is_some_and(|a| !a.is_empty() && a.chars().all(|d| d.is_ascii_digit()))
                    && rest.split(',').nth(1).is_none_or(|b| b.chars().all(|d| d.is_ascii_digit()));
                if !quantifier {
                    out.push_str("\\{");
                    literal_open += 1;
                    i += 1;
                    continue;
                }
            }
            '}' if !in_class && literal_open > 0 => {
                out.push_str("\\}");
                literal_open -= 1;
                i += 1;
                continue;
            }
            _ => {}
        }
        out.push(c);
        i += 1;
    }
    out
}

/// Biên dịch regex cú pháp Go/RE2: thử chế độ byte ASCII (giống `\w` của Go), lỗi thì thử Unicode.
fn compile(pattern: &str) -> Result<Regex, String> {
    let pattern = go_to_rust(pattern);
    let build = |unicode: bool| {
        RegexBuilder::new(&pattern)
            .unicode(unicode)
            .size_limit(64 << 20)
            .dfa_size_limit(64 << 20)
            .build()
    };
    build(false)
        .or_else(|_| build(true))
        .map_err(|e| e.to_string().lines().last().unwrap_or("").to_owned())
}

fn compile_allow(raw: &RawAllow, failures: &mut Vec<String>, owner: &str) -> Allow {
    let mut list = |patterns: &[String]| {
        patterns
            .iter()
            .filter_map(|p| match compile(p) {
                Ok(r) => Some(r),
                Err(e) => {
                    failures.push(format!("{owner} (allowlist): {e} :: {}", p.chars().take(90).collect::<String>()));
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

impl Engine {
    fn load(text: &str) -> Result<(Self, Vec<String>), String> {
        let raw: RawConfig = toml::from_str(text).map_err(|e| e.to_string())?;
        let mut failures = Vec::new();
        let global = compile_allow(&raw.allowlist, &mut failures, "global");
        let mut rules = Vec::new();
        let mut always = Vec::new();
        let mut patterns: Vec<String> = Vec::new();
        let mut keyword_rules: Vec<Vec<usize>> = Vec::new();
        let mut index_of: HashMap<String, usize> = HashMap::new();
        for r in raw.rules {
            let regex = match r.regex.as_deref().map(compile) {
                Some(Ok(re)) => Some(re),
                Some(Err(e)) => {
                    failures.push(format!("{}: {e}", r.id));
                    continue;
                }
                None => None,
            };
            let path = match r.path.as_deref().map(compile) {
                Some(Ok(re)) => Some(re),
                Some(Err(e)) => {
                    failures.push(format!("{} (path): {e}", r.id));
                    continue;
                }
                None => None,
            };
            let allows = r
                .allowlists
                .iter()
                .map(|a| compile_allow(a, &mut failures, &r.id))
                .collect();
            let idx = rules.len();
            if r.keywords.is_empty() {
                always.push(idx);
            }
            for k in &r.keywords {
                let k = k.to_lowercase();
                let slot = *index_of.entry(k.clone()).or_insert_with(|| {
                    patterns.push(k);
                    keyword_rules.push(Vec::new());
                    keyword_rules.len() - 1
                });
                keyword_rules[slot].push(idx);
            }
            rules.push(Rule {
                id: r.id,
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
                keywords,
                keyword_rules,
            },
            failures,
        ))
    }

    fn scan(&self, path: &str, data: &[u8]) -> Vec<(usize, String)> {
        if self.global.paths.iter().any(|p| p.is_match(path.as_bytes())) {
            return Vec::new();
        }
        let mut candidates = vec![false; self.rules.len()];
        for &i in &self.always {
            candidates[i] = true;
        }
        for m in self.keywords.find_overlapping_iter(data) {
            for &i in &self.keyword_rules[m.pattern().as_usize()] {
                candidates[i] = true;
            }
        }
        let line_starts: Vec<usize> = std::iter::once(0)
            .chain(memchr_all(b'\n', data).map(|i| i + 1))
            .collect();
        let line_of = |offset: usize| line_starts.partition_point(|&s| s <= offset);
        let mut out = Vec::new();
        for (i, rule) in self.rules.iter().enumerate() {
            if !candidates[i] {
                continue;
            }
            if let Some(p) = &rule.path
                && !p.is_match(path.as_bytes())
            {
                continue;
            }
            let Some(re) = &rule.regex else {
                if rule.path.is_some() {
                    out.push((0, rule.id.clone()));
                }
                continue;
            };
            for caps in re.captures_iter(data) {
                let Some(whole) = caps.get(0) else { continue };
                let secret = match rule.secret_group {
                    Some(g) => caps.get(g),
                    None => caps.iter().skip(1).flatten().find(|m| !m.is_empty()),
                }
                .unwrap_or(whole);
                let secret = secret.as_bytes();
                if rule.entropy.is_some_and(|min| shannon(secret) < min) {
                    continue;
                }
                let line_no = line_of(whole.start());
                let line = line_bytes(data, &line_starts, line_no);
                let ctx = Ctx {
                    path,
                    secret,
                    matched: whole.as_bytes(),
                    line,
                };
                if allowed(&self.global, &ctx) || rule.allows.iter().any(|a| allowed(a, &ctx)) {
                    continue;
                }
                out.push((line_no, rule.id.clone()));
            }
        }
        out
    }
}

struct Ctx<'a> {
    path: &'a str,
    secret: &'a [u8],
    matched: &'a [u8],
    line: &'a [u8],
}

fn allowed(a: &Allow, c: &Ctx) -> bool {
    let target = match a.target {
        Target::Secret => c.secret,
        Target::Match => c.matched,
        Target::Line => c.line,
    };
    let lower = c.secret.to_ascii_lowercase();
    let mut checks = Vec::new();
    if !a.regexes.is_empty() {
        checks.push(a.regexes.iter().any(|r| r.is_match(target)));
    }
    if !a.paths.is_empty() {
        checks.push(a.paths.iter().any(|r| r.is_match(c.path.as_bytes())));
    }
    if !a.stopwords.is_empty() {
        checks.push(
            a.stopwords
                .iter()
                .any(|s| lower.windows(s.len().max(1)).any(|w| w == s.as_slice())),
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

fn line_bytes<'a>(data: &'a [u8], starts: &[usize], line_no: usize) -> &'a [u8] {
    let start = starts.get(line_no.saturating_sub(1)).copied().unwrap_or(0);
    let end = starts.get(line_no).copied().unwrap_or(data.len());
    &data[start..end.max(start)]
}

fn memchr_all(needle: u8, hay: &[u8]) -> impl Iterator<Item = usize> + '_ {
    hay.iter()
        .enumerate()
        .filter(move |(_, b)| **b == needle)
        .map(|(i, _)| i)
}

fn shannon(data: &[u8]) -> f64 {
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

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("dùng: spike-engine-b <gitleaks.toml> <thư mục> [báo-cáo.json]");
        std::process::exit(2);
    }
    let t0 = Instant::now();
    let text = std::fs::read_to_string(&args[1]).unwrap_or_default();
    let (engine, failures) = match Engine::load(&text) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("lỗi nạp luật: {e}");
            std::process::exit(2);
        }
    };
    let load_ms = t0.elapsed().as_millis();
    let root = Path::new(&args[2]);
    let files: Vec<_> = walkdir::WalkDir::new(root)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
        .filter(|e| e.metadata().map(|m| m.len() <= MAX_FILE_BYTES).unwrap_or(false))
        .map(|e| e.into_path())
        .collect();
    let t1 = Instant::now();
    let results: Vec<FileResult> = files
        .par_iter()
        .filter_map(|p| {
            let data = std::fs::read(p).ok()?;
            if data.iter().take(8192).any(|&b| b == 0) {
                return None; // tệp nhị phân
            }
            let rel = p.strip_prefix(root).unwrap_or(p).to_string_lossy().into_owned();
            let hits = engine.scan(&rel, &data);
            Some((rel, data.len(), hits))
        })
        .collect();
    let scan = t1.elapsed();
    let bytes: usize = results.iter().map(|r| r.1).sum();
    let findings: Vec<serde_json::Value> = results
        .iter()
        .flat_map(|(f, _, hits)| {
            hits.iter()
                .map(move |(l, id)| serde_json::json!({"file": f, "line": l, "rule": id}))
        })
        .collect();
    eprintln!(
        "luật: {} nạp, {} lỗi biên dịch; nạp {} ms; tệp văn bản: {}; {:.1} MB; quét {:.2} s ({:.1} MB/s); phát hiện: {}",
        engine.rules.len(),
        failures.len(),
        load_ms,
        results.len(),
        bytes as f64 / 1e6,
        scan.as_secs_f64(),
        bytes as f64 / 1e6 / scan.as_secs_f64().max(1e-9),
        findings.len()
    );
    for f in &failures {
        eprintln!("  biên dịch lỗi: {f}");
    }
    if let Some(out) = args.get(3) {
        let _ = std::fs::write(out, serde_json::to_vec(&findings).unwrap_or_default());
    }
}
