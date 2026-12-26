//! Nhận diện lệnh phát hành (S5) trong argv và trong một dòng lệnh Bash: chỉ phân tích chuỗi, không chạy gì, không đọc
//! tệp. Dòng lệnh do hook Claude Code đưa vào nên coi là không tin cậy; `fuzz/fuzz_targets/claude_hook.rs` nạp thẳng tệp
//! này, vì vậy ở đây không dùng `crate::`.

use std::path::{Path, PathBuf};

/// Thư mục dài nhất theo dõi qua các lệnh `cd` (= `PATH_MAX` của Linux).
const MAX_DIR_BYTES: usize = 4096;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// `npm|pnpm|yarn publish [thư mục|tarball]`; `pack_args` = đích + cờ workspace chuyển cho `npm pack`.
    Npm {
        tool: String,
        pack_args: Vec<String>,
        tarball: Option<String>,
    },
    Cargo {
        manifest: Option<String>,
        packages: Vec<String>,
        workspace: bool,
    },
    Docker {
        image: String,
    },
    GhRelease {
        files: Vec<String>,
        /// Tiêu đề/ghi chú phát hành viết thẳng trên dòng lệnh (cũng công khai).
        texts: Vec<String>,
    },
}

fn tool_name(arg0: &str) -> String {
    let base = arg0.rsplit(['/', '\\']).next().unwrap_or(arg0);
    let base = base.to_ascii_lowercase();
    for ext in [".exe", ".cmd", ".bat", ".ps1"] {
        if let Some(b) = base.strip_suffix(ext) {
            return b.to_owned();
        }
    }
    base
}

fn is_flag(a: &str) -> bool {
    a.starts_with('-') && a.len() > 1
}

/// Vị trí lệnh con `want` (chuỗi từ liên tiếp) trong `args`, bỏ qua cờ chung đứng trước. Một từ không phải cờ đứng
/// sau cờ dạng `--x` (không `=`) được coi là giá trị của cờ đó.
fn subcommand(args: &[String], want: &[&str]) -> Option<usize> {
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if a == "--" {
            return None;
        }
        if is_flag(a) {
            i += 1;
            continue;
        }
        if args
            .get(i..i + want.len())
            .is_some_and(|w| w.iter().zip(want).all(|(x, y)| x == y))
        {
            return Some(i + want.len());
        }
        let after_flag = i > 0 && is_flag(&args[i - 1]) && !args[i - 1].contains('=');
        if !after_flag {
            return None;
        }
        i += 1;
    }
    None
}

/// Đối số vị trí sau lệnh con; `value_flags` là các cờ có giá trị (dạng `--x v`).
fn positionals<'a>(
    args: &'a [String],
    value_flags: &[&str],
) -> (Vec<&'a str>, Vec<(&'a str, &'a str)>) {
    let mut pos = Vec::new();
    let mut vals = Vec::new();
    let mut it = args.iter().map(String::as_str);
    while let Some(a) = it.next() {
        if a == "--" {
            pos.extend(it.by_ref());
            break;
        }
        if is_flag(a) {
            if let Some((k, v)) = a.split_once('=') {
                vals.push((k, v));
            } else if value_flags.contains(&a)
                && let Some(v) = it.next()
            {
                vals.push((a, v));
            }
            continue;
        }
        pos.push(a);
    }
    (pos, vals)
}

pub fn is_tarball(p: &str) -> bool {
    let l = p.to_ascii_lowercase();
    l.ends_with(".tgz") || l.ends_with(".tar.gz") || l.ends_with(".tar")
}

