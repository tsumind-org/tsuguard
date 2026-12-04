//! `tsuguard export` - xuất dữ liệu của người dùng ra MỘT tệp `.tsubak` bản 1 (ADR-0015 mục 2.4, `LOCAL_SYNC.md` mục 9,
//! APP_INTEGRITY I6). Mặc định mã hoá (Argon2id + XChaCha20-Poly1305 qua `tsuguard-tsubak`); mật khẩu CHỈ đọc từ stdin.
//! Không mạng; chỉ ghi đúng tệp người dùng chọn (600 trên Unix, ghi nguyên tử).
//!
//! Danh sách tệp là danh sách CHO PHÉP (không phải "mọi thứ trừ ..."): tệp mới thêm vào thư mục dữ liệu sau này không tự
//! lọt vào bản xuất. KHÔNG BAO GIỜ gồm khoá HMAC/DPAPI (`fingerprint.key*`, `history.key*`), mốc neo (`*.anchor.json`,
//! `anchors/`), bộ đệm cập nhật (`update/`), tệp tạm, và `backups/` (bản sao cấu hình công cụ khác lúc cài - có thể chứa
//! bí mật của công cụ đó, không phải dữ liệu Tsu Guard).

use std::io::{IsTerminal, Read};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use tsuguard_agent::paths;
use tsuguard_tsubak as tsubak;
use zeroize::Zeroizing;

/// Mã sản phẩm ghi trong `tsubak.json` - tệp của app khác bị từ chối khi nhập.
pub const APP: &str = "tsuguard";
/// Lược đồ dữ liệu của bản xuất (đổi cấu trúc thư mục trong `.tsubak` ⇒ tăng).
pub const SCHEMA_VERSION: u32 = 1;
/// Trần đọc stdin (mật khẩu): đủ cho mọi mật khẩu thật, chặn đầu vào vô hạn.
const MAX_PASSWORD_BYTES: u64 = 4096;

/// Tệp đơn trong thư mục dữ liệu được xuất. `history.jsonl.pre-*` (bản lưu trước rekey/chuyển đổi) xử lý riêng.
const DATA_FILES: &[&str] = &["history.jsonl", "consent.json", "bypass.jsonl"];
/// Tệp đơn trong thư mục cấu hình được xuất (`[[allow]]`, chính sách đích nằm trong `config.toml`).
const CONFIG_FILES: &[&str] = &["config.toml"];
/// Thư mục con của thư mục dữ liệu: chỉ tệp thường ở cấp đầu, đúng đuôi.
const DATA_DIRS: &[(&str, &str)] = &[("reports", ".md")];
/// Thư mục con của thư mục cấu hình.
const CONFIG_DIRS: &[(&str, &str)] = &[("ioc", ".toml")];

const USAGE: &str = "cách dùng: tsuguard export --out TỆP.tsubak [--no-encrypt] [--overwrite] [--json]\n\
  Mật khẩu (>= 10 ký tự) đọc từ stdin, vd. bash: read -rs P && printf '%s' \"$P\" | tsuguard export --out du-lieu.tsubak";

#[derive(Debug)]
struct Opts {
    out: PathBuf,
    encrypt: bool,
    overwrite: bool,
    json: bool,
}

fn parse(args: &[String]) -> Result<Opts, String> {
    let mut out = None;
    let (mut encrypt, mut overwrite, mut json) = (true, false, false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--out" => {
                out = Some(PathBuf::from(
                    it.next().ok_or(format!("--out thiếu tệp\n{USAGE}"))?,
                ))
            }
            "--no-encrypt" => encrypt = false,
            "--overwrite" => overwrite = true,
            "--json" => json = true,
            other => return Err(format!("export: đối số lạ {other}\n{USAGE}")),
        }
    }
    let out = out.ok_or(format!("export: thiếu --out\n{USAGE}"))?;
    if out.as_os_str().is_empty() || out.file_name().is_none() {
        return Err("export: --out phải là đường dẫn tệp".into());
    }
    Ok(Opts {
        out,
        encrypt,
        overwrite,
        json,
    })
}

/// Một tệp sẽ vào bản xuất: đường dẫn trong `.tsubak` + nội dung.
fn entry(path: String, data: Vec<u8>) -> tsubak::Entry {
    tsubak::Entry { path, data }
}

