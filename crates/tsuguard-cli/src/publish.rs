//! S5 - lệnh phát hành (PLAN mục 3, ADR-0009): `npm|pnpm|yarn publish`, `cargo publish`, `docker push`,
//! `gh release upload|create`. Bắt qua S3 (hàm bọc trong shell) và S2 (hook Claude Code, lệnh Bash).
//!
//! Quét **đúng nội dung sắp phát hành**, không quét cả thư mục: gói npm đóng thật bằng `npm pack --ignore-scripts`
//! (không chạy script của gói), crate liệt kê bằng `cargo package --list`, ảnh Docker lấy bằng `docker save` (cấu hình +
//! lịch sử build + từng lớp), tệp đính kèm release giải nén nếu là kho nén. Đích phát hành coi như public ⇒ chế độ
//! nghiêm (cấu hình repo không nới được). Chặn theo cổng `publish` (mặc định: cao/nghiêm trọng ⇒ chặn).
//!
//! Dữ liệu tạm ở `<bộ đệm>/tmp/` (700, [`paths::cache_dir`]), xoá ngay sau khi quét. Lỗi nội bộ / hết giờ ⇒ cho qua + nói rõ.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::Duration;

use tsuguard_core::finding::Finding;
use tsuguard_core::policy::{Action, Gate};
use tsuguard_core::scan::Report;

use crate::gate::{self, Decision};
use crate::paths;
use crate::scan::safe;
use crate::shell::Shell;

/// Ảnh Docker lớn hơn mức này chỉ quét cấu hình + lịch sử build (MB, `TSUGUARD_PUBLISH_MAX_MB`).
const DEFAULT_MAX_MB: u64 = 2048;

const WRAPPED: &str = "npm pnpm yarn cargo docker gh";

const BASH_WRAPPERS: &str = r#"
# S5: kiểm nội dung trước khi phát hành (npm/pnpm/yarn/cargo publish, docker push, gh release upload|create).
# Không bọc lệnh đã là alias/hàm của bạn. Bị chặn ⇒ lệnh gốc không chạy, mã 1.
__tsuguard_publish() {
    [[ ${TSUGUARD_SHELL-} == off ]] && return 0
    case " $* " in
        *" publish "* | *" push "* | *" upload "* | *" create "*) ;;
        *) return 0 ;;
    esac
    "$__tsuguard_bin" hook publish -- "$@"
    (( $? != 1 ))
}
for __tsuguard_c in @WRAPPED@; do
    case $(type -t "$__tsuguard_c") in alias | function) continue ;; esac
    eval "$__tsuguard_c() { __tsuguard_publish $__tsuguard_c \"\$@\" || return 1; command $__tsuguard_c \"\$@\"; }"
done
unset __tsuguard_c
"#;

const ZSH_WRAPPERS: &str = r#"
# S5: kiểm nội dung trước khi phát hành (npm/pnpm/yarn/cargo publish, docker push, gh release upload|create).
# Không bọc lệnh đã là alias/hàm của bạn. Bị chặn ⇒ lệnh gốc không chạy, mã 1.
__tsuguard_publish() {
    [[ ${TSUGUARD_SHELL-} == off ]] && return 0
    case " $* " in
        (*" publish "* | *" push "* | *" upload "* | *" create "*) ;;
        (*) return 0 ;;
    esac
    "$__tsuguard_bin" hook publish -- "$@"
    (( $? != 1 ))
}
for __tsuguard_c in @WRAPPED@; do
    case $(whence -w -- "$__tsuguard_c") in (*": alias" | *": function") continue ;; esac
    eval "$__tsuguard_c() { __tsuguard_publish $__tsuguard_c \"\$@\" || return 1; command $__tsuguard_c \"\$@\"; }"
done
unset __tsuguard_c
"#;

const PWSH_WRAPPERS: &str = r#"
# S5: kiểm nội dung trước khi phát hành (npm/pnpm/yarn/cargo publish, docker push, gh release upload|create).
# Không bọc lệnh đã là alias/hàm của bạn. Bị chặn ⇒ lệnh gốc không chạy, $LASTEXITCODE = 1.
foreach ($c in '@WRAPPED@'.Split(' ')) {
    if (Get-Command $c -CommandType Alias, Function -ErrorAction SilentlyContinue) { continue }
    $body = @'
    $next = Get-Command '__NAME__' -CommandType Application, ExternalScript -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($null -eq $next) { Write-Error "__NAME__: không tìm thấy lệnh"; return }
    if ($env:TSUGUARD_SHELL -ne 'off' -and ($args -match '^(publish|push|upload|create)$')) {
        & $global:__TsuGuardBin hook publish -- '__NAME__' @args
        if ($LASTEXITCODE -eq 1) { $global:LASTEXITCODE = 1; return }
    }
    & $next @args
'@
    Set-Item -Path "function:global:$c" -Value ([scriptblock]::Create($body.Replace('__NAME__', $c)))
}
Remove-Variable c, body -ErrorAction SilentlyContinue
"#;