/// Nhận diện lệnh phát hành từ argv (argv[0] là tên công cụ).
pub fn detect(argv: &[String]) -> Option<Target> {
    let tool = tool_name(argv.first()?);
    let args = &argv[1..];
    match tool.as_str() {
        "npm" | "pnpm" | "yarn" => {
            let at = subcommand(args, &["publish"]).or_else(|| {
                (tool == "yarn")
                    .then(|| subcommand(args, &["npm", "publish"]))
                    .flatten()
            })?;
            let rest = &args[at..];
            let (pos, vals) = positionals(
                rest,
                &[
                    "--tag",
                    "--access",
                    "--otp",
                    "--registry",
                    "-w",
                    "--workspace",
                ],
            );
            let mut pack_args = Vec::new();
            let mut tarball = None;
            if let Some(t) = pos.first() {
                if is_tarball(t) {
                    tarball = Some((*t).to_owned());
                } else {
                    pack_args.push((*t).to_owned());
                }
            }
            for (k, v) in vals {
                if matches!(k, "-w" | "--workspace") {
                    pack_args.push(format!("--workspace={v}"));
                }
            }
            for a in rest {
                if matches!(
                    a.as_str(),
                    "--workspaces" | "-ws" | "--include-workspace-root"
                ) {
                    pack_args.push(a.clone());
                }
            }
            Some(Target::Npm {
                tool,
                pack_args,
                tarball,
            })
        }
        "cargo" => {
            let args: Vec<String> = args
                .iter()
                .filter(|a| !a.starts_with('+'))
                .cloned()
                .collect();
            let at = subcommand(&args, &["publish"])?;
            let rest = &args[at..];
            let (_, vals) = positionals(
                rest,
                &[
                    "-p",
                    "--package",
                    "--manifest-path",
                    "--registry",
                    "--index",
                    "--token",
                    "--target",
                    "--target-dir",
                    "-j",
                    "--jobs",
                    "-F",
                    "--features",
                    "--config",
                    "-Z",
                ],
            );
            let mut manifest = None;
            let mut packages = Vec::new();
            for (k, v) in vals {
                match k {
                    "-p" | "--package" => packages.push(v.to_owned()),
                    "--manifest-path" => manifest = Some(v.to_owned()),
                    _ => {}
                }
            }
            Some(Target::Cargo {
                manifest,
                packages,
                workspace: rest.iter().any(|a| a == "--workspace" || a == "--all"),
            })
        }
        "docker" | "podman" => {
            let at =
                subcommand(args, &["push"]).or_else(|| subcommand(args, &["image", "push"]))?;
            let (pos, _) = positionals(&args[at..], &["--platform"]);
            Some(Target::Docker {
                image: (*pos.first()?).to_owned(),
            })
        }
        "gh" => {
            let at = subcommand(args, &["release", "upload"])
                .or_else(|| subcommand(args, &["release", "create"]))?;
            let (pos, vals) = positionals(
                &args[at..],
                &[
                    "-t",
                    "--title",
                    "-n",
                    "--notes",
                    "-F",
                    "--notes-file",
                    "--target",
                    "--discussion-category",
                    "-R",
                    "--repo",
                    "--notes-start-tag",
                ],
            );
            let mut files: Vec<String> = pos.iter().skip(1).map(|f| (*f).to_owned()).collect();
            let mut texts = Vec::new();
            for (k, v) in vals {
                match k {
                    "-F" | "--notes-file" if v != "-" => files.push(v.to_owned()),
                    "-t" | "--title" | "-n" | "--notes" => texts.push(v.to_owned()),
                    _ => {}
                }
            }
            Some(Target::GhRelease { files, texts })
        }
        _ => None,
    }
}

