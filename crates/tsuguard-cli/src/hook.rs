//! `tsuguard hook git`: cổng S1 (ADR-0005, ADR-0007). Git gọi cùng một lệnh cho mọi sự kiện đã khai báo và không
//! truyền tên sự kiện ⇒ phân biệt theo tham số: pre-push nhận `<tên remote> <url>` (+ stdin các dòng ref), pre-commit
//! không có tham số. Lỗi nội bộ / hết thời gian ⇒ fail-open (mã 0 + cảnh báo).

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use tsuguard_core::finding::Finding;
use tsuguard_core::policy::{Action, Gate, Visibility, redact_url};
use tsuguard_core::rules::Engine;
use tsuguard_core::scan::{Report, Scanner, repo_root};
use tsuguard_core::secret::FingerprintKey;

use crate::gate::{self, Decision};
use crate::paths;
use crate::scan::{load_config, safe};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    PreCommit,
    PrePush { remote: String, url: String },
}

pub fn parse_event(args: &[String]) -> Result<Event, String> {
    match args {
        [] => Ok(Event::PreCommit),
        [e] if e == "pre-commit" => Ok(Event::PreCommit),
        [remote, url] => Ok(Event::PrePush {
            remote: remote.clone(),
            url: url.clone(),
        }),
        [e, remote, url] if e == "pre-push" => Ok(Event::PrePush {
            remote: remote.clone(),
            url: url.clone(),
        }),
        _ => Err("cách dùng: tsuguard hook git [pre-commit | pre-push <remote> <url>]".into()),
    }
}

/// Một dòng stdin của pre-push: `<local ref> <local sha> <remote ref> <remote sha>`.
#[derive(Debug, PartialEq, Eq)]
pub struct PushRef {
    pub local_sha: String,
    pub remote_sha: String,
}

fn is_sha(s: &str) -> bool {
    matches!(s.len(), 40 | 64) && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn is_zero(s: &str) -> bool {
    s.bytes().all(|b| b == b'0')
}

pub fn parse_push_lines(stdin: &str) -> Vec<PushRef> {
    stdin
        .lines()
        .filter_map(|l| {
            let p: Vec<&str> = l.split_whitespace().collect();
            match p.as_slice() {
                [_, local, _, remote] if is_sha(local) && is_sha(remote) && !is_zero(local) => {
                    Some(PushRef {
                        local_sha: (*local).to_owned(),
                        remote_sha: (*remote).to_owned(),
                    })
                }
                _ => None,
            }
        })
        .collect()
}

/// Tên remote an toàn để ghép vào `--remotes=` (không glob, không tuỳ chọn).
fn safe_remote_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('-')
        && !name.contains("..")
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'/'))
}

/// Đối số `git log` cho một ref (chỉ sha đã kiểm + tên remote đã kiểm).
fn revs_for(r: &PushRef, remote: &str, remote_sha_known: bool) -> Vec<String> {
    if !is_zero(&r.remote_sha) && remote_sha_known {
        return vec![format!("{}..{}", r.remote_sha, r.local_sha)];
    }
    let mut v = vec![r.local_sha.clone()];
    if safe_remote_name(remote) {
        v.push("--not".into());
        v.push(format!("--remotes={remote}"));
    }
    v
}

fn object_exists(dir: &Path, sha: &str) -> bool {
    std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["cat-file", "-e", &format!("{sha}^{{commit}}")])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

struct Outcome {
    text: String,
    blocked: bool,
}

pub fn run_git(args: &[String]) -> ExitCode {
    let event = match parse_event(args) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("tsuguard: {e}");
            return ExitCode::SUCCESS;
        }
    };
    let mut stdin = String::new();
    if matches!(event, Event::PrePush { .. }) {
        // Giới hạn 1 MB: đủ cho hàng nghìn ref.
        let _ = std::io::stdin().take(1 << 20).read_to_string(&mut stdin);
    }
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let timeout = gate::hook_timeout();
    match gate::with_timeout(timeout, move || evaluate(&event, &stdin, &cwd)) {
        Some(Ok(o)) => {
            if !o.text.is_empty() {
                eprint!("{}", o.text);
            }
            if o.blocked {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            }
        }
        Some(Err(e)) => {
            eprintln!(
                "tsuguard: lỗi nội bộ, KHÔNG kiểm được lượt này (cho qua): {}",
                safe(&e)
            );
            ExitCode::SUCCESS
        }
        None => {
            eprintln!(
                "tsuguard: quét quá {} s, KHÔNG kiểm được lượt này (cho qua). Quét tay: tsuguard scan --history",
                timeout.as_secs()
            );
            ExitCode::SUCCESS
        }
    }
}

