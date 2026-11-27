//! Tín hiệu không phải secret cho cổng Git (PLAN P2, mục 8.2): R2 (thêm hàng loạt tệp, đường dẫn cá nhân trong tên
//! tệp) và chỉ báo chuỗi cung ứng rẻ + chắc (tệp thực thi/nhị phân mới, sửa cấu hình hook/CI, script cài đặt npm).
//! Chỉ dựa vào siêu dữ liệu `git --raw --numstat` và dòng thêm mới - không chạy gì trong repo.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use regex::Regex;

use super::git::Fragment;

/// Một thay đổi tệp lấy từ `--raw -z`.
#[derive(Debug, Default, Clone)]
struct Change {
    added: bool,
    new_mode: String,
    old_mode: String,
    binary: bool,
}

/// Kết quả phân tích, gom theo đường dẫn.
#[derive(Debug, Default)]
pub(crate) struct Changes {
    files: BTreeMap<String, Change>,
}

/// Phân tích đầu ra `git log|diff --no-renames --raw --numstat -z` (dòng đầu commit bị bỏ qua).
pub(crate) fn parse_raw_numstat(data: &[u8]) -> Changes {
    let mut out = Changes::default();
    let mut tokens = data.split(|&b| b == 0).map(|t| {
        let t = t.strip_prefix(b"\n").unwrap_or(t);
        String::from_utf8_lossy(t).into_owned()
    });
    while let Some(tok) = tokens.next() {
        if let Some(meta) = tok.strip_prefix(':') {
            let Some(path) = tokens.next() else { break };
            let parts: Vec<&str> = meta.split_whitespace().collect();
            let c = out.files.entry(path).or_default();
            if let [old, new, _, _, status, ..] = parts.as_slice() {
                if status.starts_with('A') {
                    c.added = true;
                    c.old_mode = (*old).to_owned();
                } else if c.old_mode.is_empty() {
                    c.old_mode = (*old).to_owned();
                }
                c.new_mode = (*new).to_owned();
                if status.starts_with('D') {
                    c.added = false;
                }
            }
        } else if let Some((true, path)) = numstat(&tok) {
            out.files.entry(path.to_owned()).or_default().binary = true;
        }
    }
    out
}

/// `a\td\tpath` ⇒ (nhị phân?, path).
fn numstat(tok: &str) -> Option<(bool, &str)> {
    let mut it = tok.splitn(3, '\t');
    let a = it.next()?;
    let d = it.next()?;
    let path = it.next()?;
    let ok = |s: &str| s == "-" || (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()));
    (ok(a) && ok(d) && !path.is_empty()).then_some((a == "-" && d == "-", path))
}

/// Một tín hiệu: (mã luật, mô tả, mức, đường dẫn).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Signal {
    pub rule: &'static str,
    pub description: String,
    pub severity: crate::finding::Severity,
    pub path: String,
}

static PERSONAL: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?i)(^|[/\\])[a-z]:[/\\]users[/\\]|(^|[/\\])users[/\\][^/\\]+[/\\]appdata[/\\]|^home/[^/]+/|^/home/|^/users/")
        .ok()
});
static INSTALL_SCRIPT: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r#""(pre|post)?install"\s*:"#).ok());

fn hook_config(path: &str) -> bool {
    (path.starts_with(".husky/") && !path.starts_with(".husky/_/"))
        || path.starts_with(".github/workflows/")
        || path.starts_with(".githooks/")
        || matches!(
            path,
            "lefthook.yml"
                | "lefthook.yaml"
                | ".lefthook.yml"
                | ".lefthook.yaml"
                | ".pre-commit-config.yaml"
        )
}

