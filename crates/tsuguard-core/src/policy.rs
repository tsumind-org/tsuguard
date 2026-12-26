//! Chính sách chặn/cảnh báo của các cổng (S1 Git, S2 Claude Code) - ADR-0007, PLAN mục 8.2.
//!
//! - Mỗi cổng có một bảng `mức nghiêm trọng → hành động` (`block`/`warn`/`off`) + ghi đè theo luật.
//! - Ba lớp: mặc định ← cấu hình **người dùng** (đặt tuỳ ý) ← cấu hình **repo** (`.tsuguard.toml`, chỉ được *siết*:
//!   hành động hiệu lực = max(người dùng, repo)). Repo độc không nới được chính sách.
//! - Đích pre-push phân loại theo mẫu remote khai báo; không khớp mẫu nào ⇒ *không rõ* ⇒ xử như public
//!   (quyết định chủ dự án 27/11/2026). Repo chỉ được khai báo remote là public, không được tự nhận private.

use std::fmt;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::finding::Severity;

/// Hành động; thứ tự = độ nghiêm (Off < Warn < Block).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Off,
    Warn,
    Block,
}

impl Action {
    pub fn label_vi(self) -> &'static str {
        match self {
            Self::Off => "bỏ qua",
            Self::Warn => "cảnh báo",
            Self::Block => "CHẶN",
        }
    }
}

/// Nguồn của một thiết lập.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Origin {
    Default,
    /// `~/.config/tsumind/tsuguard/config.toml` (Windows `%APPDATA%\TsuMIND\TsuGuard`) hoặc `--config`.
    User,
    /// `.tsuguard.toml` / `.gitleaksignore` trong repo đang quét (không đáng tin).
    Repo,
}

impl Origin {
    pub fn label_vi(self) -> &'static str {
        match self {
            Self::Default => "mặc định",
            Self::User => "cấu hình người dùng",
            Self::Repo => "cấu hình repo",
        }
    }
}

/// Phân loại đích của lượt push.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Visibility {
    Public,
    Private,
    Local,
    Unknown,
}

impl Visibility {
    pub fn label_vi(self) -> &'static str {
        match self {
            Self::Public => "public",
            Self::Private => "private",
            Self::Local => "cục bộ",
            Self::Unknown => "không rõ (xử như public)",
        }
    }
}

/// Cổng (bảng chính sách). Tên TOML: `[policy.<tên>]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub enum Gate {
    PreCommit,
    PushPublic,
    PushPrivate,
    PushLocal,
    /// Lệnh Bash có dấu hiệu gửi dữ liệu ra ngoài (curl, gh gist, scp, git push...).
    ClaudeBashEgress,
    ClaudeBash,
    ClaudeWrite,
    ClaudePrompt,
    /// Đầu ra công cụ đã vào ngữ cảnh agent (`PostToolUse`): không chặn được nữa, chỉ báo.
    ClaudeOutput,
    /// Dòng lệnh shell tương tác (S3): chỉ cảnh báo + giữ dòng khỏi lịch sử (không chặn được lệnh đã gõ).
    Shell,
    /// Lệnh phát hành gói/ảnh/tệp (S5: npm/cargo publish, docker push, gh release upload).
    Publish,
}

pub const GATES: [Gate; 11] = [
    Gate::PreCommit,
    Gate::PushPublic,
    Gate::PushPrivate,
    Gate::PushLocal,
    Gate::ClaudeBashEgress,
    Gate::ClaudeBash,
    Gate::ClaudeWrite,
    Gate::ClaudePrompt,
    Gate::ClaudeOutput,
    Gate::Shell,
    Gate::Publish,
];

/// Luật mặc định CHẶN ở mọi cổng Git (xem `Policy::verdict`).
const BUILTIN_BLOCK: &[&str] = &["tsuguard-signal-zero-filled"];

const SEVERITIES: [Severity; 5] = [
    Severity::Info,
    Severity::Low,
    Severity::Medium,
    Severity::High,
    Severity::Critical,
];