fn evaluate(event: &Event, stdin: &str, cwd: &Path) -> Result<Outcome, String> {
    let top = repo_root(cwd).ok_or("không phải repo git")?;
    let mut config = load_config(&top, None)?;
    let (gate_kind, header, remote_info) = match event {
        Event::PreCommit => (Gate::PreCommit, "pre-commit".to_owned(), None),
        Event::PrePush { remote, url } => {
            let c = config.policy.classify(url);
            let g = Gate::for_push(c.visibility);
            let head = format!(
                "pre-push → {} ({}{})",
                safe(&redact_url(url)),
                c.visibility.label_vi(),
                if c.reason.is_empty() {
                    String::new()
                } else {
                    format!(": {}", c.reason)
                }
            );
            (g, head, Some((remote.clone(), url.clone(), c.visibility)))
        }
    };
    // Chế độ nghiêm khi ra đích public/không rõ (ADR-0007 mục 5).
    config.strict = matches!(
        remote_info,
        Some((_, _, Visibility::Public | Visibility::Unknown))
    );
    let (engine, _rule_errors) = Engine::builtin()?;
    let key = FingerprintKey::load_or_create(&paths::data_dir().join("fingerprint.key"))
        .map_err(|e| format!("khoá vân tay: {e}"))?;
    let policy = config.policy.clone();
    let scanner = Scanner::new(engine, key, config);
    let report = match &remote_info {
        None => scanner.scan_staged(&top)?,
        Some((remote, _, _)) => {
            let refs = parse_push_lines(stdin);
            let mut merged = Report::default();
            for r in &refs {
                let known = !is_zero(&r.remote_sha) && object_exists(&top, &r.remote_sha);
                let rep = scanner.scan_revs(&top, &revs_for(r, remote, known))?;
                merge(&mut merged, rep);
            }
            merged
        }
    };
    let allow = gate::allow_list();
    let decision = gate::decide(
        report.findings,
        report.repo_suppressed,
        gate_kind,
        &policy,
        &allow,
    );
    if let Some((_, url, _)) = &remote_info {
        gate::log_bypasses(
            &decision,
            &scanner,
            gate_kind,
            &top.display().to_string(),
            &redact_url(url),
        )?;
    }
    Ok(Outcome {
        blocked: decision.blocked(),
        text: render(&decision, &header, gate_kind),
    })
}

fn merge(into: &mut Report, rep: Report) {
    let seen: std::collections::HashSet<(String, String, String)> = into
        .findings
        .iter()
        .map(|f| (f.rule.clone(), f.path.clone(), f.fingerprint.to_string()))
        .collect();
    into.findings.extend(
        rep.findings.into_iter().filter(|f| {
            !seen.contains(&(f.rule.clone(), f.path.clone(), f.fingerprint.to_string()))
        }),
    );
    into.repo_suppressed.extend(rep.repo_suppressed);
    into.stats.commits += rep.stats.commits;
}

fn location(f: &Finding) -> String {
    let mut s = if f.line == 0 {
        safe(&f.path)
    } else {
        format!("{}:{}", safe(&f.path), f.line)
    };
    if let Some(c) = &f.commit {
        s.push_str(&format!(" (commit {})", c.get(..10).unwrap_or(c)));
    }
    s
}