/// Đọc tệp thường (không theo liên kết tượng trưng: liên kết trong thư mục dữ liệu là bất thường ⇒ bỏ qua).
fn read_regular(p: &Path) -> Result<Option<Vec<u8>>, String> {
    match std::fs::symlink_metadata(p) {
        Ok(m) if m.file_type().is_file() => std::fs::read(p)
            .map(Some)
            .map_err(|e| format!("đọc {}: {e}", p.display())),
        Ok(_) => Ok(None),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("đọc {}: {e}", p.display())),
    }
}

/// Tên tệp thường trong `dir` (cấp đầu, đã sắp xếp) thoả `keep`.
fn names_in(dir: &Path, keep: impl Fn(&str) -> bool) -> Result<Vec<String>, String> {
    let rd = match std::fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("đọc thư mục {}: {e}", dir.display())),
    };
    let mut names = Vec::new();
    for item in rd {
        let item = item.map_err(|e| format!("đọc thư mục {}: {e}", dir.display()))?;
        let Ok(name) = item.file_name().into_string() else {
            continue;
        };
        if keep(&name) && item.file_type().is_ok_and(|t| t.is_file()) {
            names.push(name);
        }
    }
    names.sort();
    Ok(names)
}

/// Bản lưu lịch sử trước rekey/chuyển đổi khoá (`history.jsonl.pre-rekey-<t>`, `.pre-pn-<t>`, kèm `.label.txt`).
fn is_history_archive(name: &str) -> bool {
    name.strip_prefix("history.jsonl.pre-").is_some_and(|rest| {
        !rest.is_empty()
            && rest
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_'))
    })
}

/// Đường dẫn `root/rel` CHỈ khi nằm trong `root` (`INSTALL_LOCATIONS.md` mục 5, phiếu XD-0001): `rel` chỉ gồm tên thường
/// (không `..`, `.`, gốc, ổ đĩa) và không chặng nào bên dưới `root` là liên kết tượng trưng (liên kết có thể trỏ ra thư mục cha
/// `tsumind/` - nơi máy phát triển giữ tệp `*.env` thông tin xác thực). `None` ⇒ bỏ qua như tệp không có.
pub fn inside(root: &Path, rel: &str) -> Option<PathBuf> {
    let rel = Path::new(rel);
    let mut p = root.to_path_buf();
    for c in rel.components() {
        let std::path::Component::Normal(name) = c else {
            return None;
        };
        p.push(name);
        match std::fs::symlink_metadata(&p) {
            Ok(m) if m.file_type().is_symlink() => return None,
            _ => {}
        }
    }
    (p != *root).then_some(p)
}

/// Tệp thường `root/rel` (qua [`inside`]).
fn read_inside(root: &Path, rel: &str) -> Result<Option<Vec<u8>>, String> {
    match inside(root, rel) {
        Some(p) => read_regular(&p),
        None => Ok(None),
    }
}

/// Tên tệp thường ở cấp đầu của thư mục con `root/sub` (qua [`inside`]; thư mục con là liên kết ⇒ rỗng).
fn names_inside(
    root: &Path,
    sub: &str,
    keep: impl Fn(&str) -> bool,
) -> Result<Vec<String>, String> {
    match inside(root, sub) {
        Some(dir) => names_in(&dir, keep),
        None => Ok(Vec::new()),
    }
}