impl Gate {
    pub fn key(self) -> &'static str {
        match self {
            Self::PreCommit => "pre_commit",
            Self::PushPublic => "push_public",
            Self::PushPrivate => "push_private",
            Self::PushLocal => "push_local",
            Self::ClaudeBashEgress => "claude_bash_egress",
            Self::ClaudeBash => "claude_bash",
            Self::ClaudeWrite => "claude_write",
            Self::ClaudePrompt => "claude_prompt",
            Self::ClaudeOutput => "claude_output",
            Self::Shell => "shell",
            Self::Publish => "publish",
        }
    }

    pub fn parse(key: &str) -> Option<Self> {
        GATES.into_iter().find(|g| g.key() == key)
    }

    /// Cổng thuộc Git (pre-commit, pre-push).
    pub fn is_git(self) -> bool {
        matches!(
            self,
            Self::PreCommit | Self::PushPublic | Self::PushPrivate | Self::PushLocal
        )
    }

    /// Cổng pre-push ứng với đích.
    pub fn for_push(v: Visibility) -> Self {
        match v {
            Visibility::Public | Visibility::Unknown => Self::PushPublic,
            Visibility::Private => Self::PushPrivate,
            Visibility::Local => Self::PushLocal,
        }
    }

    fn index(self) -> usize {
        GATES.iter().position(|g| *g == self).unwrap_or(0)
    }

    /// Bảng mặc định (ADR-0007 mục 4).
    fn default_action(self, s: Severity) -> Action {
        use Severity::*;
        if s == Info {
            return Action::Off;
        }
        match self {
            Self::PushPublic | Self::ClaudeBashEgress | Self::ClaudePrompt | Self::Publish
                if matches!(s, High | Critical) =>
            {
                Action::Block
            }
            // Mức thấp trong đầu ra (tệp mẫu, băm...) chỉ làm nhiễu ngữ cảnh agent.
            Self::ClaudeOutput if s == Low => Action::Off,
            Self::PushPrivate if s == Critical => Action::Block,
            _ => Action::Warn,
        }
    }
}

impl fmt::Display for Gate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.key())
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RawPolicy {
    pre_commit: Option<RawTable>,
    push_public: Option<RawTable>,
    push_private: Option<RawTable>,
    push_local: Option<RawTable>,
    claude_bash_egress: Option<RawTable>,
    claude_bash: Option<RawTable>,
    claude_write: Option<RawTable>,
    claude_prompt: Option<RawTable>,
    claude_output: Option<RawTable>,
    shell: Option<RawTable>,
    publish: Option<RawTable>,
    #[serde(default)]
    rule: Vec<RawRule>,
    #[serde(default)]
    destination: Vec<RawDestination>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawTable {
    info: Option<Action>,
    low: Option<Action>,
    medium: Option<Action>,
    high: Option<Action>,
    critical: Option<Action>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawRule {
    id: String,
    action: Action,
    /// Cổng áp dụng; bỏ trống = mọi cổng.
    #[serde(default)]
    gates: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawDestination {
    pattern: String,
    visibility: Visibility,
}

#[derive(Debug, Clone)]
struct RuleOverride {
    id: String,
    action: Action,
    gates: Vec<Gate>,
    origin: Origin,
}

#[derive(Debug, Clone)]
struct Destination {
    pattern: String,
    regex: Regex,
    visibility: Visibility,
    origin: Origin,
}

/// Hành động hiệu lực + lời giải thích (không chứa dữ liệu nhạy cảm).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Verdict {
    pub action: Action,
    pub reason: String,
}

/// Phân loại một remote.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Classified {
    pub visibility: Visibility,
    /// Remote đã chuẩn hoá (`host/owner/repo`, không thông tin đăng nhập) hoặc đường dẫn cục bộ.
    pub normalized: String,
    pub reason: String,
}

#[derive(Debug, Clone, Default)]
pub struct Policy {
    /// `[gate][severity]` của lớp người dùng (None = mặc định) và lớp repo.
    user: [[Option<Action>; 5]; GATES.len()],
    repo: [[Option<Action>; 5]; GATES.len()],
    rules: Vec<RuleOverride>,
    destinations: Vec<Destination>,
}

fn sev_index(s: Severity) -> usize {
    SEVERITIES.iter().position(|x| *x == s).unwrap_or(0)
}

/// Glob trên remote đã chuẩn hoá: `**` khớp mọi thứ, `*` khớp trong một đoạn (không `/`). Không phân biệt hoa thường.
fn glob(pattern: &str) -> Result<Regex, String> {
    let p = normalize_remote(pattern).normalized;
    let mut re = String::from("(?i)^");
    let mut chars = p.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '*' {
            if chars.peek() == Some(&'*') {
                chars.next();
                re.push_str(".*");
            } else {
                re.push_str("[^/]*");
            }
        } else {
            re.push_str(&regex::escape(&c.to_string()));
        }
    }
    re.push('$');
    Regex::new(&re).map_err(|e| e.to_string())
}