pub fn render(d: &Decision, header: &str, gate_kind: Gate) -> String {
    use std::fmt::Write;
    let mut out = String::new();
    if d.items.is_empty() && d.repo_suppressed == 0 {
        return out;
    }
    let _ = writeln!(out, "Tsu Guard [{header}]: {} phát hiện", d.items.len());
    for i in &d.items {
        let f = &i.finding;
        let tag = if i.bypassed {
            "VƯỢT (TSUGUARD_ALLOW)".to_owned()
        } else {
            i.action.label_vi().to_owned()
        };
        let masked = f
            .masked
            .as_ref()
            .map(|m| format!("  {m}"))
            .unwrap_or_default();
        let _ = writeln!(
            out,
            "  {tag} [{}] {} - {}  {}{masked}",
            f.severity.label_vi(),
            f.rule,
            safe(&f.description),
            location(f)
        );
        let _ = writeln!(out, "      vân tay {}  vì: {}", f.fingerprint, i.reason);
        if i.repo_override_refused {
            let _ = writeln!(
                out,
                "      cấu hình repo (.tsuguard.toml/.gitleaksignore) muốn bỏ qua, nhưng ở cổng này chỉ cấu hình người dùng mới nới được"
            );
        }
    }
    if d.repo_suppressed > 0 {
        let _ = writeln!(
            out,
            "  {} phát hiện bị cấu hình repo bỏ qua (chính sách cho phép).",
            d.repo_suppressed
        );
    }
    if d.blocked() {
        let fps: Vec<String> = d
            .items
            .iter()
            .filter(|i| i.action == Action::Block)
            .map(|i| i.finding.fingerprint.to_string())
            .collect();
        let blocked = || d.items.iter().filter(|i| i.action == Action::Block);
        let corrupt = blocked().any(|i| i.finding.rule == "tsuguard-signal-zero-filled");
        let secret = blocked().any(|i| i.finding.rule != "tsuguard-signal-zero-filled");
        let _ = writeln!(out, "ĐÃ CHẶN ({}).", gate_kind.key());
        if secret {
            let _ = writeln!(
                out,
                "Secret thật: thu hồi/xoay ngay, rồi xoá khỏi commit (git commit --amend / rebase)."
            );
        }
        if corrupt {
            let _ = writeln!(
                out,
                "Tệp toàn byte 0: nghi hỏng ổ đĩa/hệ tệp - dừng sao lưu/commit đè, chạy `git fsck --full`, khôi phục tệp từ remote."
            );
        }
        let verb = if gate_kind == Gate::PreCommit {
            "commit"
        } else {
            "push"
        };
        let _ = writeln!(
            out,
            "Dương tính giả, vượt từng phát hiện (có ghi nhật ký): TSUGUARD_ALLOW={} git {verb} ...",
            fps.join(",")
        );
        let _ = writeln!(out, "Xem chính sách: tsuguard policy explain");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_from_args() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(parse_event(&[]), Ok(Event::PreCommit));
        assert!(matches!(
            parse_event(&s(&["origin", "../r.git"])),
            Ok(Event::PrePush { .. })
        ));
        assert!(matches!(
            parse_event(&s(&["pre-push", "o", "u"])),
            Ok(Event::PrePush { .. })
        ));
        assert!(parse_event(&s(&["a", "b", "c", "d"])).is_err());
    }

    #[test]
    fn push_lines_and_revs() {
        let a = "a".repeat(40);
        let z = "0".repeat(40);
        let b = "b".repeat(40);
        let stdin = format!(
            "refs/heads/x {a} refs/heads/x {z}\nrefs/heads/y {z} refs/heads/y {b}\nrefs/heads/m {a} refs/heads/m {b}\ngarbage\n--x {a} y -z\n"
        );
        let r = parse_push_lines(&stdin);
        assert_eq!(r.len(), 2, "{r:?}");
        assert_eq!(
            revs_for(&r[0], "origin", false),
            vec![a.clone(), "--not".into(), "--remotes=origin".into()]
        );
        assert_eq!(revs_for(&r[1], "origin", true), vec![format!("{b}..{a}")]);
        assert_eq!(revs_for(&r[1], "../r.git", false), vec![a.clone()]);
        assert_eq!(revs_for(&r[0], "-x", false), vec![a]);
    }
}