/// Tách một dòng lệnh shell thành các lệnh đơn (argv), theo `;`, `&`, `|`, `&&`, `||`, xuống dòng, ngoặc. Hiểu
/// trích dẫn `'...'`, `"..."`, `\`. Không mở rộng biến/glob (đủ để nhận diện lệnh phát hành trong hook Claude Code).
pub fn split_command(cmd: &str) -> Vec<Vec<String>> {
    let mut out = Vec::new();
    let mut argv: Vec<String> = Vec::new();
    let mut word = String::new();
    let mut in_word = false;
    let mut chars = cmd.chars().peekable();
    let flush_word = |argv: &mut Vec<String>, word: &mut String, in_word: &mut bool| {
        if *in_word {
            argv.push(std::mem::take(word));
            *in_word = false;
        }
    };
    while let Some(c) = chars.next() {
        match c {
            '\'' => {
                in_word = true;
                for d in chars.by_ref() {
                    if d == '\'' {
                        break;
                    }
                    word.push(d);
                }
            }
            '"' => {
                in_word = true;
                while let Some(d) = chars.next() {
                    match d {
                        '"' => break,
                        '\\' => {
                            if let Some(e) = chars.next() {
                                word.push(e);
                            }
                        }
                        _ => word.push(d),
                    }
                }
            }
            '\\' => {
                if let Some(e) = chars.next()
                    && e != '\n'
                {
                    in_word = true;
                    word.push(e);
                }
            }
            ';' | '&' | '|' | '\n' | '(' | ')' => {
                flush_word(&mut argv, &mut word, &mut in_word);
                if !argv.is_empty() {
                    out.push(std::mem::take(&mut argv));
                }
            }
            c if c.is_whitespace() => flush_word(&mut argv, &mut word, &mut in_word),
            c => {
                in_word = true;
                word.push(c);
            }
        }
    }
    flush_word(&mut argv, &mut word, &mut in_word);
    if !argv.is_empty() {
        out.push(argv);
    }
    out
}

/// Bỏ tiền tố không đổi lệnh: gán biến `A=b`, `sudo`, `env`, `command`, `exec`, `time`, `nohup`.
fn strip_prefix(argv: &[String]) -> &[String] {
    let mut i = 0;
    while let Some(a) = argv.get(i) {
        let assign = a.split_once('=').is_some_and(|(k, _)| {
            !k.is_empty() && k.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        });
        if assign
            || matches!(
                a.as_str(),
                "sudo" | "env" | "command" | "exec" | "time" | "nohup"
            )
        {
            i += 1;
        } else {
            break;
        }
    }
    &argv[i..]
}

