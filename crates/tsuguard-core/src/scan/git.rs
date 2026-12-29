//! Gọi `git` chỉ đọc + phân tích patch thành các đoạn dòng thêm mới.
//!
//! An toàn khi quét repo lạ: tắt mọi thứ trong cấu hình repo có thể chạy lệnh tuỳ ý trong các thao tác đọc
//! (`core.fsmonitor`, diff/textconv ngoài, pager), không hỏi mật khẩu, không khoá chỉ mục.

use std::collections::HashSet;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const SAFE_CONFIG: &[&str] = &[
    "-c",
    "core.fsmonitor=false",
    "-c",
    "core.untrackedCache=false",
    "-c",
    "core.quotePath=false",
    "-c",
    "diff.external=",
    "-c",
    "core.pager=cat",
];

pub(crate) fn command(dir: &Path) -> Command {
    let mut c = Command::new("git");
    c.arg("-C")
        .arg(dir)
        .args(SAFE_CONFIG)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("GIT_PAGER", "cat")
        .env_remove("GIT_EXTERNAL_DIFF")
        .stdin(Stdio::null());
    c
}

pub(crate) fn run(dir: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let out = command(dir)
        .args(args)
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| format!("không chạy được git: {e}"))?;
    if !out.status.success() {
        let msg = String::from_utf8_lossy(&out.stderr);
        return Err(format!(
            "git {} lỗi: {}",
            args.first().copied().unwrap_or(""),
            msg.lines().next().unwrap_or("").trim()
        ));
    }
    Ok(out.stdout)
}

/// Thư mục gần nhất (tính từ `dir` đã giải liên kết) mà git coi là repo: có `.git` là tệp, hoặc là thư mục có `HEAD`.
/// Chỉ `stat`, không gọi git: trên Windows mỗi lần gọi git tốn hơn 100 ms. Đây là ỨNG VIÊN: chỉ git mới xác nhận được
/// repo hợp lệ và đúng chủ (`safe.directory`). `None` = không tự dò được, phải hỏi git.
pub(crate) fn candidate(dir: &Path) -> Option<Option<PathBuf>> {
    if ["GIT_DIR", "GIT_WORK_TREE"]
        .iter()
        .any(|k| std::env::var_os(k).is_some())
    {
        return None;
    }
    let dir = dir.canonicalize().ok()?;
    let is_repo = |d: &&Path| {
        let git = d.join(".git");
        may_exist(&git) && (!git.is_dir() || may_exist(&git.join("HEAD")))
    };
    Some(dir.ancestors().find(is_repo).map(Path::to_path_buf))
}

/// Chỉ `false` khi chắc chắn không có (lỗi quyền đọc ⇒ coi như có, để git quyết định).
pub(crate) fn may_exist(path: &Path) -> bool {
    match path.symlink_metadata() {
        Ok(_) => true,
        Err(e) => e.kind() != std::io::ErrorKind::NotFound,
    }
}

/// Gốc repo chứa `dir`, nếu có.
pub(crate) fn toplevel(dir: &Path) -> Option<PathBuf> {
    if candidate(dir) == Some(None) {
        return None;
    }
    let out = run(dir, &["rev-parse", "--show-toplevel"]).ok()?;
    let s = String::from_utf8(out).ok()?;
    let p = PathBuf::from(s.trim_end_matches(['\n', '\r']));
    (!p.as_os_str().is_empty()).then_some(p)
}

fn split_z(data: &[u8]) -> impl Iterator<Item = String> + '_ {
    data.split(|&b| b == 0)
        .filter(|s| !s.is_empty())
        .map(|s| String::from_utf8_lossy(s).into_owned())
}

/// Tệp tracked + tệp/thư mục bị ignore của một repo (đường dẫn tương đối gốc repo, dùng `/`).
pub(crate) struct RepoIndex {
    pub root: PathBuf,
    tracked: HashSet<String>,
    ignored_files: HashSet<String>,
    /// Thư mục bị ignore, có `/` ở cuối.
    ignored_dirs: Vec<String>,
}