/// Gom các tệp được phép xuất từ thư mục dữ liệu + cấu hình. `alerts` = cảnh báo daemon đã che (JSON), nếu có.
/// Chỉ đọc bên trong `data`/`config` (thư mục `<sp>/` của Tsu Guard): mọi đường dẫn qua [`inside`].
pub fn collect(
    data: &Path,
    config: &Path,
    alerts: Option<Vec<u8>>,
) -> Result<Vec<tsubak::Entry>, String> {
    let mut out = Vec::new();
    for name in DATA_FILES {
        if let Some(d) = read_inside(data, name)? {
            out.push(entry(format!("data/{name}"), d));
        }
    }
    for name in names_in(data, is_history_archive)? {
        if let Some(d) = read_inside(data, &name)? {
            out.push(entry(format!("data/{name}"), d));
        }
    }
    for (sub, ext) in DATA_DIRS {
        for name in names_inside(data, sub, |n| n.ends_with(ext))? {
            if let Some(d) = read_inside(data, &format!("{sub}/{name}"))? {
                out.push(entry(format!("data/{sub}/{name}"), d));
            }
        }
    }
    if let Some(a) = alerts {
        out.push(entry("data/alerts.json".into(), a));
    }
    for name in CONFIG_FILES {
        if let Some(d) = read_inside(config, name)? {
            out.push(entry(format!("config/{name}"), d));
        }
    }
    for (sub, ext) in CONFIG_DIRS {
        for name in names_inside(config, sub, |n| n.ends_with(ext))? {
            if let Some(d) = read_inside(config, &format!("{sub}/{name}"))? {
                out.push(entry(format!("config/{sub}/{name}"), d));
            }
        }
    }
    Ok(out)
}

/// Cảnh báo của daemon (SQLite, chỉ dữ liệu đã che) ⇒ JSON. Không có CSDL ⇒ `None` (KHÔNG tạo CSDL mới).
fn alerts_json(data: &Path) -> Result<Option<Vec<u8>>, String> {
    let Some(db) = inside(data, "agent.sqlite") else {
        return Ok(None);
    };
    if !std::fs::symlink_metadata(&db).is_ok_and(|m| m.file_type().is_file()) {
        return Ok(None);
    }
    let store = tsuguard_agent::store::Store::open(&db)
        .map_err(|e| format!("mở cảnh báo daemon {}: {e}", db.display()))?;
    alerts_from(&store).map(Some)
}

/// Toàn bộ cảnh báo trong `store`, mới nhất trước, dạng JSON.
pub fn alerts_from(store: &tsuguard_agent::store::Store) -> Result<Vec<u8>, String> {
    let all = store
        .recent(usize::MAX)
        .map_err(|e| format!("đọc cảnh báo daemon: {e}"))?;
    serde_json::to_vec_pretty(&serde_json::json!({ "v": 1, "alerts": all }))
        .map_err(|e| e.to_string())
}

/// Mật khẩu từ stdin: bỏ đúng một dấu xuống dòng cuối; dòng thứ hai ⇒ từ chối (dễ là dán nhầm).
pub fn password_from(mut input: impl Read) -> Result<Zeroizing<String>, String> {
    let mut raw = Zeroizing::new(Vec::new());
    (&mut input)
        .take(MAX_PASSWORD_BYTES + 1)
        .read_to_end(&mut raw)
        .map_err(|e| format!("đọc mật khẩu từ stdin: {e}"))?;
    if raw.len() as u64 > MAX_PASSWORD_BYTES {
        return Err(format!(
            "mật khẩu dài quá {MAX_PASSWORD_BYTES} byte (stdin có đúng là mật khẩu?)"
        ));
    }
    let text = Zeroizing::new(
        String::from_utf8(std::mem::take(&mut *raw))
            .map_err(|_| "mật khẩu không phải UTF-8".to_string())?,
    );
    let trimmed = text
        .strip_suffix("\r\n")
        .or_else(|| text.strip_suffix('\n'))
        .unwrap_or(&text);
    if trimmed.contains(['\n', '\r']) {
        return Err("stdin có nhiều dòng - chỉ đưa đúng một mật khẩu".into());
    }
    if trimmed.is_empty() {
        return Err(
            "chưa có mật khẩu trên stdin (muốn xuất không mã hoá: thêm --no-encrypt)".into(),
        );
    }
    Ok(Zeroizing::new(trimmed.to_owned()))
}

fn message(e: &tsubak::Error) -> String {
    match e {
        tsubak::Error::WeakPassword => {
            format!("mật khẩu cần ít nhất {} ký tự", tsubak::MIN_PASSWORD_LENGTH)
        }
        other => other.to_string(),
    }
}