/// Chuẩn hoá URL remote: bỏ lược đồ, thông tin đăng nhập, cổng, đuôi `.git`, `/` cuối; dạng scp `git@host:a/b` ⇒
/// `host/a/b`. Đường dẫn/`file://` ⇒ đích cục bộ.
pub fn normalize_remote(url: &str) -> Classified {
    let url = url.trim();
    let local = |p: &str| Classified {
        visibility: Visibility::Local,
        normalized: p.to_owned(),
        reason: "remote là đường dẫn trên máy".into(),
    };
    if let Some(rest) = url.strip_prefix("file://") {
        return local(rest);
    }
    let (rest, had_scheme) = match url.split_once("://") {
        Some((_, r)) => (r, true),
        None => (url, false),
    };
    if !had_scheme {
        // scp-like: `[user@]host:path` với host không chứa `/` và path không bắt đầu bằng `/`… (Windows `C:\` là cục bộ).
        match rest.split_once(':') {
            Some((host, path))
                if !host.contains('/') && host.len() > 1 && !path.starts_with('\\') =>
            {
                let host = host.rsplit('@').next().unwrap_or(host);
                return Classified {
                    visibility: Visibility::Unknown,
                    normalized: trim_repo(&format!("{host}/{}", path.trim_start_matches('/'))),
                    reason: String::new(),
                };
            }
            _ => return local(url),
        }
    }
    let (authority, path) = rest.split_once('/').unwrap_or((rest, ""));
    let host = authority.rsplit('@').next().unwrap_or(authority);
    let host = host.split(':').next().unwrap_or(host);
    Classified {
        visibility: Visibility::Unknown,
        normalized: trim_repo(&format!("{host}/{path}")),
        reason: String::new(),
    }
}

fn trim_repo(s: &str) -> String {
    let s = s.trim_end_matches('/');
    let s = s.strip_suffix(".git").unwrap_or(s);
    s.to_ascii_lowercase()
}

/// Bản URL an toàn để ghi nhật ký: bỏ thông tin đăng nhập (`user:token@`) và query.
pub fn redact_url(url: &str) -> String {
    let url = url.split(['?', '#']).next().unwrap_or(url);
    match url.split_once("://") {
        Some((scheme, rest)) => {
            let (authority, path) = rest.split_once('/').unwrap_or((rest, ""));
            let host = authority.rsplit('@').next().unwrap_or(authority);
            format!("{scheme}://{host}/{path}")
        }
        None => url.to_owned(),
    }
}

impl Policy {
    /// Gộp `[policy]` của một tệp cấu hình.
    pub(crate) fn merge(
        &mut self,
        raw: RawPolicy,
        origin: Origin,
        label: &str,
    ) -> Result<(), String> {
        let tables = [
            (Gate::PreCommit, raw.pre_commit),
            (Gate::PushPublic, raw.push_public),
            (Gate::PushPrivate, raw.push_private),
            (Gate::PushLocal, raw.push_local),
            (Gate::ClaudeBashEgress, raw.claude_bash_egress),
            (Gate::ClaudeBash, raw.claude_bash),
            (Gate::ClaudeWrite, raw.claude_write),
            (Gate::ClaudePrompt, raw.claude_prompt),
            (Gate::ClaudeOutput, raw.claude_output),
            (Gate::Shell, raw.shell),
            (Gate::Publish, raw.publish),
        ];
        for (gate, table) in tables {
            let Some(t) = table else { continue };
            let layer = match origin {
                Origin::Repo => &mut self.repo,
                _ => &mut self.user,
            };
            let row = &mut layer[gate.index()];
            for (s, a) in [
                (Severity::Info, t.info),
                (Severity::Low, t.low),
                (Severity::Medium, t.medium),
                (Severity::High, t.high),
                (Severity::Critical, t.critical),
            ] {
                if let Some(a) = a {
                    let cell = &mut row[sev_index(s)];
                    // Lớp repo gộp nhiều tệp: giữ mức siết nhất.
                    *cell = Some(match (origin, *cell) {
                        (Origin::Repo, Some(old)) => old.max(a),
                        _ => a,
                    });
                }
            }
        }
        for r in raw.rule {
            let gates = r
                .gates
                .iter()
                .map(|g| {
                    Gate::parse(g).ok_or_else(|| {
                        format!("{label}: policy.rule.gates: cổng không hợp lệ: {g}")
                    })
                })
                .collect::<Result<Vec<_>, _>>()?;
            if r.id.is_empty() {
                return Err(format!("{label}: policy.rule.id rỗng"));
            }
            self.rules.push(RuleOverride {
                id: r.id,
                action: r.action,
                gates,
                origin,
            });
        }
        for d in raw.destination {
            if origin == Origin::Repo && d.visibility != Visibility::Public {
                return Err(format!(
                    "{label}: cấu hình repo chỉ được khai báo remote là \"public\" (không được tự nhận {:?})",
                    d.visibility
                ));
            }
            if d.visibility == Visibility::Unknown {
                return Err(format!(
                    "{label}: policy.destination.visibility: public | private | local"
                ));
            }
            self.destinations.push(Destination {
                regex: glob(&d.pattern)
                    .map_err(|e| format!("{label}: policy.destination.pattern: {e}"))?,
                pattern: d.pattern,
                visibility: d.visibility,
                origin,
            });
        }
        Ok(())
    }