impl RepoIndex {
    pub fn load(root: &Path) -> Result<Self, String> {
        let tracked = split_z(&run(root, &["ls-files", "-z", "--cached"])?).collect();
        let mut ignored_files = HashSet::new();
        let mut ignored_dirs = Vec::new();
        let ignored = run(
            root,
            &[
                "ls-files",
                "-z",
                "--others",
                "--ignored",
                "--exclude-standard",
                "--directory",
            ],
        )?;
        for p in split_z(&ignored) {
            if p.ends_with('/') {
                ignored_dirs.push(p);
            } else {
                ignored_files.insert(p);
            }
        }
        Ok(Self {
            root: root.to_path_buf(),
            tracked,
            ignored_files,
            ignored_dirs,
        })
    }

    pub fn tracked(&self, rel: &str) -> bool {
        self.tracked.contains(rel)
    }

    pub fn ignored(&self, rel: &str) -> bool {
        self.ignored_files.contains(rel)
            || self
                .ignored_dirs
                .iter()
                .any(|d| rel.starts_with(d.as_str()))
    }
}

/// Một khối dòng thêm liên tiếp trong patch.
#[derive(Debug, Default)]
pub(crate) struct Fragment {
    pub commit: Option<String>,
    pub path: String,
    /// Số dòng (trong tệp mới) của dòng đầu khối.
    pub start_line: usize,
    pub text: Vec<u8>,
}

/// Dấu mở đầu mỗi commit trong `git log --format`.
pub(crate) const COMMIT_MARK: &[u8] = b"\x00tsuguard-commit ";

/// Phân tích patch `-U0` theo luồng; gọi `emit` với mỗi khối dòng thêm.
pub(crate) fn parse_patch(
    reader: impl BufRead,
    mut emit: impl FnMut(Fragment),
) -> std::io::Result<()> {
    let mut reader = reader;
    let mut commit: Option<String> = None;
    let mut path: Option<String> = None;
    let mut in_header = false;
    let mut next_line = 0usize;
    let mut cur: Option<Fragment> = None;
    let mut buf = Vec::new();
    let flush = |cur: &mut Option<Fragment>, emit: &mut dyn FnMut(Fragment)| {
        if let Some(f) = cur.take()
            && !f.text.is_empty()
        {
            emit(f);
        }
    };
    loop {
        buf.clear();
        if reader.read_until(b'\n', &mut buf)? == 0 {
            break;
        }
        let line = buf.strip_suffix(b"\n").unwrap_or(&buf);
        if let Some(rest) = line.strip_prefix(COMMIT_MARK) {
            flush(&mut cur, &mut emit);
            commit = Some(String::from_utf8_lossy(rest).trim().to_owned());
            path = None;
            in_header = false;
            continue;
        }
        if line.starts_with(b"diff --git ") {
            flush(&mut cur, &mut emit);
            path = None;
            in_header = true;
            continue;
        }
        if in_header {
            if let Some(p) = line.strip_prefix(b"+++ ") {
                path = parse_header_path(p);
                continue;
            } else if line.starts_with(b"@@") {
                in_header = false;
            } else {
                continue;
            }
        }
        if line.starts_with(b"@@") {
            flush(&mut cur, &mut emit);
            next_line = hunk_new_start(line).unwrap_or(0);
            continue;
        }
        let Some(p) = &path else { continue };
        match line.first() {
            Some(b'+') => {
                let f = cur.get_or_insert_with(|| Fragment {
                    commit: commit.clone(),
                    path: p.clone(),
                    start_line: next_line,
                    text: Vec::new(),
                });
                if !f.text.is_empty() {
                    f.text.push(b'\n');
                }
                f.text.extend_from_slice(&line[1..]);
                next_line += 1;
            }
            Some(b'-') => flush(&mut cur, &mut emit),
            Some(b' ') => {
                flush(&mut cur, &mut emit);
                next_line += 1;
            }
            _ => {}
        }
    }
    flush(&mut cur, &mut emit);
    Ok(())
}