/// Các lệnh phát hành trong một dòng lệnh Bash (S2), kèm thư mục chạy (theo `cd` đứng trước trong cùng dòng).
/// `None` = không rõ thư mục (`cd` tới đường dẫn quá dài): nơi gọi phải cảnh báo, không được quét thư mục khác thay.
/// Không giữ đường dẫn dài tuỳ ý: chuỗi `cd a; npm publish; ...` làm bộ nhớ tăng theo bình phương độ dài lệnh.
pub fn in_command_line(cmd: &str, cwd: &Path) -> Vec<(Target, Option<PathBuf>)> {
    let mut dir = Some(cwd.to_path_buf());
    let mut out = Vec::new();
    for argv in split_command(cmd) {
        let argv = strip_prefix(&argv);
        match argv.first().map(String::as_str) {
            Some("cd" | "pushd") => {
                if let Some(d) = argv.get(1).filter(|d| !d.starts_with('-')) {
                    let next = if d.starts_with('~') {
                        Some(
                            tsuguard_agent::paths::home_dir()
                                .join(d.trim_start_matches('~').trim_start_matches('/')),
                        )
                    } else if let Some(dir) = dir {
                        Some(dir.join(d))
                    } else {
                        // `has_root`, không phải `is_absolute`: trên Windows `/b` không có tên ổ nhưng vẫn rời thư mục cũ.
                        Path::new(d).has_root().then(|| PathBuf::from(d))
                    };
                    dir = next.filter(|n| n.as_os_str().len() <= MAX_DIR_BYTES);
                }
            }
            Some(_) => {
                if let Some(t) = detect(argv) {
                    out.push((t, dir.clone()));
                }
            }
            None => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &[&str]) -> Vec<String> {
        s.iter().map(|x| (*x).to_owned()).collect()
    }

    #[test]
    fn detects_publish_commands() {
        assert_eq!(
            detect(&v(&["npm", "publish"])),
            Some(Target::Npm {
                tool: "npm".into(),
                pack_args: vec![],
                tarball: None
            })
        );
        assert_eq!(
            detect(&v(&[
                "npm",
                "--registry",
                "https://r.invalid",
                "publish",
                "pkg",
                "--tag",
                "next"
            ])),
            Some(Target::Npm {
                tool: "npm".into(),
                pack_args: v(&["pkg"]),
                tarball: None
            })
        );
        assert!(matches!(
            detect(&v(&["/usr/bin/npm.cmd", "publish", "a-1.0.0.tgz"])),
            Some(Target::Npm {
                tarball: Some(_),
                ..
            })
        ));
        assert!(matches!(
            detect(&v(&["npm", "publish", "-w", "core", "--workspaces"])),
            Some(Target::Npm { pack_args, .. }) if pack_args == v(&["--workspace=core", "--workspaces"])
        ));
        assert!(detect(&v(&["yarn", "npm", "publish"])).is_some());
        assert_eq!(detect(&v(&["npm", "install", "publish"])), None);
        assert_eq!(detect(&v(&["npm", "run", "publish"])), None);
        assert_eq!(
            detect(&v(&[
                "cargo",
                "+nightly",
                "publish",
                "-p",
                "a",
                "--dry-run"
            ])),
            Some(Target::Cargo {
                manifest: None,
                packages: v(&["a"]),
                workspace: false
            })
        );
        assert_eq!(detect(&v(&["cargo", "test", "publish"])), None);
        assert_eq!(
            detect(&v(&[
                "docker",
                "image",
                "push",
                "--platform",
                "linux/amd64",
                "reg.invalid/a:1"
            ])),
            Some(Target::Docker {
                image: "reg.invalid/a:1".into()
            })
        );
        assert_eq!(detect(&v(&["docker", "push"])), None);
        assert_eq!(
            detect(&v(&[
                "gh",
                "release",
                "create",
                "v1",
                "a.zip#Bản Windows",
                "-n",
                "ghi chú",
                "-R",
                "o/r"
            ])),
            Some(Target::GhRelease {
                files: v(&["a.zip#Bản Windows"]),
                texts: v(&["ghi chú"])
            })
        );
        assert_eq!(
            detect(&v(&[
                "gh",
                "release",
                "upload",
                "v1",
                "x.tar.gz",
                "--clobber"
            ])),
            Some(Target::GhRelease {
                files: v(&["x.tar.gz"]),
                texts: vec![]
            })
        );
        assert_eq!(detect(&v(&["gh", "release", "list"])), None);
        assert_eq!(detect(&v(&["git", "push"])), None);
    }

    #[test]
    fn splits_command_lines() {
        assert_eq!(
            split_command("cd pkg && NODE_ENV=x npm publish --access public; echo 'a;b' | cat"),
            vec![
                v(&["cd", "pkg"]),
                v(&["NODE_ENV=x", "npm", "publish", "--access", "public"]),
                v(&["echo", "a;b"]),
                v(&["cat"])
            ]
        );
        assert_eq!(
            split_command(r#"gh release upload v1 "my file.zip" a\ b"#),
            vec![v(&["gh", "release", "upload", "v1", "my file.zip", "a b"])]
        );
        let found = in_command_line("cd sub && sudo docker push img:1 || true", Path::new("/w"));
        assert_eq!(
            found,
            vec![(
                Target::Docker {
                    image: "img:1".into()
                },
                Some(PathBuf::from("/w/sub"))
            )]
        );
        assert!(in_command_line("npm test && cargo build", Path::new("/w")).is_empty());
    }
    /// `cd` quá dài ⇒ không rõ thư mục cho tới lần `cd` tuyệt đối kế, không quay về thư mục cũ.
    #[test]
    fn cd_qua_dai_thi_khong_ro_thu_muc() {
        let cmd = "cd aaaaaaaaaaaaaaa; npm publish; ".repeat(2000) + "cd /b; npm publish";
        let found = in_command_line(&cmd, Path::new("/w"));
        assert_eq!(found.len(), 2001);
        assert_eq!(found[1999].1, None);
        assert_eq!(found[2000].1, Some(PathBuf::from("/b")));
        assert!(
            found
                .iter()
                .flat_map(|(_, dir)| dir)
                .all(|dir| dir.as_os_str().len() <= MAX_DIR_BYTES)
        );
    }
}