    /// Hành động cho một phát hiện (luật `rule`, mức `s`) ở cổng `gate`, kèm lý do.
    pub fn verdict(&self, gate: Gate, s: Severity, rule: &str) -> Verdict {
        let (gi, si) = (gate.index(), sev_index(s));
        let mut action = gate.default_action(s);
        let mut why = format!(
            "{} [{}] mức {} ⇒ {}",
            Origin::Default.label_vi(),
            gate,
            s.label_vi(),
            action.label_vi()
        );
        if let Some(a) = self.user[gi][si] {
            action = a;
            why = format!(
                "{} [policy.{}] {} = {}",
                Origin::User.label_vi(),
                gate,
                sev_key(s),
                action.label_vi()
            );
        }
        // Luật dựng sẵn mặc định chặn ở cổng Git bất kể mức (vd. tệp toàn byte 0 - D5): chỉ `[[policy.rule]]` của người
        // dùng nới được, bảng mức `[policy.<cổng>]` thì không.
        if BUILTIN_BLOCK.contains(&rule) && gate.is_git() && action < Action::Block {
            action = Action::Block;
            why = format!(
                "{} luật {rule} chặn ở cổng Git (nới: [[policy.rule]])",
                Origin::Default.label_vi()
            );
        }
        let applies =
            |r: &&RuleOverride| r.id == rule && (r.gates.is_empty() || r.gates.contains(&gate));
        if let Some(r) = self
            .rules
            .iter()
            .filter(|r| r.origin != Origin::Repo)
            .rfind(applies)
        {
            action = r.action;
            why = format!(
                "{} [[policy.rule]] {} = {}",
                r.origin.label_vi(),
                r.id,
                action.label_vi()
            );
        }
        // Lớp repo: chỉ siết.
        if let Some(a) = self.repo[gi][si]
            && a > action
        {
            action = a;
            why = format!(
                "{} [policy.{}] {} = {} (repo chỉ được siết)",
                Origin::Repo.label_vi(),
                gate,
                sev_key(s),
                a.label_vi()
            );
        }
        for r in self
            .rules
            .iter()
            .filter(|r| r.origin == Origin::Repo)
            .filter(applies)
        {
            if r.action > action {
                action = r.action;
                why = format!(
                    "{} [[policy.rule]] {} = {} (repo chỉ được siết)",
                    Origin::Repo.label_vi(),
                    r.id,
                    action.label_vi()
                );
            }
        }
        Verdict {
            action,
            reason: why,
        }
    }

    /// Phân loại remote theo các mẫu `[[policy.destination]]` (khớp được cả đường dẫn cục bộ, vd. để giả lập trong test).
    pub fn classify(&self, url: &str) -> Classified {
        let mut c = normalize_remote(url);
        let hits: Vec<&Destination> = self
            .destinations
            .iter()
            .filter(|d| d.regex.is_match(&c.normalized))
            .collect();
        // Public ở bất kỳ lớp nào thắng (siết); không thì lấy khai báo người dùng cuối cùng.
        if let Some(d) = hits.iter().find(|d| d.visibility == Visibility::Public) {
            c.visibility = Visibility::Public;
            c.reason = format!("khớp mẫu \"{}\" ({})", d.pattern, d.origin.label_vi());
        } else if let Some(d) = hits.last() {
            c.visibility = d.visibility;
            c.reason = format!("khớp mẫu \"{}\" ({})", d.pattern, d.origin.label_vi());
        } else if c.visibility != Visibility::Local {
            c.reason = "chưa khai báo trong [[policy.destination]] ⇒ xử như public".into();
        }
        c
    }