/// `+++ b/đường/dẫn` hoặc `+++ "b/đường\tdẫn"` (C-quote) hoặc `+++ /dev/null`.
fn parse_header_path(p: &[u8]) -> Option<String> {
    let p = p.strip_suffix(b"\r").unwrap_or(p);
    if p == b"/dev/null" {
        return None;
    }
    let raw = if p.first() == Some(&b'"') {
        unquote(p)?
    } else {
        p.to_vec()
    };
    let raw = raw.strip_prefix(b"b/").map(<[u8]>::to_vec).unwrap_or(raw);
    Some(String::from_utf8_lossy(&raw).into_owned())
}

fn unquote(q: &[u8]) -> Option<Vec<u8>> {
    let inner = q.strip_prefix(b"\"")?.strip_suffix(b"\"")?;
    let mut out = Vec::with_capacity(inner.len());
    let mut i = 0;
    while i < inner.len() {
        let b = inner[i];
        if b != b'\\' {
            out.push(b);
            i += 1;
            continue;
        }
        let n = *inner.get(i + 1)?;
        match n {
            b'0'..=b'7' => {
                let oct = inner.get(i + 1..i + 4)?;
                let v = oct.iter().try_fold(0u16, |acc, &d| {
                    (b'0'..=b'7')
                        .contains(&d)
                        .then(|| acc * 8 + u16::from(d - b'0'))
                })?;
                out.push(u8::try_from(v).ok()?);
                i += 4;
                continue;
            }
            b'n' => out.push(b'\n'),
            b't' => out.push(b'\t'),
            b'r' => out.push(b'\r'),
            b'a' => out.push(7),
            b'b' => out.push(8),
            b'f' => out.push(12),
            b'v' => out.push(11),
            other => out.push(other),
        }
        i += 2;
    }
    Some(out)
}

/// `@@ -a,b +c,d @@` ⇒ c.
fn hunk_new_start(line: &[u8]) -> Option<usize> {
    let s = std::str::from_utf8(line).ok()?;
    let plus = s.split_whitespace().find(|t| t.starts_with('+'))?;
    plus[1..].split(',').next()?.parse().ok()
}

/// Chạy `git` và phân tích stdout theo luồng (cho `log -p` rất dài).
pub(crate) fn stream_patch(
    dir: &Path,
    args: &[&str],
    emit: impl FnMut(Fragment),
) -> Result<(), String> {
    let mut child = command(dir)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("không chạy được git: {e}"))?;
    let stdout = child.stdout.take().ok_or("không đọc được stdout của git")?;
    let parsed = parse_patch(BufReader::with_capacity(1 << 20, stdout), emit);
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    parsed.map_err(|e| e.to_string())?;
    if !out.status.success() {
        let msg = String::from_utf8_lossy(&out.stderr);
        return Err(format!(
            "git lỗi: {}",
            msg.lines().next().unwrap_or("").trim()
        ));
    }
    Ok(())
}

/// Khối đọc khi kiểm tệp toàn byte 0 (D5, `DISK_AND_WSL_SAFETY.md`).
const ZERO_CHUNK: usize = 1 << 20;

/// Đọc luồng `git cat-file --batch` cho `n` đối tượng, trả kích thước của những blob > 0 byte mà toàn byte 0 (theo
/// thứ tự yêu cầu; `None` = có nội dung khác 0, rỗng hoặc thiếu). Đọc theo khối 1 MiB, không giữ nội dung.
pub(crate) fn read_zero_batch(mut r: impl BufRead, n: usize) -> std::io::Result<Vec<Option<u64>>> {
    let bad = |m: &str| std::io::Error::new(std::io::ErrorKind::InvalidData, m.to_owned());
    let mut out = Vec::with_capacity(n);
    let mut header = Vec::new();
    let mut buf = vec![0u8; ZERO_CHUNK];
    for _ in 0..n {
        header.clear();
        if r.read_until(b'\n', &mut header)? == 0 {
            return Err(bad("cat-file kết thúc sớm"));
        }
        let h = String::from_utf8_lossy(&header);
        let mut parts = h.split_whitespace();
        let (_, kind, size) = (parts.next(), parts.next(), parts.next());
        // `<oid> missing` / `<oid> ambiguous`: không có nội dung theo sau.
        let Some(size) = size.and_then(|s| s.parse::<u64>().ok()) else {
            out.push(None);
            continue;
        };
        let mut left = size;
        let mut zero = size > 0;
        while left > 0 {
            let want = usize::try_from(left.min(ZERO_CHUNK as u64)).unwrap_or(ZERO_CHUNK);
            r.read_exact(&mut buf[..want])?;
            zero = zero && buf[..want].iter().all(|&b| b == 0);
            left -= want as u64;
        }
        let mut nl = [0u8; 1];
        r.read_exact(&mut nl)?;
        if nl[0] != b'\n' {
            return Err(bad("cat-file sai định dạng"));
        }
        out.push((zero && kind == Some("blob")).then_some(size));
    }
    Ok(out)
}

