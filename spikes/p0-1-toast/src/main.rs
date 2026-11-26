//! Spike P0-1 - cầu nối WSL → toast Windows.
//!
//! - Dữ liệu thông báo đi qua STDIN (JSON mỗi dòng), KHÔNG qua argv (argv đọc được bởi mọi tiến trình
//!   qua `Win32_Process.CommandLine` / `/proc/<pid>/cmdline`).
//! - Che bí mật TRƯỚC khi rời tiến trình: chỉ còn loại + độ dài, không ký tự nào của giá trị.
//! - argv chỉ chứa mã PowerShell (`-EncodedCommand`), không phụ thuộc đường dẫn tệp script.
//!
//! Đo: thời gian một-lần (khởi động powershell mỗi thông báo) và chế độ tiến trình thường trực;
//! kiểm argv thật trên Windows không chứa dữ liệu; kiểm chuỗi độc (thẻ XML, Unicode) không phá toast.
//!
//! Dùng: `spike-toast <số-lần-đo>` (chạy trong WSL, hiện toast thật trên màn hình).

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::time::Instant;

use base64::Engine as _;

const SCRIPT: &str = include_str!("../toast.ps1");
const POWERSHELL: &str = "/mnt/c/Windows/System32/WindowsPowerShell/v1.0/powershell.exe";
/// Dấu nhận biết nằm trong THÂN thông báo: không bao giờ được thấy trong argv.
const MARKER: &str = "TSUGUARD-SPIKE-MARKER-7f3a";

/// Che: giữ tiền tố loại đã biết (không bí mật) + độ dài. Không giữ ký tự cuối/đầu của phần bí mật.
fn redact(kind: &str, secret: &str) -> String {
    let prefixes = ["ghp_", "github_pat_", "glpat-", "xoxb-", "sk_live_", "AKIA", "npm_"];
    let prefix = prefixes.iter().find(|p| secret.starts_with(**p)).copied().unwrap_or("");
    format!("{kind} {prefix}… ({} ký tự)", secret.chars().count())
}

fn encoded_command() -> String {
    let utf16: Vec<u8> = SCRIPT.encode_utf16().flat_map(u16::to_le_bytes).collect();
    base64::engine::general_purpose::STANDARD.encode(utf16)
}

fn spawn() -> std::io::Result<(Child, BufReader<std::process::ChildStdout>)> {
    let mut child = Command::new(POWERSHELL)
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-EncodedCommand"])
        .arg(encoded_command())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .current_dir("/mnt/c/Windows/System32")
        .spawn()?;
    let stdout = child.stdout.take().ok_or_else(|| std::io::Error::other("no stdout"))?;
    Ok((child, BufReader::new(stdout)))
}

fn read_line(r: &mut BufReader<std::process::ChildStdout>) -> String {
    let mut s = String::new();
    let _ = r.read_line(&mut s);
    s.trim().to_owned()
}

fn message(id: usize, body: &str) -> String {
    serde_json::json!({
        "id": format!("spike-{id}"),
        "title": "Tsu Guard (spike P0-1, thử nghiệm)",
        "body": body,
        "source": "repo-gia/.env dòng 3",
    })
    .to_string()
}

fn stats(label: &str, mut v: Vec<u128>) {
    v.sort_unstable();
    if v.is_empty() {
        return;
    }
    let p = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize];
    println!("{label}: n={} min={} p50={} p95={} max={} ms", v.len(), v[0], p(0.5), p(0.95), v[v.len() - 1]);
}

/// Đọc CommandLine của mọi powershell.exe đang chạy, đếm số dòng chứa dấu nhận biết.
fn argv_leaks() -> (usize, usize) {
    let out = Command::new(POWERSHELL)
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "Get-CimInstance Win32_Process -Filter \"Name='powershell.exe'\" | ForEach-Object { $_.CommandLine }",
        ])
        .current_dir("/mnt/c/Windows/System32")
        .output();
    let text = out.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    let leaks = lines.iter().filter(|l| l.contains(MARKER) || l.contains("ghp_")).count();
    (lines.len(), leaks)
}

fn main() {
    let n: usize = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(5);
    // Bí mật GIẢ có hình dạng thật, sinh tại chỗ (không phải token thật).
    let fake_secret = format!("ghp_{}", "EXAMPLE0NOT0REAL".repeat(3).chars().take(36).collect::<String>());
    let body = format!("{MARKER} phát hiện {}", redact("GitHub PAT", &fake_secret));
    assert!(!body.contains(&fake_secret[4..]), "che hỏng");
    println!("argv -EncodedCommand: {} byte (giới hạn dòng lệnh Windows 32767)", encoded_command().len());

    // 1. Một-lần: mỗi thông báo một tiến trình powershell (đo từ spawn tới khi Show() xong).
    let mut oneshot = Vec::new();
    let mut cold_ready = Vec::new();
    for i in 0..n {
        let t = Instant::now();
        let Ok((mut child, mut out)) = spawn() else {
            println!("không chạy được powershell.exe");
            return;
        };
        let ready = read_line(&mut out);
        cold_ready.push(t.elapsed().as_millis());
        if let Some(stdin) = child.stdin.as_mut() {
            let _ = writeln!(stdin, "{}", message(i, &body));
        }
        let res = read_line(&mut out);
        oneshot.push(t.elapsed().as_millis());
        drop(child.stdin.take());
        let _ = child.wait();
        if ready != "READY" || !res.starts_with("OK") {
            println!("lần {i}: ready='{ready}' kết quả='{res}'");
        }
    }
    stats("một-lần: tới READY (khởi động)", cold_ready);
    stats("một-lần: tổng tới khi toast hiện", oneshot);

    // 2. Thường trực: một tiến trình, nhiều thông báo; kiểm argv khi nó đang sống.
    let Ok((mut child, mut out)) = spawn() else { return };
    let _ = read_line(&mut out);
    let mut warm = Vec::new();
    let hostile = [
        "<toast><visual><binding template=\"ToastGeneric\"><text>CHÈN</text></binding></visual></toast>",
        "\"; Remove-Item C:\\ -WhatIf; \" $(Get-Date) `whoami`",
        "Tiếng Việt có dấu: Phát hiện khoá bí mật trong tệp cấu hình 🔐",
        &"x".repeat(5000),
    ];
    let mut hostile_ok = 0;
    for i in 0..n {
        let t = Instant::now();
        if let Some(stdin) = child.stdin.as_mut() {
            let _ = writeln!(stdin, "{}", message(100 + i, &body));
        }
        let res = read_line(&mut out);
        warm.push(t.elapsed().as_millis());
        if !res.starts_with("OK") {
            println!("thường trực {i}: '{res}'");
        }
    }
    for (i, h) in hostile.iter().enumerate() {
        if let Some(stdin) = child.stdin.as_mut() {
            let _ = writeln!(stdin, "{}", message(200 + i, h));
        }
        if read_line(&mut out).starts_with("OK") {
            hostile_ok += 1;
        }
    }
    let (procs, leaks) = argv_leaks();
    drop(child.stdin.take());
    let _ = child.wait();
    stats("thường trực: mỗi thông báo", warm);
    println!("chuỗi độc hiển thị an toàn (OK, không lỗi XML): {hostile_ok}/{}", hostile.len());
    println!("argv: đã đọc CommandLine của {procs} tiến trình powershell.exe, số dòng lộ dữ liệu: {leaks}");
}