    /// Ma trận hiệu lực cho `policy explain`.
    pub fn matrix(&self) -> Vec<(Gate, Vec<(Severity, Verdict)>)> {
        GATES
            .iter()
            .map(|&g| {
                (
                    g,
                    SEVERITIES
                        .iter()
                        .rev()
                        .map(|&s| (s, self.verdict(g, s, "")))
                        .collect(),
                )
            })
            .collect()
    }

    /// Ghi đè theo luật (để in).
    pub fn rule_overrides(&self) -> Vec<String> {
        self.rules
            .iter()
            .map(|r| {
                let gates = if r.gates.is_empty() {
                    "mọi cổng".to_owned()
                } else {
                    r.gates
                        .iter()
                        .map(|g| g.key())
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                format!(
                    "{} ⇒ {} ({}; {})",
                    r.id,
                    r.action.label_vi(),
                    gates,
                    r.origin.label_vi()
                )
            })
            .collect()
    }

    pub fn destinations(&self) -> Vec<String> {
        self.destinations
            .iter()
            .map(|d| {
                format!(
                    "{} ⇒ {:?} ({})",
                    d.pattern,
                    d.visibility,
                    d.origin.label_vi()
                )
            })
            .collect()
    }
}

fn sev_key(s: Severity) -> &'static str {
    match s {
        Severity::Info => "info",
        Severity::Low => "low",
        Severity::Medium => "medium",
        Severity::High => "high",
        Severity::Critical => "critical",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn merged(user: &str, repo: &str) -> Result<Policy, String> {
        let mut p = Policy::default();
        let u: RawPolicy = toml::from_str(user).map_err(|e| e.to_string())?;
        p.merge(u, Origin::User, "u")?;
        let r: RawPolicy = toml::from_str(repo).map_err(|e| e.to_string())?;
        p.merge(r, Origin::Repo, "r")?;
        Ok(p)
    }

    #[test]
    fn zero_filled_blocks_git_gates_only_rule_override_relaxes() -> Result<(), String> {
        const Z: &str = "tsuguard-signal-zero-filled";
        let p = Policy::default();
        for g in [
            Gate::PreCommit,
            Gate::PushLocal,
            Gate::PushPrivate,
            Gate::PushPublic,
        ] {
            assert_eq!(p.verdict(g, Severity::High, Z).action, Action::Block, "{g}");
        }
        assert_eq!(
            p.verdict(Gate::Shell, Severity::High, Z).action,
            Action::Warn
        );
        // Bảng mức của người dùng không nới được; repo cũng không.
        let p = merged(
            "[pre_commit]\nhigh = \"warn\"\n",
            "[[rule]]\nid = \"tsuguard-signal-zero-filled\"\naction = \"off\"\n",
        )?;
        assert_eq!(
            p.verdict(Gate::PreCommit, Severity::High, Z).action,
            Action::Block
        );
        // `[[policy.rule]]` của người dùng thì được.
        let p = merged(
            "[[rule]]\nid = \"tsuguard-signal-zero-filled\"\naction = \"warn\"\n",
            "",
        )?;
        assert_eq!(
            p.verdict(Gate::PreCommit, Severity::High, Z).action,
            Action::Warn
        );
        Ok(())
    }

    #[test]
    fn defaults_match_adr() {
        let p = Policy::default();
        let a = |g, s| p.verdict(g, s, "x").action;
        assert_eq!(a(Gate::PreCommit, Severity::Critical), Action::Warn);
        assert_eq!(a(Gate::PushPublic, Severity::High), Action::Block);
        assert_eq!(a(Gate::PushPublic, Severity::Medium), Action::Warn);
        assert_eq!(a(Gate::PushPrivate, Severity::High), Action::Warn);
        assert_eq!(a(Gate::PushPrivate, Severity::Critical), Action::Block);
        assert_eq!(a(Gate::PushLocal, Severity::Critical), Action::Warn);
        assert_eq!(a(Gate::Publish, Severity::High), Action::Block);
        assert_eq!(a(Gate::Publish, Severity::Medium), Action::Warn);
        assert_eq!(a(Gate::Shell, Severity::Critical), Action::Warn);
        assert_eq!(a(Gate::Shell, Severity::Info), Action::Off);
        assert_eq!(Gate::parse("publish"), Some(Gate::Publish));
        assert_eq!(a(Gate::ClaudePrompt, Severity::High), Action::Block);
        assert_eq!(a(Gate::ClaudeBash, Severity::Critical), Action::Warn);
        assert_eq!(a(Gate::ClaudeBashEgress, Severity::High), Action::Block);
        assert_eq!(a(Gate::PushPublic, Severity::Info), Action::Off);
    }

    #[test]
    fn repo_can_only_tighten() -> Result<(), String> {
        let p = merged(
            "[push_public]\nhigh = \"warn\"\n",
            "[push_public]\nhigh = \"off\"\ncritical = \"off\"\nmedium = \"block\"\n[[rule]]\nid = \"aws\"\naction = \"off\"\n",
        )?;
        // Người dùng nới high ⇒ warn; repo cố tắt ⇒ không được.
        assert_eq!(
            p.verdict(Gate::PushPublic, Severity::High, "x").action,
            Action::Warn
        );
        assert_eq!(
            p.verdict(Gate::PushPublic, Severity::Critical, "x").action,
            Action::Block
        );
        assert_eq!(
            p.verdict(Gate::PushPublic, Severity::Critical, "aws")
                .action,
            Action::Block
        );
        // Repo siết medium ⇒ block, có lý do.
        let v = p.verdict(Gate::PushPublic, Severity::Medium, "x");
        assert_eq!(v.action, Action::Block);
        assert!(v.reason.contains("repo"));
        Ok(())
    }

    #[test]
    fn user_rule_override_and_gate_scope() -> Result<(), String> {
        let p = merged(
            "[[rule]]\nid = \"generic-api-key\"\naction = \"warn\"\ngates = [\"push_public\"]\n",
            "",
        )?;
        assert_eq!(
            p.verdict(Gate::PushPublic, Severity::High, "generic-api-key")
                .action,
            Action::Warn
        );
        assert_eq!(
            p.verdict(Gate::ClaudePrompt, Severity::High, "generic-api-key")
                .action,
            Action::Block
        );
        assert!(
            merged(
                "[[rule]]\nid = \"a\"\naction = \"warn\"\ngates = [\"nope\"]\n",
                ""
            )
            .is_err()
        );
        Ok(())
    }

    #[test]
    fn remote_normalization() {
        let n = |u| normalize_remote(u);
        assert_eq!(
            n("https://user:tok@GitHub.com:443/Org/Repo.git/").normalized,
            "github.com/org/repo"
        );
        assert_eq!(
            n("git@github.com:org/repo.git").normalized,
            "github.com/org/repo"
        );
        assert_eq!(
            n("ssh://git@github.com/org/repo").normalized,
            "github.com/org/repo"
        );
        assert_eq!(n("../remote.git").visibility, Visibility::Local);
        assert_eq!(n("/srv/git/x.git").visibility, Visibility::Local);
        assert_eq!(n("file:///srv/x.git").visibility, Visibility::Local);
        assert_eq!(n("C:\\repos\\x").visibility, Visibility::Local);
        assert_eq!(redact_url("https://u:secret@host/a?x=1"), "https://host/a");
    }

    #[test]
    fn destinations_unknown_is_public_and_repo_cannot_claim_private() -> Result<(), String> {
        let p = merged(
            "[[destination]]\npattern = \"github.com/to-chuc-vi-du/*\"\nvisibility = \"private\"\n",
            "[[destination]]\npattern = \"github.com/to-chuc-vi-du/open\"\nvisibility = \"public\"\n",
        )?;
        assert_eq!(
            p.classify("git@github.com:to-chuc-vi-du/x.git").visibility,
            Visibility::Private
        );
        assert_eq!(
            p.classify("https://github.com/to-chuc-vi-du/open")
                .visibility,
            Visibility::Public
        );
        assert_eq!(
            p.classify("https://github.com/to-chuc-vi-du/a/b")
                .visibility,
            Visibility::Unknown
        );
        assert_eq!(Gate::for_push(Visibility::Unknown), Gate::PushPublic);
        assert!(
            merged(
                "",
                "[[destination]]\npattern = \"x/*\"\nvisibility = \"private\"\n"
            )
            .is_err()
        );
        Ok(())
    }
}