/// Kiểm các blob (mã băm đầy đủ) bằng một tiến trình `git cat-file --batch`; trả (chỉ số, kích thước) của blob toàn byte 0.
pub(crate) fn zero_filled(dir: &Path, oids: &[&str]) -> Result<Vec<(usize, u64)>, String> {
    if oids.is_empty() {
        return Ok(Vec::new());
    }
    let mut child = command(dir)
        .args(["cat-file", "--batch"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("không chạy được git: {e}"))?;
    let mut stdin = child.stdin.take().ok_or("không ghi được stdin của git")?;
    let list: Vec<u8> = oids
        .iter()
        .flat_map(|o| [o.as_bytes(), b"\n"].concat())
        .collect();
    // Ghi ở luồng riêng: danh sách dài + kết quả lớn sẽ kẹt nếu ghi và đọc cùng một luồng.
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(&list);
    });
    let stdout = child.stdout.take().ok_or("không đọc được stdout của git")?;
    let res = read_zero_batch(BufReader::with_capacity(ZERO_CHUNK, stdout), oids.len());
    let _ = writer.join();
    let status = child.wait().map_err(|e| e.to_string())?;
    let sizes = res.map_err(|e| format!("git cat-file: {e}"))?;
    if !status.success() {
        return Err("git cat-file lỗi".into());
    }
    Ok(sizes
        .into_iter()
        .enumerate()
        .filter_map(|(i, s)| s.map(|s| (i, s)))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_batch_reads_sizes_and_skips_missing() -> std::io::Result<()> {
        let mut data =
            b"a blob 3\n\0\0\0\nb missing\nc blob 2\n\0x\nd blob 0\n\ne tree 1\n\0\n".to_vec();
        data.extend(b"f blob 4\n\0\0\0\0\n");
        let got = read_zero_batch(&data[..], 6)?;
        assert_eq!(got, vec![Some(3), None, None, None, None, Some(4)]);
        assert!(read_zero_batch(&b"a blob 9\n\0"[..], 1).is_err());
        assert!(read_zero_batch(&b""[..], 1).is_err());
        Ok(())
    }

    #[test]
    fn parses_added_blocks_with_line_numbers() -> std::io::Result<()> {
        let patch = b"\x00tsuguard-commit abc123\n\
diff --git a/x.txt b/x.txt\n\
--- a/x.txt\n\
+++ b/x.txt\n\
@@ -1,0 +2,2 @@\n\
+one\n\
++++two\n\
@@ -9 +10,0 @@\n\
-gone\n\
diff --git a/\"q\\tz\" b/\"q\\tz\"\n\
+++ \"b/q\\tz\\303\\251\"\n\
@@ -0,0 +1 @@\n\
+three\n";
        let mut got = Vec::new();
        parse_patch(&patch[..], |f| got.push(f))?;
        assert_eq!(got.len(), 2, "{got:?}");
        assert_eq!(got[0].commit.as_deref(), Some("abc123"));
        assert_eq!((got[0].path.as_str(), got[0].start_line), ("x.txt", 2));
        assert_eq!(got[0].text, b"one\n+++two");
        assert_eq!(got[1].path, "q\tzé");
        assert_eq!(got[1].start_line, 1);
        Ok(())
    }

    #[test]
    fn unquote_rejects_malformed() {
        assert!(unquote(b"\"abc").is_none());
        assert!(unquote(b"\"a\\9\"").is_some());
        assert!(unquote(b"\"a\\777\"").is_none());
    }
}