pub fn run(args: &[String]) -> Result<ExitCode, String> {
    let o = parse(args)?;
    if !o.overwrite && std::fs::symlink_metadata(&o.out).is_ok() {
        return Err(format!(
            "đã có {} - chọn tên khác hoặc thêm --overwrite",
            o.out.display()
        ));
    }
    let password = if o.encrypt {
        let stdin = std::io::stdin();
        if stdin.is_terminal() {
            // Đọc từ terminal sẽ HIỆN mật khẩu lên màn hình (tắt hiển thị cần `unsafe`/termios - không có ở crate này).
            return Err(format!(
                "mật khẩu phải đưa qua stdin, không gõ trực tiếp (sẽ hiện trên màn hình)\n{USAGE}"
            ));
        }
        Some(password_from(stdin.lock())?)
    } else {
        None
    };
    let data = paths::data_dir();
    let config = paths::config_dir();
    let entries = collect(&data, &config, alerts_json(&data)?)?;
    if entries.is_empty() {
        return Err(format!(
            "không có dữ liệu để xuất (thư mục dữ liệu {}, cấu hình {})",
            data.display(),
            config.display()
        ));
    }
    let bytes = tsubak::export(
        APP,
        SCHEMA_VERSION,
        &entries,
        password.as_ref().map(|p| p.as_str()),
        u64::try_from(crate::now()).unwrap_or(0),
    )
    .map_err(|e| format!("export: {}", message(&e)))?;
    // Ghi nguyên tử, 600 ngay từ lúc tạo (bản chép tsubak tạo tệp tạm theo umask).
    paths::write_private_atomic(&o.out, &bytes)
        .map_err(|e| format!("ghi {}: {e}", o.out.display()))?;
    let total: usize = entries.iter().map(|e| e.data.len()).sum();
    if o.json {
        let files: Vec<_> = entries
            .iter()
            .map(|e| serde_json::json!({ "path": e.path, "size": e.data.len() }))
            .collect();
        println!(
            "{:#}",
            serde_json::json!({
                "out": o.out.display().to_string(),
                "encrypted": o.encrypt,
                "bytes": bytes.len(),
                "files": files,
            })
        );
    } else {
        println!(
            "Đã xuất {} tệp ({} byte dữ liệu) ra {} - {}.",
            entries.len(),
            total,
            o.out.display(),
            if o.encrypt {
                "có mã hoá, cần mật khẩu để mở"
            } else {
                "KHÔNG mã hoá, ai có tệp đều đọc được"
            }
        );
        if cfg!(windows) {
            println!(
                "Đây là dữ liệu phía Windows. Cảnh báo của daemon trong WSL: chạy `tsuguard export` bên trong WSL."
            );
        }
    }
    Ok(ExitCode::SUCCESS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mat_khau_bo_mot_dau_xuong_dong() -> Result<(), String> {
        assert_eq!(
            password_from(&b"mat-khau-dai-du\n"[..])?.as_str(),
            "mat-khau-dai-du"
        );
        assert_eq!(
            password_from(&b"mat-khau-dai-du\r\n"[..])?.as_str(),
            "mat-khau-dai-du"
        );
        assert_eq!(
            password_from(&b"  co dau cach  "[..])?.as_str(),
            "  co dau cach  "
        );
        Ok(())
    }

    #[test]
    fn mat_khau_sai_dang_bi_tu_choi() {
        assert!(password_from(&b""[..]).is_err());
        assert!(password_from(&b"\n"[..]).is_err());
        assert!(password_from(&b"mot\nhai\n"[..]).is_err());
        assert!(password_from(&[0xff, 0xfe][..]).is_err());
        assert!(password_from(&vec![b'a'; 5000][..]).is_err());
    }

    #[test]
    fn ban_luu_lich_su_duoc_nhan_dung() {
        assert!(is_history_archive("history.jsonl.pre-rekey-1796199763"));
        assert!(is_history_archive(
            "history.jsonl.pre-rekey-1796199763.label.txt"
        ));
        assert!(is_history_archive("history.jsonl.pre-pn-1796212843"));
        assert!(!is_history_archive("history.jsonl"));
        assert!(!is_history_archive("history.jsonl.pre-"));
        assert!(!is_history_archive("history.key.dpapi"));
        assert!(!is_history_archive("history.anchor.json"));
    }

    #[cfg(unix)]
    fn tam(ten: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("tsuguard-export-{ten}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn inside_tu_choi_duong_dan_ra_ngoai() {
        let root = Path::new("/khong-co/tsumind/tsuguard");
        assert_eq!(inside(root, "config.toml"), Some(root.join("config.toml")));
        assert_eq!(inside(root, "ioc/a.toml"), Some(root.join("ioc/a.toml")));
        for xau in [
            "../x.env",
            "ioc/../../x.env",
            "..",
            "/etc/passwd",
            "",
            ".",
            "./",
        ] {
            assert_eq!(inside(root, xau), None, "{xau}");
        }
    }

    /// `INSTALL_LOCATIONS.md` mục 5: liên kết tượng trưng (tệp hoặc thư mục con) trỏ ra thư mục cha `tsumind/` không lọt vào bản xuất.
    #[cfg(unix)]
    #[test]
    fn collect_khong_theo_lien_ket_ra_ngoai() -> Result<(), String> {
        use std::os::unix::fs::symlink;
        let goc = tam("lk");
        let (data, config) = (
            goc.join("tsumind/tsuguard-data"),
            goc.join("tsumind/tsuguard"),
        );
        let ngoai = goc.join("tsumind");
        let ghi = |p: &Path, b: &[u8]| -> Result<(), String> {
            std::fs::create_dir_all(p.parent().unwrap_or(p)).map_err(|e| e.to_string())?;
            std::fs::write(p, b).map_err(|e| e.to_string())
        };
        ghi(&ngoai.join("may-agent.env"), b"TOKEN=test-token-not-real")?;
        ghi(&ngoai.join("bao-cao/x.md"), b"ngoai")?;
        ghi(&ngoai.join("ioc-ngoai/x.toml"), b"ngoai")?;
        ghi(&data.join("history.jsonl"), b"h")?;
        ghi(&config.join("ioc/that.toml"), b"t")?;
        let lk = |dich: &Path, ten: &Path| symlink(dich, ten).map_err(|e| e.to_string());
        lk(&ngoai.join("may-agent.env"), &data.join("consent.json"))?;
        lk(&ngoai.join("bao-cao"), &data.join("reports"))?;
        lk(&ngoai.join("may-agent.env"), &config.join("config.toml"))?;
        lk(&ngoai.join("ioc-ngoai/x.toml"), &config.join("ioc/lk.toml"))?;
        lk(
            &ngoai.join("may-agent.env"),
            &data.join("history.jsonl.pre-rekey-1"),
        )?;
        let mut ten: Vec<String> = collect(&data, &config, None)?
            .into_iter()
            .map(|e| e.path)
            .collect();
        ten.sort();
        assert_eq!(ten, ["config/ioc/that.toml", "data/history.jsonl"]);
        let _ = std::fs::remove_dir_all(&goc);
        Ok(())
    }

    #[test]
    fn doi_so() {
        let a = |v: &[&str]| parse(&v.iter().map(|s| (*s).to_string()).collect::<Vec<_>>());
        assert!(a(&[]).is_err());
        assert!(a(&["--out"]).is_err());
        assert!(a(&["--out", "x.tsubak", "--la"]).is_err());
        let o = a(&["--out", "x.tsubak", "--no-encrypt", "--json"]).map_err(|e| e.to_string());
        assert!(matches!(
            o,
            Ok(Opts {
                encrypt: false,
                json: true,
                overwrite: false,
                ..
            })
        ));
    }

    #[test]
    fn canh_bao_daemon_ra_json() -> Result<(), String> {
        let store = tsuguard_agent::store::Store::in_memory().map_err(|e| e.to_string())?;
        let alert = tsuguard_agent::alert::Alert {
            key: "k".into(),
            sensor: "S4".into(),
            severity: "cao".into(),
            title: "t".into(),
            body: "b".into(),
            location: "a.env:1".into(),
            path: None,
            rule: Some("github-pat".into()),
        };
        store.record(&alert, 1).map_err(|e| e.to_string())?;
        let v: serde_json::Value =
            serde_json::from_slice(&alerts_from(&store)?).map_err(|e| e.to_string())?;
        assert_eq!(v["v"], 1);
        assert_eq!(v["alerts"][0]["location"], "a.env:1");
        assert_eq!(v["alerts"][0]["rule"], "github-pat");
        Ok(())
    }
}
