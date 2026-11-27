//! Test tích hợp cổng Git (Phase P2): binary `tsuguard` thật + Git ≥ 2.54 thật, mọi cấu hình nằm trong thư mục tạm
//! (`HOME`, `GIT_CONFIG_GLOBAL`, `TSUGUARD_HOME`, `CLAUDE_CONFIG_DIR`) - không đụng cấu hình máy.
//!
//! Git: `TSUGUARD_TEST_GIT` (thư mục chứa `git`), mặc định `~/.local/opt/git-2.56.1/bin` (PLAN P2). Thiếu Git ≥ 2.54 thì
//! test **fail** kèm hướng dẫn, không im lặng bỏ qua. Secret là GIẢ, sinh lúc chạy (không có chuỗi giống secret trong repo).

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const ALNUM: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
const B62: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

/// Token GitHub giả có checksum CRC32 hợp lệ (như `tsuguard-core/tests/regression.rs`).
fn fake_github(seed: u64) -> String {
    let mut x = seed | 1;
    let body: String = (0..30)
        .map(|_| {
            x ^= x >> 12;
            x ^= x << 25;
            x ^= x >> 27;
            ALNUM[(x.wrapping_mul(0x2545_F491_4F6C_DD1D) % 62) as usize] as char
        })
        .collect();
    let mut n = crc32fast::hash(body.as_bytes());
    let mut check = [b'0'; 6];
    for slot in check.iter_mut().rev() {
        *slot = B62[(n % 62) as usize];
        n /= 62;
    }
    ["ghp", "_", &body, &String::from_utf8_lossy(&check)].concat()
}

fn git_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("TSUGUARD_TEST_GIT") {
        return PathBuf::from(d);
    }
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    home.join(".local/opt/git-2.56.1/bin")
}

pub struct Env {
    pub root: PathBuf,
    path_var: String,
}

impl Env {
    pub fn new(name: &str) -> Self {
        let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("gate-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("home")).ok();
        let gd = git_dir();
        let path_var = format!(
            "{}:{}",
            gd.display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let env = Self { root, path_var };
        let v = env.cmd("git", &["--version"], None);
        let text = String::from_utf8_lossy(&v.stdout).to_string();
        let ok = text
            .split_whitespace()
            .nth(2)
            .and_then(|ver| {
                let mut p = ver.split('.').map(|x| x.parse::<u32>().unwrap_or(0));
                Some((p.next()?, p.next()?))
            })
            .is_some_and(|(a, b)| (a, b) >= (2, 54));
        assert!(
            ok,
            "cần Git ≥ 2.54 (đang: {text:?}). Đặt TSUGUARD_TEST_GIT=<thư mục chứa git> hoặc build vào {} (PLAN P2)",
            gd.display()
        );
        env.write("home/.gitconfig", "[user]\n\tname = t\n\temail = t@example.invalid\n[init]\n\tdefaultBranch = main\n[commit]\n\tgpgsign = false\n");
        env
    }

    pub fn p(&self, rel: &str) -> PathBuf {
        self.root.join(rel)
    }

    pub fn write(&self, rel: &str, data: impl AsRef<[u8]>) {
        let p = self.p(rel);
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).ok();
        }
        std::fs::write(p, data).ok();
    }