/// Hàm bọc lệnh phát hành cho từng shell (chèn vào đoạn `shell init`).
pub fn shell_wrappers(shell: Shell) -> &'static str {
    use std::sync::LazyLock;
    static TEXT: LazyLock<[String; 3]> = LazyLock::new(|| {
        [BASH_WRAPPERS, ZSH_WRAPPERS, PWSH_WRAPPERS].map(|t| t.replace("@WRAPPED@", WRAPPED))
    });
    match shell {
        Shell::Bash => &TEXT[0],
        Shell::Zsh => &TEXT[1],
        Shell::Pwsh => &TEXT[2],
    }
}

// ---------------------------------------------------------------- Nhận diện lệnh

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

impl Target {
    pub fn label(&self) -> String {
        match self {
            Self::Npm { tool, .. } => format!("{tool} publish"),
            Self::Cargo { .. } => "cargo publish".into(),
            Self::Docker { image } => format!("docker push {}", safe(image)),
            Self::GhRelease { .. } => "gh release".into(),
        }
    }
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

fn is_tarball(p: &str) -> bool {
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
pub fn in_command_line(cmd: &str, cwd: &Path) -> Vec<(Target, PathBuf)> {
    let mut dir = cwd.to_path_buf();
    let mut out = Vec::new();
    for argv in split_command(cmd) {
        let argv = strip_prefix(&argv);
        match argv.first().map(String::as_str) {
            Some("cd" | "pushd") => {
                if let Some(d) = argv.get(1).filter(|d| !d.starts_with('-')) {
                    dir = if d.starts_with('~') {
                        tsuguard_agent::paths::home_dir()
                            .join(d.trim_start_matches('~').trim_start_matches('/'))
                    } else {
                        dir.join(d)
                    };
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

// ---------------------------------------------------------------- Thu thập nội dung

/// Thư mục tạm riêng tư cho một lượt; xoá khi drop.
struct Work(PathBuf);

impl Work {
    fn new() -> Result<Self, String> {
        let base = paths::cache_dir().join("tmp");
        paths::create_private_dir(&base).map_err(|e| format!("{}: {e}", base.display()))?;
        // Dọn thư mục tạm của lượt cũ bị ngắt (quá hạn, tiến trình bị giết) sau 1 ngày.
        if let Ok(rd) = std::fs::read_dir(&base) {
            for e in rd.flatten() {
                let old = e
                    .metadata()
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|t| t.elapsed().ok())
                    .is_some_and(|d| d > Duration::from_secs(86_400));
                if old && e.file_name().to_string_lossy().starts_with("publish-") {
                    let _ = std::fs::remove_dir_all(e.path());
                }
            }
        }
        let dir = base.join(format!(
            "publish-{}-{}",
            std::process::id(),
            jiff::Timestamp::now().as_nanosecond()
        ));
        paths::create_private_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        Ok(Self(dir))
    }

    fn sub(&self, name: &str) -> Result<PathBuf, String> {
        let d = self.0.join(name);
        std::fs::create_dir_all(&d).map_err(|e| format!("{}: {e}", d.display()))?;
        Ok(d)
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Nội dung cần quét: thư mục (nhãn, đường dẫn) + tệp lẻ trong thư mục gốc + đoạn chữ.
#[derive(Default)]
struct Collected {
    dirs: Vec<(String, PathBuf)>,
    files: Vec<(String, PathBuf)>,
    texts: Vec<(String, String)>,
    notes: Vec<String>,
}

fn run(program: &str, args: &[&str], cwd: &Path) -> Result<Vec<u8>, String> {
    let out = Command::new(program)
        .args(args)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("không chạy được {program}: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let first = err.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
        return Err(format!(
            "{program} {} lỗi ({}): {}",
            args.first().copied().unwrap_or(""),
            out.status,
            safe(first.chars().take(200).collect::<String>().as_str())
        ));
    }
    Ok(out.stdout)
}

/// Giải nén kho nén (tar/tar.gz/zip...) vào `dest`. `false` = không giải nén được.
fn extract(archive: &Path, dest: &Path) -> bool {
    let a = archive.display().to_string();
    let d = dest.display().to_string();
    let tar = Command::new("tar")
        .args([
            "-xf",
            &a,
            "-C",
            &d,
            "--no-same-owner",
            "--no-same-permissions",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    // GNU tar báo lỗi khi gặp thiết bị/liên kết không tạo được nhưng vẫn giải phần còn lại.
    if tar.is_ok_and(|s| s.success())
        || std::fs::read_dir(dest).is_ok_and(|mut r| r.next().is_some())
    {
        return true;
    }
    Command::new("unzip")
        .args(["-qq", "-o", &a, "-d", &d])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

fn is_archive(p: &Path) -> bool {
    let l = p.to_string_lossy().to_ascii_lowercase();
    [
        ".tar", ".tgz", ".tar.gz", ".tar.xz", ".txz", ".tar.bz2", ".tbz2", ".tar.zst", ".zip",
        ".crate", ".whl", ".nupkg", ".jar", ".vsix", ".apk", ".aab",
    ]
    .iter()
    .any(|e| l.ends_with(e))
}

fn file_name(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| p.display().to_string())
}

fn collect_npm(
    pack_args: &[String],
    tarball: Option<&str>,
    cwd: &Path,
    work: &Work,
    c: &mut Collected,
) -> Result<(), String> {
    let mut tarballs: Vec<PathBuf> = Vec::new();
    if let Some(t) = tarball {
        tarballs.push(cwd.join(t));
    } else {
        let dest = work.sub("pack")?;
        let dest_s = dest.display().to_string();
        let mut args: Vec<&str> = vec![
            "pack",
            "--ignore-scripts",
            "--silent",
            "--pack-destination",
            &dest_s,
        ];
        args.extend(pack_args.iter().map(String::as_str));
        run("npm", &args, cwd)?;
        let mut found: Vec<PathBuf> = std::fs::read_dir(&dest)
            .map_err(|e| e.to_string())?
            .flatten()
            .map(|e| e.path())
            .filter(|p| is_tarball(&p.to_string_lossy()))
            .collect();
        found.sort();
        if found.is_empty() {
            return Err("npm pack không tạo ra tarball".into());
        }
        tarballs.extend(found);
        c.notes.push(
            "đóng gói bằng npm pack --ignore-scripts: tệp do script prepack/prepare sinh ra lúc publish không nằm trong lượt quét"
                .into(),
        );
    }
    for (i, t) in tarballs.iter().enumerate() {
        let dest = work.sub(&format!("npm-{i}"))?;
        if !extract(t, &dest) {
            return Err(format!("không giải nén được {}", file_name(t)));
        }
        c.dirs.push((file_name(t), dest));
    }
    Ok(())
}

fn collect_cargo(
    manifest: Option<&str>,
    packages: &[String],
    workspace: bool,
    cwd: &Path,
    c: &mut Collected,
) -> Result<(), String> {
    let mut meta_args = vec![
        "metadata",
        "--no-deps",
        "--format-version",
        "1",
        "--offline",
    ];
    if let Some(m) = manifest {
        meta_args.extend(["--manifest-path", m]);
    }
    let meta: serde_json::Value = serde_json::from_slice(&run("cargo", &meta_args, cwd)?)
        .map_err(|e| format!("cargo metadata: {e}"))?;
    let all: Vec<(String, PathBuf)> = meta["packages"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|p| {
                    let name = p["name"].as_str()?.to_owned();
                    let dir = PathBuf::from(p["manifest_path"].as_str()?)
                        .parent()?
                        .to_path_buf();
                    Some((name, dir))
                })
                .collect()
        })
        .unwrap_or_default();
    let chosen: Vec<(String, PathBuf)> = if !packages.is_empty() {
        all.into_iter()
            .filter(|(n, _)| packages.contains(n))
            .collect()
    } else if workspace {
        all
    } else {
        let mut loc = vec!["locate-project", "--message-format", "plain"];
        if let Some(m) = manifest {
            loc.extend(["--manifest-path", m]);
        }
        let path = String::from_utf8_lossy(&run("cargo", &loc, cwd)?)
            .trim()
            .to_owned();
        let dir = PathBuf::from(path)
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default();
        all.into_iter().filter(|(_, d)| *d == dir).collect()
    };
    if chosen.is_empty() {
        return Err("không xác định được crate sắp phát hành".into());
    }
    for (name, dir) in chosen {
        let mut args = vec![
            "package",
            "--list",
            "--allow-dirty",
            "--offline",
            "-p",
            name.as_str(),
        ];
        if let Some(m) = manifest {
            args.extend(["--manifest-path", m]);
        }
        let list = run("cargo", &args, cwd)?;
        for rel in String::from_utf8_lossy(&list)
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
        {
            // Windows: `cargo package --list` in `src\lib.rs` ⇒ đưa về `/` như mọi nhãn tệp khác (CI Windows 03/12/2026).
            let rel = rel.replace('\\', "/");
            let rel = rel.as_str();
            // Tệp cargo tự sinh: `Cargo.toml.orig` là Cargo.toml gốc; `.cargo_vcs_info.json`, Cargo.lock (của workspace).
            let src = match rel {
                "Cargo.toml.orig" => dir.join("Cargo.toml"),
                ".cargo_vcs_info.json" | "Cargo.toml" => continue,
                r => dir.join(r),
            };
            if src.is_file() {
                c.files.push((format!("{name}/{rel}"), src));
            }
        }
    }
    Ok(())
}

fn max_bytes() -> u64 {
    std::env::var("TSUGUARD_PUBLISH_MAX_MB")
        .ok()
        .and_then(|v| v.trim().parse::<u64>().ok())
        .unwrap_or(DEFAULT_MAX_MB)
        .saturating_mul(1 << 20)
}

fn collect_docker(image: &str, cwd: &Path, work: &Work, c: &mut Collected) -> Result<(), String> {
    if image.starts_with('-') {
        return Err("tên ảnh không hợp lệ".into());
    }
    let size: u64 = String::from_utf8_lossy(&run(
        "docker",
        &["image", "inspect", "--format", "{{.Size}}", image],
        cwd,
    )?)
    .trim()
    .parse()
    .unwrap_or(u64::MAX);
    if size > max_bytes() {
        // Quá lớn: chỉ cấu hình (ENV, nhãn, lệnh) + lịch sử build (ARG/RUN) - nơi secret hay lọt nhất.
        let config = run(
            "docker",
            &["image", "inspect", "--format", "{{json .Config}}", image],
            cwd,
        )?;
        let history = run(
            "docker",
            &["history", "--no-trunc", "--format", "{{.CreatedBy}}", image],
            cwd,
        )?;
        c.texts.push((
            "cấu hình ảnh".into(),
            String::from_utf8_lossy(&config).into_owned(),
        ));
        c.texts.push((
            "lịch sử build".into(),
            String::from_utf8_lossy(&history).into_owned(),
        ));
        c.notes.push(format!(
            "ảnh {} MB > giới hạn {} MB (TSUGUARD_PUBLISH_MAX_MB): chỉ quét cấu hình + lịch sử build, KHÔNG quét tệp trong các lớp",
            size >> 20,
            max_bytes() >> 20
        ));
        return Ok(());
    }
    let tar = work.0.join("image.tar");
    let tar_s = tar.display().to_string();
    run("docker", &["save", "-o", &tar_s, image], cwd)?;
    let img = work.sub("image")?;
    if !extract(&tar, &img) {
        return Err("không giải nén được docker save".into());
    }
    let _ = std::fs::remove_file(&tar);
    c.dirs.push(("ảnh".into(), img.clone()));
    // Mỗi lớp là một tar (có thể nén) trong ảnh: giải từng lớp vào thư mục riêng.
    let mut stack = vec![img];
    let mut layer = 0;
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else {
            continue;
        };
        for e in rd.flatten() {
            let p = e.path();
            let Ok(ft) = e.file_type() else { continue };
            if ft.is_dir() {
                stack.push(p);
            } else if ft.is_file() && looks_like_layer(&p) {
                let dest = work.sub(&format!("layer-{layer}"))?;
                if extract(&p, &dest) {
                    c.dirs.push((format!("lớp {layer}"), dest));
                    layer += 1;
                }
            }
        }
    }
    Ok(())
}

/// Lớp ảnh: `*/layer.tar` (định dạng cũ) hoặc blob `blobs/sha256/<băm>` có đầu tar/gzip/zstd.
fn looks_like_layer(p: &Path) -> bool {
    if p.file_name().is_some_and(|n| n == "layer.tar") {
        return true;
    }
    let mut head = [0u8; 262];
    let n = std::fs::File::open(p)
        .and_then(|mut f| std::io::Read::read(&mut f, &mut head))
        .unwrap_or(0);
    let magic_gz = n >= 2 && head[..2] == [0x1f, 0x8b];
    let magic_zstd = n >= 4 && head[..4] == [0x28, 0xb5, 0x2f, 0xfd];
    let magic_tar = n >= 262 && &head[257..262] == b"ustar";
    magic_gz || magic_zstd || magic_tar
}

fn collect_gh(
    files: &[String],
    texts: &[String],
    cwd: &Path,
    work: &Work,
    c: &mut Collected,
) -> Result<(), String> {
    for (i, t) in texts.iter().enumerate() {
        c.texts
            .push((format!("ghi chú/tiêu đề #{}", i + 1), t.clone()));
    }
    for (i, f) in files.iter().enumerate() {
        let mut p = cwd.join(f);
        // `tệp#Nhãn hiển thị`.
        if !p.exists()
            && let Some((base, _)) = f.rsplit_once('#')
        {
            p = cwd.join(base);
        }
        if !p.is_file() {
            c.notes.push(format!("không thấy tệp {}", safe(f)));
            continue;
        }
        if is_archive(&p) {
            let dest = work.sub(&format!("asset-{i}"))?;
            if extract(&p, &dest) {
                c.dirs.push((file_name(&p), dest));
                continue;
            }
            c.notes.push(format!(
                "không giải nén được {} - chỉ quét tệp thô",
                file_name(&p)
            ));
        }
        c.files.push((file_name(&p), p));
    }
    Ok(())
}

// ---------------------------------------------------------------- Quét + quyết định

pub struct Checked {
    pub decision: Decision,
    pub notes: Vec<String>,
    pub label: String,
}

fn relabel(prefix: &str, mut fs: Vec<Finding>) -> Vec<Finding> {
    for f in &mut fs {
        f.path = format!("{prefix}/{}", f.path);
    }
    fs
}

pub fn check(target: &Target, cwd: &Path) -> Result<Checked, String> {
    let work = Work::new()?;
    let mut c = Collected::default();
    match target {
        Target::Npm {
            pack_args, tarball, ..
        } => collect_npm(pack_args, tarball.as_deref(), cwd, &work, &mut c)?,
        Target::Cargo {
            manifest,
            packages,
            workspace,
        } => collect_cargo(manifest.as_deref(), packages, *workspace, cwd, &mut c)?,
        Target::Docker { image } => collect_docker(image, cwd, &work, &mut c)?,
        Target::GhRelease { files, texts } => collect_gh(files, texts, cwd, &work, &mut c)?,
    }
    let (scanner, policy) = gate::scanner_for(cwd, true)?;
    let mut report = Report::default();
    for (label, dir) in &c.dirs {
        let r = scanner.scan_detached(dir);
        report.findings.extend(relabel(label, r.findings));
        report
            .repo_suppressed
            .extend(relabel(label, r.repo_suppressed));
        report
            .too_large
            .extend(r.too_large.into_iter().map(|p| format!("{label}/{p}")));
        report
            .cloud_only
            .extend(r.cloud_only.into_iter().map(|p| format!("{label}/{p}")));
    }
    for (label, file) in &c.files {
        let r = scanner.scan_detached(file);
        report.findings.extend(r.findings.into_iter().map(|mut f| {
            f.path.clone_from(label);
            f
        }));
        report
            .too_large
            .extend(r.too_large.iter().map(|_| label.clone()));
        report
            .cloud_only
            .extend(r.cloud_only.iter().map(|_| label.clone()));
    }
    for (label, text) in &c.texts {
        let mut fs = scanner.scan_bytes(label, text.as_bytes());
        fs.retain(|f| !scanner.config.is_allowed(f));
        report.findings.extend(fs);
    }
    if !report.too_large.is_empty() {
        c.notes.push(format!(
            "{} tệp quá lớn không quét (vd. {})",
            report.too_large.len(),
            safe(&report.too_large[0])
        ));
    }
    if !report.cloud_only.is_empty() {
        c.notes.push(format!(
            "{} tệp chỉ có trên đám mây (OneDrive...) không quét - Tsu Guard không tải về; đặt \"luôn giữ trên thiết bị\" rồi chạy lại (vd. {})",
            report.cloud_only.len(),
            safe(&report.cloud_only[0])
        ));
    }
    let decision = gate::decide(
        report.findings,
        report.repo_suppressed,
        Gate::Publish,
        &policy,
        &gate::allow_list(),
    );
    gate::log_bypasses(
        &decision,
        Gate::Publish,
        &cwd.display().to_string(),
        &target.label(),
    )?;
    Ok(Checked {
        decision,
        notes: c.notes,
        label: target.label(),
    })
}

fn timeout() -> Duration {
    let secs = std::env::var("TSUGUARD_PUBLISH_TIMEOUT")
        .ok()
        .and_then(|v| v.trim().parse::<u64>().ok())
        .filter(|v| *v > 0)
        .unwrap_or(300);
    Duration::from_secs(secs)
}

pub fn render(ch: &Checked, with_masked: bool) -> String {
    use std::fmt::Write;
    let d = &ch.decision;
    let mut out = String::new();
    if d.items.is_empty() && d.repo_suppressed == 0 && ch.notes.is_empty() {
        return out;
    }
    let _ = writeln!(
        out,
        "Tsu Guard [publish: {}]: {} phát hiện trong nội dung sắp phát hành",
        ch.label,
        d.items.len()
    );
    for i in &d.items {
        let f = &i.finding;
        let tag = if i.bypassed {
            "VƯỢT (TSUGUARD_ALLOW)".to_owned()
        } else {
            i.action.label_vi().to_owned()
        };
        let masked = match (&f.masked, with_masked) {
            (Some(m), true) => format!("  {m}"),
            _ => String::new(),
        };
        let loc = if f.line == 0 {
            safe(&f.path)
        } else {
            format!("{}:{}", safe(&f.path), f.line)
        };
        let _ = writeln!(
            out,
            "  {tag} [{}] {} - {}  {loc}{masked}\n      vân tay {}  vì: {}",
            f.severity.label_vi(),
            f.rule,
            safe(&f.description),
            f.fingerprint,
            i.reason
        );
    }
    if d.repo_suppressed > 0 {
        let _ = writeln!(
            out,
            "  {} phát hiện bị cấu hình repo bỏ qua (chính sách cho phép).",
            d.repo_suppressed
        );
    }
    for n in &ch.notes {
        let _ = writeln!(out, "  lưu ý: {n}");
    }
    if d.blocked() {
        let fps: Vec<String> = d
            .items
            .iter()
            .filter(|i| i.action == Action::Block)
            .map(|i| i.finding.fingerprint.to_string())
            .collect();
        let _ = writeln!(
            out,
            "ĐÃ CHẶN PHÁT HÀNH. Gỡ tệp/giá trị khỏi gói (.npmignore/\"files\", exclude trong Cargo.toml, .dockerignore, build lại ảnh); secret thật: xoay ngay."
        );
        let _ = writeln!(
            out,
            "Dương tính giả, vượt từng phát hiện (có ghi nhật ký): TSUGUARD_ALLOW={} <lệnh phát hành>",
            fps.join(",")
        );
    }
    out
}

/// `tsuguard hook publish -- <lệnh> <đối số...>` (S3 gọi trước khi chạy lệnh gốc). 0 = cho chạy, 1 = chặn.
pub fn run_hook(args: &[String]) -> ExitCode {
    let argv: Vec<String> = match args.first().map(String::as_str) {
        Some("--") => args[1..].to_vec(),
        _ => args.to_vec(),
    };
    let Some(target) = detect(&argv) else {
        return ExitCode::SUCCESS;
    };
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let t = timeout();
    eprintln!(
        "Tsu Guard: đang kiểm nội dung sắp phát hành ({})...",
        target.label()
    );
    match gate::with_timeout(t, move || check(&target, &cwd)) {
        Some(Ok(ch)) => {
            eprint!("{}", render(&ch, true));
            if ch.decision.blocked() {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            }
        }
        Some(Err(e)) => {
            eprintln!(
                "tsuguard: không kiểm được nội dung phát hành ({}) - cho qua, hãy tự kiểm.",
                safe(&e)
            );
            ExitCode::SUCCESS
        }
        None => {
            eprintln!(
                "tsuguard: kiểm phát hành quá {} s (TSUGUARD_PUBLISH_TIMEOUT) - cho qua, hãy tự kiểm.",
                t.as_secs()
            );
            ExitCode::SUCCESS
        }
    }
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
                PathBuf::from("/w/sub")
            )]
        );
        assert!(in_command_line("npm test && cargo build", Path::new("/w")).is_empty());
    }
}
