//! Phần "Cổng Git" của `tsuguard posture`: đã cài chưa, Git đủ mới chưa, repo nào đang tắt cổng
//! (`hook.tsuguard.enabled=false`, ADR-0005 mục 4). Chỉ đọc tệp `.git/config`, không chạy git trong repo lạ.

use std::path::{Path, PathBuf};

use crate::install::{MIN_GIT, global_gitconfig, parse_git_version};

#[derive(Debug, Default, serde::Serialize)]
pub struct GateStatus {
    pub git_version: Option<String>,
    pub git_ok: bool,
    pub installed: bool,
    pub gitconfig: String,
    pub disabled_repos: Vec<String>,
}

/// Một tệp config Git có `[hook "tsuguard"] enabled = false` không (phân tích tối thiểu, không theo include).
pub fn disables_tsuguard(text: &str) -> bool {
    let mut in_section = false;
    for line in text.lines() {
        let l = line.trim();
        if l.starts_with('[') {
            let h: String = l
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect::<String>()
                .to_ascii_lowercase();
            in_section = h.starts_with("[hook\"tsuguard\"]");
            // Dạng một dòng: [hook "tsuguard"] enabled = false
            if in_section
                && let Some(rest) = l.split_once(']').map(|x| x.1)
                && is_false_enabled(rest)
            {
                return true;
            }
            continue;
        }
        if in_section && is_false_enabled(l) {
            return true;
        }
    }
    false
}

fn is_false_enabled(l: &str) -> bool {
    let l = l.split(['#', ';']).next().unwrap_or("");
    match l.split_once('=') {
        Some((k, v)) => {
            k.trim().eq_ignore_ascii_case("enabled")
                && matches!(
                    v.trim().trim_matches('"').to_ascii_lowercase().as_str(),
                    "false" | "no" | "off" | "0"
                )
        }
        None => false,
    }
}

fn walk(dir: &Path, depth: usize, out: &mut Vec<String>) {
    let dot_git = dir.join(".git");
    if dot_git.is_dir()
        && let Ok(t) = std::fs::read_to_string(dot_git.join("config"))
        && disables_tsuguard(&t)
    {
        out.push(dir.display().to_string());
    }
    if depth == 0 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let name = e.file_name();
        let n = name.to_string_lossy();
        if n.starts_with('.') || matches!(n.as_ref(), "node_modules" | "target" | "build" | "dist")
        {
            continue;
        }
        if e.file_type().is_ok_and(|t| t.is_dir()) {
            walk(&e.path(), depth - 1, out);
        }
    }
}

pub fn status(project_roots: &[String]) -> GateStatus {
    let mut s = GateStatus::default();
    if let Ok(out) = std::process::Command::new("git").arg("--version").output() {
        let t = String::from_utf8_lossy(&out.stdout).trim().to_owned();
        s.git_ok = parse_git_version(&t).is_some_and(|v| v >= MIN_GIT);
        s.git_version = Some(t);
    }
    let file = global_gitconfig();
    s.gitconfig = file.display().to_string();
    s.installed = std::fs::read_to_string(&file)
        .map(|t| {
            t.lines().any(|l| {
                l.chars()
                    .filter(|c| !c.is_whitespace())
                    .collect::<String>()
                    .to_ascii_lowercase()
                    .starts_with("[hook\"tsuguard\"]")
            })
        })
        .unwrap_or(false);
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    let roots: Vec<PathBuf> = if project_roots.is_empty() {
        vec![home.join("projects")]
    } else {
        project_roots
            .iter()
            .map(|r| match r.strip_prefix("~/") {
                Some(rest) => home.join(rest),
                None => PathBuf::from(r),
            })
            .collect()
    };
    for r in roots.iter().filter(|r| r.is_dir()) {
        walk(r, 4, &mut s.disabled_repos);
    }
    s.disabled_repos.sort();
    s.disabled_repos.dedup();
    s
}

pub fn print(s: &GateStatus) {
    println!();
    println!("Cổng Git (S1):");
    match (&s.git_version, s.git_ok) {
        (Some(v), true) => println!("  {v} (đủ ≥ 2.54)"),
        (Some(v), false) => {
            println!("  {v} < 2.54: CỔNG GIT CHƯA BẢO VỆ (Git cũ bỏ qua [hook] im lặng) - nâng Git")
        }
        (None, _) => println!("  không chạy được git"),
    }
    println!(
        "  {} trong {}",
        if s.installed {
            "đã cài [hook \"tsuguard\"]"
        } else {
            "CHƯA cài (tsuguard install --git)"
        },
        crate::scan::safe(&s.gitconfig)
    );
    if s.disabled_repos.is_empty() {
        println!("  Không repo nào đặt hook.tsuguard.enabled=false.");
    } else {
        println!(
            "  Repo đang TẮT cổng (hook.tsuguard.enabled=false) - kiểm tra có phải bạn tự tắt không:"
        );
        for r in &s.disabled_repos {
            println!("    {}", crate::scan::safe(r));
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn detects_disabled_section() {
        assert!(super::disables_tsuguard(
            "[core]\n\tx = 1\n[hook \"tsuguard\"]\n\tenabled = false\n"
        ));
        assert!(super::disables_tsuguard(
            "[HOOK \"tsuguard\"]\nEnabled=no # tắt\n"
        ));
        assert!(!super::disables_tsuguard(
            "[hook \"other\"]\n\tenabled = false\n[hook \"tsuguard\"]\n\tenabled = true\n"
        ));
        assert!(!super::disables_tsuguard("[core]\n\tenabled = false\n"));
    }
}