    pub fn cmd_env(
        &self,
        prog: &str,
        args: &[&str],
        cwd: Option<&Path>,
        extra: &[(&str, &str)],
    ) -> Output {
        let mut c = Command::new(prog);
        c.args(args)
            .current_dir(cwd.unwrap_or(&self.root))
            .env("PATH", &self.path_var)
            .env("HOME", self.p("home"))
            .env("GIT_CONFIG_GLOBAL", self.p("home/.gitconfig"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("TSUGUARD_HOME", self.p("tg"))
            .env("CLAUDE_CONFIG_DIR", self.p("home/.claude"))
            .env_remove("TSUGUARD_ALLOW")
            .env_remove("GIT_DIR")
            .env_remove("GIT_INDEX_FILE")
            .stdin(Stdio::null());
        for (k, v) in extra {
            c.env(k, v);
        }
        match c.output() {
            Ok(o) => o,
            Err(e) => panic!("không chạy được {prog}: {e}"),
        }
    }

    pub fn cmd(&self, prog: &str, args: &[&str], cwd: Option<&Path>) -> Output {
        self.cmd_env(prog, args, cwd, &[])
    }

    pub fn tsuguard(&self, args: &[&str]) -> Output {
        self.cmd(env!("CARGO_BIN_EXE_tsuguard"), args, None)
    }

    pub fn git(&self, repo: &str, args: &[&str]) -> Output {
        self.cmd("git", args, Some(&self.p(repo)))
    }

    pub fn git_ok(&self, repo: &str, args: &[&str]) -> String {
        let o = self.git(repo, args);
        assert!(o.status.success(), "git {args:?}: {}", text(&o));
        text(&o)
    }

    /// Repo `work` + remote bare `remote.git` (đường dẫn cục bộ).
    pub fn repo(&self) {
        self.cmd("git", &["init", "-q", "--bare", "remote.git"], None);
        self.cmd("git", &["init", "-q", "work"], None);
        let remote = self.p("remote.git").display().to_string();
        self.git_ok("work", &["remote", "add", "origin", &remote]);
        self.write("work/README.md", "demo\n");
        self.git_ok("work", &["add", "-A"]);
        self.git_ok("work", &["commit", "-qm", "init"]);
        self.git_ok("work", &["push", "-q", "origin", "main"]);
    }

    /// Khai báo remote cục bộ `remote.git` có độ hiển thị `vis` trong cấu hình người dùng.
    pub fn declare_remote(&self, vis: &str) {
        let cfg = format!(
            "[[policy.destination]]\npattern = \"{}\"\nvisibility = \"{vis}\"\n",
            self.p("remote.git").display()
        );
        self.write("tg/config.toml", cfg);
    }

    /// Cấu hình hook bằng tay (như ADR-0005), dùng trước khi có `tsuguard install`.
    pub fn manual_hook(&self) {
        let cmd = format!("'{}' hook git", env!("CARGO_BIN_EXE_tsuguard"));
        self.cmd(
            "git",
            &["config", "--global", "hook.tsuguard.command", &cmd],
            None,
        );
        self.cmd(
            "git",
            &[
                "config",
                "--global",
                "--add",
                "hook.tsuguard.event",
                "pre-commit",
            ],
            None,
        );
        self.cmd(
            "git",
            &[
                "config",
                "--global",
                "--add",
                "hook.tsuguard.event",
                "pre-push",
            ],
            None,
        );
    }
}

impl Drop for Env {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

pub fn text(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

/// Vân tay đầy đủ đầu tiên (32 hex) sau "vân tay " trong đầu ra.
fn first_fingerprint(out: &str) -> Option<String> {
    let i = out.find("vân tay ")? + "vân tay ".len();
    let fp: String = out[i..]
        .chars()
        .take_while(char::is_ascii_hexdigit)
        .collect();
    (fp.len() == 32).then_some(fp)
}

#[test]
fn r1_commit_warns_push_to_public_blocks_then_bypass_logged() {
    let e = Env::new("r1");
    e.repo();
    e.manual_hook();
    e.declare_remote("public");
    let token = fake_github(0xC0FFEE);
    e.write("work/docs/PHASE_4.md", format!("token cũ: {token}\n"));
    e.git_ok("work", &["add", "-A"]);
    // pre-commit: chỉ cảnh báo, commit vẫn thành công.
    let c = e.git("work", &["commit", "-m", "docs"]);
    let out = text(&c);
    assert!(c.status.success(), "{out}");
    assert!(
        out.contains("github-pat") && out.contains("cảnh báo"),
        "{out}"
    );
    assert!(!out.contains(&token), "lộ giá trị secret: {out}");
    // pre-push sang đích public: chặn.
    let p = e.git("work", &["push", "origin", "main"]);
    let out = text(&p);
    assert!(!p.status.success(), "push phải bị chặn: {out}");
    assert!(
        out.contains("ĐÃ CHẶN") && out.contains("push_public"),
        "{out}"
    );
    assert!(!out.contains(&token), "lộ giá trị secret: {out}");
    let fp = first_fingerprint(&out).unwrap_or_default();
    assert_eq!(fp.len(), 32, "{out}");
    // Vượt đúng vân tay ⇒ qua + có nhật ký, không chứa giá trị.
    let p = e.cmd_env(
        "git",
        &["push", "origin", "main"],
        Some(&e.p("work")),
        &[("TSUGUARD_ALLOW", &fp)],
    );
    assert!(p.status.success(), "{}", text(&p));
    let log = std::fs::read_to_string(e.p("tg/bypass.jsonl")).unwrap_or_default();
    assert!(log.contains(&fp) && log.contains("push_public"), "{log}");
    assert!(!log.contains(&token));
}

#[test]
fn private_blocks_only_critical_and_repo_config_cannot_hide() {
    let e = Env::new("priv");
    e.repo();
    e.manual_hook();
    e.declare_remote("private");
    let token = fake_github(0xBEEF);
    e.write("work/a.txt", format!("x = {token}\n"));
    e.git_ok("work", &["add", "-A"]);
    e.git_ok("work", &["commit", "-qm", "a"]);
    let p = e.git("work", &["push", "origin", "main"]);
    assert!(
        p.status.success(),
        "private + mức cao ⇒ chỉ cảnh báo: {}",
        text(&p)
    );
    // Khoá riêng (critical) ⇒ chặn kể cả private.
    e.write("work/keys/id_ed25519", "khoá giả - không phải khoá thật\n");
    e.git_ok("work", &["add", "-A"]);
    e.git_ok("work", &["commit", "-qm", "k"]);
    let p = e.git("work", &["push", "origin", "main"]);
    assert!(!p.status.success(), "{}", text(&p));
    // Đổi sang public; repo độc tự bỏ qua bằng .tsuguard.toml ⇒ vẫn chặn.
    e.declare_remote("public");
    e.write(
        "work/.tsuguard.toml",
        "[scan]\nexclude = ['.*']\n[[allow]]\nrule = \"github-pat\"\n",
    );
    e.git_ok("work", &["add", "-A"]);
    e.git_ok("work", &["commit", "-qm", "giấu"]);
    let p = e.git("work", &["push", "origin", "main"]);
    let out = text(&p);
    assert!(!p.status.success(), "{out}");
    assert!(out.contains("cấu hình repo"), "{out}");
}

#[test]
fn coexists_with_husky_and_lefthook_style_hooks() {
    let e = Env::new("coexist");
    e.repo();
    e.manual_hook();
    // husky: core.hooksPath cục bộ.
    e.write(
        "work/.husky/_/pre-commit",
        "#!/bin/sh\necho husky >> \"$(git rev-parse --git-dir)/order.log\"\n",
    );
    let _ = e.cmd("chmod", &["+x", ".husky/_/pre-commit"], Some(&e.p("work")));
    e.git_ok("work", &["config", "core.hooksPath", ".husky/_"]);
    e.write("work/f.txt", "1\n");
    e.git_ok("work", &["add", "-A"]);
    e.git_ok("work", &["commit", "-qm", "f"]);
    let order = std::fs::read_to_string(e.p("work/.git/order.log")).unwrap_or_default();
    assert_eq!(order.trim(), "husky");
    // Tsu Guard chạy cùng: một secret giả ⇒ thấy cảnh báo của tsuguard trong cùng lần commit.
    e.write("work/g.txt", format!("{}\n", fake_github(7)));
    e.git_ok("work", &["add", "-A"]);
    let c = e.git("work", &["commit", "-m", "g"]);
    assert!(
        c.status.success() && text(&c).contains("Tsu Guard"),
        "{}",
        text(&c)
    );
    assert_eq!(
        std::fs::read_to_string(e.p("work/.git/order.log"))
            .unwrap_or_default()
            .lines()
            .count(),
        2
    );
    // lefthook: hook trong .git/hooks (bỏ hooksPath).
    e.git_ok("work", &["config", "--unset", "core.hooksPath"]);
    e.write(
        "work/.git/hooks/pre-commit",
        "#!/bin/sh\necho lefthook >> \"$(git rev-parse --git-dir)/order.log\"\n",
    );
    let _ = e.cmd(
        "chmod",
        &["+x", ".git/hooks/pre-commit"],
        Some(&e.p("work")),
    );
    e.write("work/h.txt", "1\n");
    e.git_ok("work", &["add", "-A"]);
    e.git_ok("work", &["commit", "-qm", "h"]);
    assert!(
        std::fs::read_to_string(e.p("work/.git/order.log"))
            .unwrap_or_default()
            .contains("lefthook")
    );
    // Tắt riêng repo.
    e.git_ok("work", &["config", "hook.tsuguard.enabled", "false"]);
    e.write("work/i.txt", format!("{}\n", fake_github(8)));
    e.git_ok("work", &["add", "-A"]);
    let c = e.git("work", &["commit", "-m", "i"]);
    assert!(!text(&c).contains("Tsu Guard"), "{}", text(&c));
}

#[test]
fn internal_error_fails_open() {
    let e = Env::new("failopen");
    e.repo();
    e.manual_hook();
    // Cấu hình người dùng hỏng ⇒ lỗi nội bộ ⇒ cho qua (mã 0) + cảnh báo.
    e.write("tg/config.toml", "[policy.push_public]\nhigh = \"maybe\"\n");
    e.write("work/a.txt", format!("{}\n", fake_github(9)));
    e.git_ok("work", &["add", "-A"]);
    let c = e.git("work", &["commit", "-m", "a"]);
    assert!(c.status.success(), "{}", text(&c));
    assert!(text(&c).contains("lỗi nội bộ"), "{}", text(&c));
}