pub(crate) fn evaluate(
    changes: &Changes,
    fragments: &[Fragment],
    max_new_files: usize,
) -> Vec<Signal> {
    use crate::finding::Severity::{Low, Medium};
    let mut out = Vec::new();
    let added: Vec<&String> = changes
        .files
        .iter()
        .filter(|(_, c)| c.added)
        .map(|(p, _)| p)
        .collect();
    if added.len() > max_new_files {
        let mut dirs: BTreeMap<&str, usize> = BTreeMap::new();
        for p in &added {
            *dirs.entry(p.split('/').next().unwrap_or("")).or_default() += 1;
        }
        let top = dirs
            .iter()
            .max_by_key(|(_, n)| **n)
            .map(|(d, n)| format!("{d} ({n})"))
            .unwrap_or_default();
        out.push(Signal {
            rule: "tsuguard-signal-bulk-add",
            description: format!(
                "Thêm {} tệp mới cùng lúc (ngưỡng {max_new_files}; nhiều nhất ở {top}) - kiểm tra có lỡ thêm profile trình duyệt/thư mục build/dữ liệu không (R2)",
                added.len()
            ),
            severity: Medium,
            path: ".".into(),
        });
    }
    for (path, c) in &changes.files {
        if c.added && PERSONAL.as_ref().is_some_and(|r| r.is_match(path)) {
            out.push(Signal {
                rule: "tsuguard-signal-personal-path",
                description: "Tên tệp chứa đường dẫn tuyệt đối của máy cá nhân (C:\\Users\\..., /home/...) (R2)".into(),
                severity: Medium,
                path: path.clone(),
            });
        }
        let exec_now = c.new_mode == "100755" && c.old_mode != "100755";
        if exec_now {
            out.push(Signal {
                rule: "tsuguard-signal-new-executable",
                description: "Tệp mới được đánh dấu thực thi (chuỗi cung ứng: kiểm tra nguồn gốc)"
                    .into(),
                severity: Low,
                path: path.clone(),
            });
        } else if c.added && c.binary {
            out.push(Signal {
                rule: "tsuguard-signal-new-binary",
                description: "Tệp nhị phân mới (chuỗi cung ứng: kiểm tra nguồn gốc)".into(),
                severity: Low,
                path: path.clone(),
            });
        }
        if hook_config(path) {
            out.push(Signal {
                rule: "tsuguard-signal-hook-config",
                description: "Sửa hook Git/CI (.husky, .github/workflows, lefthook, pre-commit) - mã chạy tự động trên máy/CI".into(),
                severity: Low,
                path: path.clone(),
            });
        }
    }
    let mut install: BTreeSet<&str> = BTreeSet::new();
    for f in fragments {
        if (f.path == "package.json" || f.path.ends_with("/package.json"))
            && INSTALL_SCRIPT
                .as_ref()
                .is_some_and(|r| r.is_match(&String::from_utf8_lossy(&f.text)))
        {
            install.insert(&f.path);
        }
    }
    for p in install {
        out.push(Signal {
            rule: "tsuguard-signal-install-script",
            description: "Thêm script cài đặt npm (preinstall/install/postinstall) - chạy tự động khi npm install".into(),
            severity: Low,
            path: p.to_owned(),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_raw_numstat_and_flags() {
        let data = b"\x00Cabc\x00\n:000000 100644 0000 1111 A\x00b.bin\x00:000000 100755 0000 2222 A\x00run.sh\x00\
:100644 100644 1 2 M\x00.husky/pre-commit\x00:000000 100644 0 3 A\x00C:\\Users\\me\\x.txt\x00\
-\t-\tb.bin\x001\t0\trun.sh\x00";
        let c = parse_raw_numstat(data);
        let frags = vec![Fragment {
            commit: None,
            path: "web/package.json".into(),
            start_line: 3,
            text: b"    \"postinstall\": \"node x.js\",".to_vec(),
        }];
        let s = evaluate(&c, &frags, 2);
        let rules: Vec<&str> = s.iter().map(|x| x.rule).collect();
        assert!(rules.contains(&"tsuguard-signal-bulk-add"), "{rules:?}");
        assert!(rules.contains(&"tsuguard-signal-new-binary"));
        assert!(rules.contains(&"tsuguard-signal-new-executable"));
        assert!(rules.contains(&"tsuguard-signal-hook-config"));
        assert!(rules.contains(&"tsuguard-signal-personal-path"));
        assert!(rules.contains(&"tsuguard-signal-install-script"));
        assert_eq!(evaluate(&c, &[], 100).len(), 4);
    }

    #[test]
    fn garbage_never_panics() {
        let _ = parse_raw_numstat(b":\x00");
        let _ = parse_raw_numstat(b"\x00\x00:1 2\x00x\x00\t\t\x00-\t-\t\x00");
    }
}
