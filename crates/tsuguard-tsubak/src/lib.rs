//! Sao lưu `.tsubak` (`LOCAL_SYNC.md` mục 9): dữ liệu định dạng mở (CSV/JSON + tệp gốc) đóng trong MỘT tệp zip do
//! người dùng chọn nơi lưu; mã hoá tuỳ chọn (mặc định BẬT cho dữ liệu D2+) bằng bộ mật mã `TS 01` của tsusync cũ
//! (libsodium secretstream XChaCha20-Poly1305, Argon2id ≥ 64 MiB / 3 lượt, mật khẩu NFKC).
//!
//! Khuôn (ADR-0002):
//!
//! - **Không mã hoá**: zip gồm `tsubak.json` (bản kê) + các tệp dữ liệu ở đúng đường dẫn của chúng - mở được bằng mọi
//!   trình giải nén.
//! - **Có mã hoá**: zip ngoài gồm `tsubak.json` (chỉ phần công khai: định dạng, app, `encrypted`, tham số KDF) +
//!   `payload.ts01` = `TS 01` (loại `file`, không gian tên = app, id `tsubak`) của zip trong (khuôn không mã hoá ở trên).
//!
//! Bản kê ghi SHA-256 + kích thước từng tệp; nhập lại kiểm từng tệp ⇒ khớp từng byte hoặc lỗi rõ ràng.
//! Nhập chống zip bom và đường dẫn thoát thư mục; sai mật khẩu ⇒ [`Error::WrongPassword`], không trả dữ liệu dở.

// Chép nguyên từ tsusync để giữ vector: vài mục (bản ghi `rec`, hằng ngữ cảnh) chỉ dùng trong test vector.
#[allow(dead_code)]
mod crypto;
#[cfg(test)]
mod crypto_vectors;
mod error;
mod zipw;

pub use error::{CancelToken, Error};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::cell::Cell;
use std::collections::BTreeSet;
use std::io::{Cursor, Read, Seek, Write};
use std::rc::Rc;
use zeroize::Zeroizing;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

/// Giá trị trường `format` của bản kê.
pub const FORMAT: &str = "tsubak";
/// Phiên bản khuôn `.tsubak`.
pub const VERSION: u32 = 1;
/// Tên bản kê trong zip.
pub const MANIFEST: &str = "tsubak.json";
/// Tên phần bản mã trong zip ngoài khi có mã hoá.
pub const PAYLOAD: &str = "payload.ts01";
/// Trần số tệp khi nhập (chống zip bom).
pub const MAX_ENTRIES: usize = 100_000;
/// Trần tổng dung lượng sau giải nén (và tổng nguồn khi xuất): 2 GiB.
pub const MAX_TOTAL_BYTES: u64 = 2 * 1024 * 1024 * 1024;
/// Độ dài tối thiểu của mật khẩu sao lưu (ký tự sau NFKC).
pub const MIN_PASSWORD_LENGTH: usize = crypto::MIN_PASSWORD_LENGTH;

/// Loại lỗi `.tsubak` (mang trong [`Error::Backup`]). Mã [`Fault::code`] ỔN ĐỊNH cho ràng buộc (C ABI
/// `tsulink_last_error_detail`, Dart `TsubakException`, .NET) - chỉ THÊM, không đổi mã đã phát hành. Sai/thiếu mật
/// khẩu và mật khẩu quá ngắn là lỗi riêng [`Error::WrongPassword`], [`Error::WeakPassword`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Fault {
    /// Không phải `.tsubak` (không phải zip, thiếu bản kê, `format` khác).
    NotTsubak,
    /// `.tsubak` của phiên bản khuôn khác (app cũ mở tệp của app mới hơn).
    UnsupportedVersion,
    /// Bản sao lưu của ứng dụng khác.
    WrongApp,
    /// Đường dẫn tệp không an toàn (thoát thư mục, tuyệt đối, ký tự điều khiển, tên dành riêng).
    UnsafePath,
    /// Quá trần số tệp hoặc dung lượng (chống zip bom).
    TooLarge,
    /// Tệp hỏng hoặc bị sửa: sai SHA-256/kích thước, thiếu/thừa tệp so với bản kê, bản mã không xác thực được.
    ChecksumMismatch,
    /// Bản kê hỏng hoặc khuôn bên trong không hợp lệ.
    Corrupt,
    /// Hai tệp trùng đường dẫn.
    DuplicatePath,
    /// Đường dẫn lưu/thư mục đích không dùng được (thư mục đích đã có, thiếu tên tệp).
    Destination,
    /// Tệp nguồn bị sửa trong lúc sao lưu (khác giữa lượt băm và lượt ghi, ADR-0006) - sao lưu lại.
    SourceChanged,
}

impl Fault {
    /// Mã ổn định (> 0).
    pub fn code(self) -> i32 {
        match self {
            Fault::NotTsubak => 1,
            Fault::UnsupportedVersion => 2,
            Fault::WrongApp => 3,
            Fault::UnsafePath => 4,
            Fault::TooLarge => 5,
            Fault::ChecksumMismatch => 6,
            Fault::Corrupt => 7,
            Fault::DuplicatePath => 8,
            Fault::Destination => 9,
            Fault::SourceChanged => 10,
        }
    }
}

impl std::fmt::Display for Fault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Fault::NotTsubak => "tệp không phải .tsubak hoặc đã hỏng",
            Fault::UnsupportedVersion => "tệp .tsubak của phiên bản mới hơn - cần cập nhật app",
            Fault::WrongApp => "bản sao lưu của ứng dụng khác",
            Fault::UnsafePath => "đường dẫn tệp không an toàn",
            Fault::TooLarge => "tệp sao lưu quá lớn hoặc quá nhiều tệp",
            Fault::ChecksumMismatch => "tệp bị hỏng hoặc bị sửa",
            Fault::Corrupt => "bản kê hỏng",
            Fault::DuplicatePath => "tệp trùng tên",
            Fault::Destination => "nơi lưu không dùng được",
            Fault::SourceChanged => "tệp nguồn bị sửa trong lúc sao lưu",
        })
    }
}

/// Một tệp trong bản sao lưu.
#[derive(Clone, PartialEq, Eq)]
pub struct Entry {
    /// Đường dẫn tương đối, phân cách `/` (vd `data/thu-chi.csv`, `files/hoa-don/1.jpg`).
    pub path: String,
    /// Nội dung.
    pub data: Vec<u8>,
}

impl std::fmt::Debug for Entry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Không in nội dung người dùng.
        f.debug_struct("Entry")
            .field("path", &self.path)
            .field("len", &self.data.len())
            .finish()
    }
}

/// Mô tả một tệp trong bản kê.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntryInfo {
    /// Đường dẫn.
    pub path: String,
    /// Kích thước (byte).
    pub size: u64,
    /// SHA-256 hex chữ thường.
    pub sha256: String,
}

/// Bản kê đầy đủ (trong zip không mã hoá, hoặc trong zip bên trong bản mã).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    /// Luôn [`FORMAT`].
    pub format: String,
    /// Luôn [`VERSION`].
    pub v: u32,
    /// Mã sản phẩm.
    pub app: String,
    /// Phiên bản lược đồ dữ liệu của app (L5: khác ⇒ app quyết chuyển đổi hay từ chối).
    pub schema_version: u32,
    /// Thời điểm tạo (giây Unix).
    pub created_at: u64,
    /// `false` ở bản kê trong; [`write_file`] trả `true` khi tệp vừa ghi có mã hoá.
    pub encrypted: bool,
    /// Danh sách tệp.
    pub entries: Vec<EntryInfo>,
}

/// Bản kê công khai của zip ngoài khi có mã hoá (không lộ tên/số tệp).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct OuterManifest {
    format: String,
    v: u32,
    app: String,
    encrypted: bool,
    kdf: serde_json::Value,
}

/// Thông tin đọc được TRƯỚC khi hỏi mật khẩu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Info {
    /// Mã sản phẩm đã tạo bản sao lưu.
    pub app: String,
    /// Có cần mật khẩu không.
    pub encrypted: bool,
    /// Phiên bản lược đồ - chỉ đọc được khi KHÔNG mã hoá (bản mã giấu bản kê trong), `None` khi có mã hoá.
    pub schema_version: Option<u32>,
}

/// Bản sao lưu đã mở.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Backup {
    /// Bản kê.
    pub manifest: Manifest,
    /// Các tệp (đã kiểm SHA-256 + kích thước).
    pub entries: Vec<Entry>,
}

/// Kích thước khối đọc/ghi theo luồng (bằng khối `TS 01`): bộ nhớ đỉnh không tỉ lệ kích thước tệp (ADR-0006).
pub(crate) const CHUNK: usize = 64 * 1024;
/// Trần bản kê `tsubak.json` khi nhập.
pub const MAX_MANIFEST_BYTES: u64 = 128 * 1024 * 1024;
/// Trần `payload.ts01` (bản mã của tối đa [`MAX_TOTAL_BYTES`] bản rõ + tiêu đề zip + đệm).
const MAX_PAYLOAD_BYTES: u64 = MAX_TOTAL_BYTES + 512 * 1024 * 1024;
/// Trần phần sau mục cuối của zip trong (thư mục trung tâm) - đọc hết để tới khối `TAG_FINAL`.
const MAX_TRAILER_BYTES: u64 = 128 * 1024 * 1024;

/// Tiến độ một thao tác `.tsubak`: `done` / `total` byte (ADR-0006 mục 7). `total` có thể là ước lượng; `done` không
/// vượt `total`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    /// Đã xử lý.
    pub done: u64,
    /// Tổng.
    pub total: u64,
}

/// Điều khiển thao tác dài: thẻ huỷ + hàm nhận tiến độ (gọi trên luồng đang chạy thao tác, tối đa ~1000 lần).
#[derive(Default)]
pub struct Control<'a> {
    /// Huỷ ⇒ thao tác trả [`Error::Cancelled`] ở khối kế (≤ 64 KiB), không để lại tệp/thư mục dở. Argon2id (vài
    /// giây) không ngắt giữa chừng được.
    pub cancel: Option<CancelToken>,
    /// Nhận tiến độ.
    pub progress: Option<Box<dyn FnMut(Progress) + 'a>>,
}

impl std::fmt::Debug for Control<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Control")
            .field("cancel", &self.cancel)
            .field("progress", &self.progress.is_some())
            .finish()
    }
}

/// Bộ đếm tiến độ nội bộ.
struct Ctl<'c, 'a> {
    c: &'c mut Control<'a>,
    done: u64,
    total: u64,
    last: Option<u64>,
}

impl<'c, 'a> Ctl<'c, 'a> {
    fn new(c: &'c mut Control<'a>, total: u64) -> Self {
        Self {
            c,
            done: 0,
            total,
            last: None,
        }
    }

    fn check(&self) -> Result<(), Error> {
        match &self.c.cancel {
            Some(t) if t.is_cancelled() => Err(Error::Cancelled),
            _ => Ok(()),
        }
    }

    fn report(&mut self, force: bool) {
        let done = self.done.min(self.total);
        let mille = done
            .saturating_mul(1000)
            .checked_div(self.total)
            .unwrap_or(1000);
        if force || self.last != Some(mille) {
            self.last = Some(mille);
            if let Some(p) = self.c.progress.as_mut() {
                p(Progress {
                    done,
                    total: self.total,
                });
            }
        }
    }

    /// Đặt mốc đã xử lý, báo tiến độ (thưa), kiểm huỷ.
    fn at(&mut self, done: u64) -> Result<(), Error> {
        self.done = self.done.max(done);
        self.report(false);
        self.check()
    }

    fn add(&mut self, n: u64) -> Result<(), Error> {
        self.at(self.done + n)
    }

    fn end(&mut self) {
        self.done = self.total;
        self.report(true);
    }
}

fn bad(f: Fault) -> Error {
    Error::Backup(f)
}

fn hex(digest: &[u8]) -> String {
    use std::fmt::Write as _;
    digest.iter().fold(String::with_capacity(64), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

/// Đường dẫn an toàn: tương đối, `/`, không `..`/`.`/rỗng, không `\`, không ký tự điều khiển, không trùng tên
/// dành riêng, ≤ 512 byte.
fn valid_path(p: &str) -> bool {
    !p.is_empty()
        && p.len() <= 512
        && p != MANIFEST
        && p != PAYLOAD
        && !p.starts_with('/')
        && !p.contains('\\')
        && !p.chars().any(char::is_control)
        && !(p.len() >= 2 && p.as_bytes()[1] == b':')
        && p.split('/').all(|s| !s.is_empty() && s != "." && s != "..")
}

fn valid_app(app: &str) -> bool {
    (1..=64).contains(&app.len())
        && app
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn io_err(e: std::io::Error) -> Error {
    Error::Io(e.kind())
}

fn opts() -> SimpleFileOptions {
    SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .unix_permissions(0o600)
        .last_modified_time(zip::DateTime::default())
}

fn payload_ctx(app: &str) -> crypto::CipherContext {
    crypto::CipherContext::new(app, crypto::Kind::File, "tsubak")
}

fn map_crypto(e: crypto::Error) -> Error {
    match e {
        crypto::Error::WeakPassword => Error::WeakPassword,
        crypto::Error::WrongPassword => Error::WrongPassword,
        crypto::Error::Crypto(_) => bad(Fault::ChecksumMismatch),
    }
}

// ---------------------------------------------------------------- ghi (hai lượt, ADR-0006 mục 2-4)

/// Nguồn một tệp khi ghi.
#[derive(Clone, Copy)]
enum Src<'a> {
    Mem(&'a [u8]),
    File(&'a std::path::Path),
}

impl Src<'_> {
    fn hint_len(&self) -> u64 {
        match self {
            Src::Mem(b) => b.len() as u64,
            Src::File(p) => std::fs::metadata(p).map_or(0, |m| m.len()),
        }
    }

    /// Nạp từng khối [`CHUNK`] cố định (cả hai lượt nạp y hệt ⇒ deflate tất định). Quá `cap` byte ⇒ `over`.
    fn each(
        &self,
        buf: &mut [u8],
        cap: u64,
        over: Fault,
        mut f: impl FnMut(&[u8]) -> Result<(), Error>,
    ) -> Result<(), Error> {
        match self {
            Src::Mem(b) => {
                if b.len() as u64 > cap {
                    return Err(bad(over));
                }
                b.chunks(CHUNK).try_for_each(f)
            }
            Src::File(p) => {
                let mut file = std::fs::File::open(p).map_err(io_err)?;
                let mut seen = 0u64;
                loop {
                    let n = crypto::read_full(&mut file, buf).map_err(io_err)?;
                    if n == 0 {
                        return Ok(());
                    }
                    seen += n as u64;
                    if seen > cap {
                        return Err(bad(over));
                    }
                    f(&buf[..n])?;
                    if n < CHUNK {
                        return Ok(());
                    }
                }
            }
        }
    }
}

/// Một tệp đã băm ở lượt 1.
struct Item<'a> {
    src: Src<'a>,
    meta: zipw::Meta,
}

/// Ghi zip không mã hoá (bản kê + các tệp) vào `w` - lượt 2: tính lại SHA-256/CRC/kích thước, khác lượt 1 ⇒
/// [`Fault::SourceChanged`].
fn write_plain<W: Write>(
    w: W,
    manifest: &Manifest,
    items: &[Item<'_>],
    ctl: &mut Ctl<'_, '_>,
) -> Result<W, Error> {
    let m = serde_json::to_vec_pretty(manifest).map_err(|_| bad(Fault::Corrupt))?;
    let mut z = zipw::ZipOut::new(w);
    z.add_bytes(MANIFEST, &m).map_err(io_err)?;
    let mut buf = Zeroizing::new(vec![0u8; CHUNK]);
    for (info, it) in manifest.entries.iter().zip(items) {
        let mut f = z.start_file(&info.path, it.meta).map_err(io_err)?;
        let mut sha = Sha256::new();
        let mut crc = crc32fast::Hasher::new();
        let mut size = 0u64;
        it.src
            .each(&mut buf, info.size, Fault::SourceChanged, |c| {
                sha.update(c);
                crc.update(c);
                size += c.len() as u64;
                f.write_all(c).map_err(io_err)?;
                ctl.add(c.len() as u64)
            })?;
        zipw::end_file(f).map_err(|e| match e.kind() {
            std::io::ErrorKind::InvalidData => bad(Fault::SourceChanged),
            k => Error::Io(k),
        })?;
        if size != info.size || crc.finalize() != it.meta.crc || hex(&sha.finalize()) != info.sha256
        {
            return Err(bad(Fault::SourceChanged));
        }
    }
    z.finish().map_err(io_err)
}

/// Xuất `.tsubak` vào `out` (có `Seek` cho zip ngoài khi mã hoá). Trả `out` + bản kê (`encrypted` theo tệp vừa ghi).
#[allow(clippy::too_many_arguments)]
fn export_to<F: Write + Seek>(
    out: F,
    app: &str,
    schema_version: u32,
    sources: &[(&str, Src<'_>)],
    password: Option<&str>,
    now: u64,
    cost: crypto::KdfCost,
    ctl: &mut Control<'_>,
) -> Result<(F, Manifest), Error> {
    if !valid_app(app) {
        return Err(Error::Malformed("app"));
    }
    if sources.len() > MAX_ENTRIES {
        return Err(bad(Fault::TooLarge));
    }
    let mut seen = BTreeSet::new();
    for (path, _) in sources {
        if !valid_path(path) {
            return Err(bad(Fault::UnsafePath));
        }
        if !seen.insert(*path) {
            return Err(bad(Fault::DuplicatePath));
        }
    }
    let hint: u64 = sources.iter().map(|(_, s)| s.hint_len()).sum();
    let mut ctl = Ctl::new(ctl, hint.saturating_mul(2));
    ctl.check()?;

    // Lượt 1: SHA-256 + CRC + kích thước + kích thước nén từng tệp.
    let mut total = 0u64;
    let mut infos = Vec::with_capacity(sources.len());
    let mut items = Vec::with_capacity(sources.len());
    let mut h = zipw::Hasher::new();
    let mut buf = Zeroizing::new(vec![0u8; CHUNK]);
    for (path, src) in sources {
        let mut sha = Sha256::new();
        src.each(&mut buf, MAX_TOTAL_BYTES - total, Fault::TooLarge, |c| {
            sha.update(c);
            h.update(c).map_err(io_err)?;
            ctl.add(c.len() as u64)
        })?;
        let meta = h.take().map_err(io_err)?;
        total += meta.size;
        infos.push(EntryInfo {
            path: (*path).to_owned(),
            size: meta.size,
            sha256: hex(&sha.finalize()),
        });
        items.push(Item { src: *src, meta });
    }
    // Tổng thật (tệp có thể đổi cỡ so với lúc ước lượng).
    ctl.total = ctl.done + total;
    let manifest = Manifest {
        format: FORMAT.into(),
        v: VERSION,
        app: app.into(),
        schema_version,
        created_at: now,
        encrypted: false,
        entries: infos,
    };

    let Some(pw) = password else {
        let w = write_plain(std::io::BufWriter::new(out), &manifest, &items, &mut ctl)?;
        let out = w.into_inner().map_err(|e| io_err(e.into_error()))?;
        ctl.end();
        return Ok((out, manifest));
    };
    let keys = crypto::create_keys(pw, Some(cost)).map_err(map_crypto)?;
    ctl.check()?;
    let outer = OuterManifest {
        format: FORMAT.into(),
        v: VERSION,
        app: app.into(),
        encrypted: true,
        kdf: keys.params.to_json(),
    };
    let m = serde_json::to_vec_pretty(&outer).map_err(|_| bad(Fault::Corrupt))?;
    let zip_io = |e: zip::result::ZipError| match e {
        zip::result::ZipError::Io(e) => io_err(e),
        _ => bad(Fault::Corrupt),
    };
    let mut zw = ZipWriter::new(out);
    zw.start_file(MANIFEST, opts()).map_err(zip_io)?;
    zw.write_all(&m).map_err(io_err)?;
    // Bản mã không nén được ⇒ Stored (ADR-0006 mục 4).
    zw.start_file(
        PAYLOAD,
        opts().compression_method(CompressionMethod::Stored),
    )
    .map_err(zip_io)?;
    {
        let enc = crypto::StreamEncryptor::new(
            std::io::BufWriter::with_capacity(CHUNK + 64, &mut zw),
            &keys.data_key,
            &payload_ctx(app),
        )
        .map_err(map_crypto)?;
        let enc = write_plain(enc, &manifest, &items, &mut ctl)?;
        enc.finish()
            .and_then(|w| w.into_inner().map_err(std::io::IntoInnerError::into_error))
            .map_err(io_err)?;
    }
    let out = zw.finish().map_err(zip_io)?;
    ctl.end();
    Ok((
        out,
        Manifest {
            encrypted: true,
            ..manifest
        },
    ))
}

/// Tạo `.tsubak` trong bộ nhớ. `password` = `None` ⇒ không mã hoá (chỉ dùng khi người dùng chủ động tắt, hoặc dữ
/// liệu D1). Tệp lớn ⇒ [`write_file_with`] (theo luồng).
pub fn export(
    app: &str,
    schema_version: u32,
    entries: &[Entry],
    password: Option<&str>,
    now: u64,
) -> Result<Vec<u8>, Error> {
    export_with_cost(
        app,
        schema_version,
        entries,
        password,
        now,
        crypto::KDF_DEFAULT,
    )
}

fn export_with_cost(
    app: &str,
    schema_version: u32,
    entries: &[Entry],
    password: Option<&str>,
    now: u64,
    cost: crypto::KdfCost,
) -> Result<Vec<u8>, Error> {
    let sources: Vec<_> = entries
        .iter()
        .map(|e| (e.path.as_str(), Src::Mem(&e.data)))
        .collect();
    let (out, _) = export_to(
        Cursor::new(Vec::new()),
        app,
        schema_version,
        &sources,
        password,
        now,
        cost,
        &mut Control::default(),
    )?;
    Ok(out.into_inner())
}

/// Tệp/thư mục tạm cạnh `path` (cùng thư mục ⇒ đổi tên nguyên tử được).
fn temp_beside(path: &std::path::Path) -> Result<std::path::PathBuf, Error> {
    let dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(std::path::Path::new("."));
    let name = path
        .file_name()
        .ok_or(bad(Fault::Destination))?
        .to_string_lossy();
    let mut rnd = [0u8; 8];
    getrandom::fill(&mut rnd).map_err(|_| Error::Rng)?;
    Ok(dir.join(format!(".{name}.{:016x}.tmp", u64::from_le_bytes(rnd))))
}

/// Ghi `out` qua tệp tạm cùng thư mục: `fill` ghi nội dung, rồi `fsync` + đổi tên nguyên tử; lỗi/huỷ ⇒ xoá tệp tạm.
fn atomic_file<T>(
    out: &std::path::Path,
    fill: impl FnOnce(std::fs::File) -> Result<(std::fs::File, T), Error>,
) -> Result<T, Error> {
    let tmp = temp_beside(out)?;
    let res = (|| {
        let f = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)
            .map_err(io_err)?;
        let (f, t) = fill(f)?;
        f.sync_all().map_err(io_err)?;
        drop(f);
        std::fs::rename(&tmp, out).map_err(io_err)?;
        Ok(t)
    })();
    if res.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    res
}

/// Ghi tệp an toàn: ghi ra tệp tạm cùng thư mục, `fsync`, rồi đổi tên nguyên tử (`LOCAL_SYNC.md` mục 4).
pub fn write_atomic(path: &std::path::Path, bytes: &[u8]) -> Result<(), Error> {
    atomic_file(path, |mut f| {
        f.write_all(bytes).map_err(io_err)?;
        Ok((f, ()))
    })
}

/// Nguồn nội dung một tệp khi ghi `.tsubak` từ ràng buộc.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// Nội dung có sẵn trong bộ nhớ.
    Bytes(Vec<u8>),
    /// Đọc từ tệp trên đĩa theo luồng (app không phải nạp tệp lớn - ảnh/PDF - vào bộ nhớ Dart/.NET).
    File(std::path::PathBuf),
}

/// Tạo `.tsubak` rồi ghi nguyên tử ra `out`; trả bản kê (đường dẫn, kích thước, SHA-256 từng tệp).
pub fn write_file(
    out: &std::path::Path,
    app: &str,
    schema_version: u32,
    sources: Vec<(String, Source)>,
    password: Option<&str>,
    now: u64,
) -> Result<Manifest, Error> {
    write_file_with(
        out,
        app,
        schema_version,
        &sources,
        password,
        now,
        &mut Control::default(),
    )
}

/// [`write_file`] có tiến độ + huỷ. Đọc nguồn theo luồng hai lượt (ADR-0006): bộ nhớ không tỉ lệ kích thước tệp;
/// tệp nguồn bị sửa trong lúc ghi ⇒ [`Fault::SourceChanged`]; lỗi/huỷ ⇒ không để lại tệp dở.
pub fn write_file_with(
    out: &std::path::Path,
    app: &str,
    schema_version: u32,
    sources: &[(String, Source)],
    password: Option<&str>,
    now: u64,
    ctl: &mut Control<'_>,
) -> Result<Manifest, Error> {
    write_file_cost(
        out,
        app,
        schema_version,
        sources,
        password,
        now,
        crypto::KDF_DEFAULT,
        ctl,
    )
}

#[allow(clippy::too_many_arguments)]
fn write_file_cost(
    out: &std::path::Path,
    app: &str,
    schema_version: u32,
    sources: &[(String, Source)],
    password: Option<&str>,
    now: u64,
    cost: crypto::KdfCost,
    ctl: &mut Control<'_>,
) -> Result<Manifest, Error> {
    let srcs: Vec<_> = sources
        .iter()
        .map(|(p, s)| {
            (
                p.as_str(),
                match s {
                    Source::Bytes(b) => Src::Mem(b),
                    Source::File(f) => Src::File(f),
                },
            )
        })
        .collect();
    atomic_file(out, |f| {
        export_to(f, app, schema_version, &srcs, password, now, cost, ctl)
    })
}

// ---------------------------------------------------------------- đọc (ADR-0006 mục 5-6)

/// Vì sao một lần đọc hỏng - đặt bởi lớp bọc nguồn để phân biệt lỗi đĩa/vượt trần với nội dung hỏng.
#[derive(Clone, Copy)]
enum Why {
    Disk(std::io::ErrorKind),
    TooLarge,
}

type Flag = Rc<Cell<Option<Why>>>;

/// Bọc nguồn `.tsubak`: ghi vị trí xa nhất đã đọc (tiến độ) và lỗi đĩa.
struct Track<R> {
    r: R,
    pos: u64,
    seen: Rc<Cell<u64>>,
    why: Flag,
}

impl<R: Read> Read for Track<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.r.read(buf).inspect_err(|e| {
            if e.kind() != std::io::ErrorKind::Interrupted {
                self.why.set(Some(Why::Disk(e.kind())));
            }
        })?;
        self.pos += n as u64;
        self.seen.set(self.seen.get().max(self.pos));
        Ok(n)
    }
}

impl<R: Seek> Seek for Track<R> {
    fn seek(&mut self, to: std::io::SeekFrom) -> std::io::Result<u64> {
        self.pos = self
            .r
            .seek(to)
            .inspect_err(|e| self.why.set(Some(Why::Disk(e.kind()))))?;
        Ok(self.pos)
    }
}

/// Đọc tối đa `left` byte; vượt ⇒ lỗi + cờ [`Why::TooLarge`] (không tin kích thước khai trong zip).
struct Limit<R> {
    r: R,
    left: u64,
    why: Flag,
}

impl<R: Read> Read for Limit<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let want = buf
            .len()
            .min(usize::try_from(self.left.saturating_add(1)).unwrap_or(usize::MAX));
        let n = self.r.read(&mut buf[..want])?;
        if n as u64 > self.left {
            self.why.set(Some(Why::TooLarge));
            return Err(std::io::Error::new(
                std::io::ErrorKind::FileTooLarge,
                "vượt trần",
            ));
        }
        self.left -= n as u64;
        Ok(n)
    }
}

/// Lỗi đọc: lỗi đĩa/vượt trần theo cờ, còn lại là `otherwise` (nội dung hỏng).
fn read_fail(why: &Flag, otherwise: Fault) -> Error {
    match why.get() {
        Some(Why::Disk(k)) => Error::Io(k),
        Some(Why::TooLarge) => bad(Fault::TooLarge),
        None => bad(otherwise),
    }
}

/// Nơi nhận các tệp đọc ra (bộ nhớ hoặc thư mục tạm). Lỗi của nơi nhận là lỗi đĩa.
trait Sink {
    fn begin(&mut self, path: &str) -> std::io::Result<()>;
    fn data(&mut self, b: &[u8]) -> std::io::Result<()>;
    fn end(&mut self) -> std::io::Result<()>;
}

#[derive(Default)]
struct MemSink(Vec<(String, Vec<u8>)>);

impl Sink for MemSink {
    fn begin(&mut self, path: &str) -> std::io::Result<()> {
        self.0.push((path.to_owned(), Vec::new()));
        Ok(())
    }
    fn data(&mut self, b: &[u8]) -> std::io::Result<()> {
        if let Some(e) = self.0.last_mut() {
            e.1.extend_from_slice(b);
        }
        Ok(())
    }
    fn end(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Bung vào thư mục tạm (đường dẫn đã qua [`valid_path`]).
struct DirSink {
    root: std::path::PathBuf,
    cur: Option<std::io::BufWriter<std::fs::File>>,
}

impl Sink for DirSink {
    fn begin(&mut self, path: &str) -> std::io::Result<()> {
        let p = path
            .split('/')
            .fold(self.root.clone(), |acc, s| acc.join(s));
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d)?;
        }
        let f = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&p)?;
        self.cur = Some(std::io::BufWriter::with_capacity(CHUNK, f));
        Ok(())
    }
    fn data(&mut self, b: &[u8]) -> std::io::Result<()> {
        match self.cur.as_mut() {
            Some(w) => w.write_all(b),
            None => Ok(()),
        }
    }
    fn end(&mut self) -> std::io::Result<()> {
        if let Some(w) = self.cur.take() {
            w.into_inner()
                .map_err(std::io::IntoInnerError::into_error)?
                .sync_all()?;
        }
        Ok(())
    }
}

/// Kiểm tên một mục zip; trả `false` nếu là thư mục (bỏ qua).
fn check_name(
    name: &str,
    enclosed: bool,
    is_dir: bool,
    seen: &mut BTreeSet<String>,
) -> Result<bool, Error> {
    if is_dir {
        return Ok(false);
    }
    if !enclosed || (name != MANIFEST && name != PAYLOAD && !valid_path(name)) {
        return Err(bad(Fault::UnsafePath));
    }
    if !seen.insert(name.to_owned()) {
        return Err(bad(Fault::DuplicatePath));
    }
    Ok(true)
}

/// Chép một mục ra `sink` theo khối, cộng vào `total` (trần [`MAX_TOTAL_BYTES`]); trả (kích thước, SHA-256).
fn copy_entry(
    buf: &mut [u8],
    r: &mut dyn Read,
    sink: &mut dyn Sink,
    total: &mut u64,
    tick: &mut dyn FnMut() -> Result<(), Error>,
    rd: &dyn Fn() -> Error,
) -> Result<(u64, String), Error> {
    let mut sha = Sha256::new();
    let mut size = 0u64;
    loop {
        let n = match r.read(buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => return Err(rd()),
        };
        size += n as u64;
        *total += n as u64;
        if *total > MAX_TOTAL_BYTES {
            return Err(bad(Fault::TooLarge));
        }
        sha.update(&buf[..n]);
        sink.data(&buf[..n]).map_err(io_err)?;
        tick()?;
    }
    Ok((size, hex(&sha.finalize())))
}

fn read_manifest_bytes(
    r: &mut dyn Read,
    total: &mut u64,
    rd: &dyn Fn() -> Error,
) -> Result<Vec<u8>, Error> {
    let mut m = Vec::new();
    r.take(MAX_MANIFEST_BYTES + 1)
        .read_to_end(&mut m)
        .map_err(|_| rd())?;
    if m.len() as u64 > MAX_MANIFEST_BYTES {
        return Err(bad(Fault::TooLarge));
    }
    *total += m.len() as u64;
    if *total > MAX_TOTAL_BYTES {
        return Err(bad(Fault::TooLarge));
    }
    Ok(m)
}

/// Bản kê công khai (zip ngoài) sau kiểm `format`/`v`.
fn parse_outer(m: &[u8]) -> Result<serde_json::Value, Error> {
    let v: serde_json::Value = serde_json::from_slice(m).map_err(|_| bad(Fault::Corrupt))?;
    if v["format"] != FORMAT {
        return Err(bad(Fault::NotTsubak));
    }
    if v["v"] != VERSION {
        return Err(bad(Fault::UnsupportedVersion));
    }
    Ok(v)
}

/// Bản kê trong (không mã hoá) của đúng `app`.
fn parse_inner(v: serde_json::Value, app: &str) -> Result<Manifest, Error> {
    if v["encrypted"] == true {
        return Err(bad(Fault::Corrupt));
    }
    let manifest: Manifest = serde_json::from_value(v).map_err(|_| bad(Fault::Corrupt))?;
    if manifest.app != app || manifest.encrypted {
        return Err(bad(Fault::Corrupt));
    }
    Ok(manifest)
}

/// Đối chiếu các tệp đọc được với bản kê: đủ, không thừa, đúng kích thước + SHA-256.
fn verify(manifest: &Manifest, got: Vec<(String, u64, String)>) -> Result<(), Error> {
    if got.len() != manifest.entries.len() {
        return Err(bad(Fault::ChecksumMismatch));
    }
    let mut got: std::collections::HashMap<String, (u64, String)> =
        got.into_iter().map(|(p, s, h)| (p, (s, h))).collect();
    for info in &manifest.entries {
        match got.remove(&info.path) {
            Some((size, sha)) if size == info.size && sha == info.sha256 => {}
            _ => return Err(bad(Fault::ChecksumMismatch)),
        }
    }
    Ok(())
}

/// Nguồn tuần tự của zip trong: bộ giải mã (biết lỗi mật mã + đã tới `TAG_FINAL` chưa) hoặc byte thô (fuzz).
trait Seq: Read {
    fn crypto_failed(&self) -> bool {
        false
    }
    fn finished(&self) -> bool {
        true
    }
}

impl<R: Read> Seq for crypto::StreamDecryptor<R> {
    fn crypto_failed(&self) -> bool {
        self.failed()
    }
    fn finished(&self) -> bool {
        crypto::StreamDecryptor::finished(self)
    }
}

impl Seq for &[u8] {}

/// Đọc tuần tự zip trong (khuôn không mã hoá) theo tiêu đề cục bộ - không cần `Seek` (ADR-0006 mục 5).
fn read_sequential<S: Seq>(
    s: &mut S,
    app: &str,
    sink: &mut dyn Sink,
    tick: &mut dyn FnMut() -> Result<(), Error>,
    why: &Flag,
) -> Result<Manifest, Error> {
    let mut seen = BTreeSet::new();
    let mut total = 0u64;
    let mut count = 0usize;
    let mut manifest = None;
    let mut got = Vec::new();
    let mut buf = Zeroizing::new(vec![0u8; CHUNK]);
    loop {
        tick()?;
        // Lỗi nằm trong bản mã ⇒ ChecksumMismatch; trong khuôn zip đã xác thực ⇒ Corrupt.
        let file = zip::read::read_zipfile_from_stream(s);
        let mut f = match file {
            Ok(Some(f)) => f,
            Ok(None) => break,
            Err(_) => return Err(read_fail(why, Fault::Corrupt)),
        };
        count += 1;
        if count > MAX_ENTRIES + 1 {
            return Err(bad(Fault::TooLarge));
        }
        let name = f.name().map_err(|_| bad(Fault::Corrupt))?.into_owned();
        if !check_name(&name, f.enclosed_name().is_some(), f.is_dir(), &mut seen)? {
            continue;
        }
        let rd = || read_fail(why, Fault::Corrupt);
        if name == MANIFEST {
            manifest = Some(read_manifest_bytes(&mut f, &mut total, &rd)?);
        } else {
            sink.begin(&name).map_err(io_err)?;
            let (size, sha) = copy_entry(&mut buf, &mut f, sink, &mut total, tick, &rd)?;
            sink.end().map_err(io_err)?;
            got.push((name, size, sha));
        }
    }
    // Đọc nốt thư mục trung tâm tới khối TAG_FINAL (chống cắt cụt).
    let rest = std::io::copy(
        &mut (&mut *s).take(MAX_TRAILER_BYTES + 1),
        &mut std::io::sink(),
    )
    .map_err(|_| read_fail(why, Fault::Corrupt))?;
    if rest > MAX_TRAILER_BYTES {
        return Err(bad(Fault::TooLarge));
    }
    if !s.finished() {
        return Err(bad(Fault::ChecksumMismatch));
    }
    let v = parse_outer(&manifest.ok_or(bad(Fault::NotTsubak))?)?;
    let manifest = parse_inner(v, app)?;
    if got.iter().any(|(n, _, _)| n == PAYLOAD) {
        return Err(bad(Fault::ChecksumMismatch));
    }
    verify(&manifest, got)?;
    Ok(manifest)
}

/// Mở `.tsubak` từ nguồn có `Seek`, đổ các tệp vào `sink`. Chỉ trả `Ok` khi mọi kiểm tra (bản mã trọn vẹn, SHA-256,
/// kích thước, bản kê) đạt - dữ liệu trong `sink` trước đó CHƯA đáng tin.
fn open_with<R: Read + Seek>(
    r: R,
    app: &str,
    password: Option<&str>,
    sink: &mut dyn Sink,
    ctl: &mut Control<'_>,
) -> Result<Manifest, Error> {
    let why: Flag = Rc::default();
    let seen = Rc::new(Cell::new(0u64));
    let mut track = Track {
        r,
        pos: 0,
        seen: seen.clone(),
        why: why.clone(),
    };
    let len = track.seek(std::io::SeekFrom::End(0)).map_err(io_err)?;
    track.seek(std::io::SeekFrom::Start(0)).map_err(io_err)?;
    let mut ctl = Ctl::new(ctl, len);
    ctl.check()?;
    let (mut z, v, names) = open_outer(track, &why)?;
    if v["app"] != app {
        return Err(bad(Fault::WrongApp));
    }
    let mut tick = || ctl.at(seen.get());
    let manifest = if v["encrypted"] == true {
        let outer: OuterManifest = serde_json::from_value(v).map_err(|_| bad(Fault::Corrupt))?;
        if names.iter().any(|(n, _)| n != MANIFEST && n != PAYLOAD) {
            return Err(bad(Fault::Corrupt));
        }
        let Some(&(_, idx)) = names.iter().find(|(n, _)| n == PAYLOAD) else {
            return Err(bad(Fault::Corrupt));
        };
        let pw = password.ok_or(Error::WrongPassword)?;
        tick()?;
        let keys = crypto::unlock_keys(pw, &outer.kdf).map_err(map_crypto)?;
        tick()?;
        let p = z
            .by_index(idx)
            .map_err(|_| read_fail(&why, Fault::NotTsubak))?;
        let limited = Limit {
            r: p,
            left: MAX_PAYLOAD_BYTES,
            why: why.clone(),
        };
        let mut dec = match crypto::StreamDecryptor::new(limited, &keys.data_key, &payload_ctx(app))
        {
            Ok(Ok(d)) => d,
            Ok(Err(e)) => return Err(map_crypto(e)),
            Err(_) => return Err(read_fail(&why, Fault::ChecksumMismatch)),
        };
        let res = read_sequential(&mut dec, app, sink, &mut tick, &why);
        if dec.crypto_failed() {
            return Err(bad(Fault::ChecksumMismatch));
        }
        res?
    } else {
        if names.iter().any(|(n, _)| n == PAYLOAD) {
            return Err(bad(Fault::ChecksumMismatch));
        }
        let manifest = parse_inner(v, app)?;
        let files: Vec<_> = names.iter().filter(|(n, _)| n != MANIFEST).collect();
        if files.len() != manifest.entries.len() {
            return Err(bad(Fault::ChecksumMismatch));
        }
        let mut total = 0u64;
        let mut got = Vec::with_capacity(files.len());
        let mut buf = Zeroizing::new(vec![0u8; CHUNK]);
        for (name, idx) in files {
            let mut f = z
                .by_index(*idx)
                .map_err(|_| read_fail(&why, Fault::Corrupt))?;
            sink.begin(name).map_err(io_err)?;
            // Zip nằm trên đĩa: lỗi đọc là lỗi đĩa (theo cờ) hoặc nội dung hỏng (deflate/CRC sai).
            let rd = || read_fail(&why, Fault::Corrupt);
            let (size, sha) = copy_entry(&mut buf, &mut f, sink, &mut total, &mut tick, &rd)?;
            sink.end().map_err(io_err)?;
            got.push((name.clone(), size, sha));
        }
        verify(&manifest, got)?;
        manifest
    };
    ctl.end();
    Ok(manifest)
}

/// Các mục (tên, chỉ số) của zip ngoài (đã kiểm tên/trùng/số lượng) + bản kê công khai.
type Outer<R> = (ZipArchive<R>, serde_json::Value, Vec<(String, usize)>);

fn open_outer<R: Read + Seek>(r: R, why: &Flag) -> Result<Outer<R>, Error> {
    let mut z = ZipArchive::new(r).map_err(|_| read_fail(why, Fault::NotTsubak))?;
    if z.len() > MAX_ENTRIES + 1 {
        return Err(bad(Fault::TooLarge));
    }
    let mut seen = BTreeSet::new();
    let mut names = Vec::with_capacity(z.len());
    for i in 0..z.len() {
        let f = z
            .by_index_raw(i)
            .map_err(|_| read_fail(why, Fault::NotTsubak))?;
        let name = f.name().map_err(|_| bad(Fault::NotTsubak))?.into_owned();
        if check_name(&name, f.enclosed_name().is_some(), f.is_dir(), &mut seen)? {
            names.push((name, i));
        }
    }
    let Some(&(_, mi)) = names.iter().find(|(n, _)| n == MANIFEST) else {
        return Err(bad(Fault::NotTsubak));
    };
    let mut total = 0u64;
    let m = {
        let mut f = z
            .by_index(mi)
            .map_err(|_| read_fail(why, Fault::NotTsubak))?;
        read_manifest_bytes(&mut f, &mut total, &|| read_fail(why, Fault::Corrupt))?
    };
    let v = parse_outer(&m)?;
    Ok((z, v, names))
}

fn info_of(v: &serde_json::Value) -> Info {
    let encrypted = v["encrypted"] == true;
    Info {
        app: v["app"].as_str().unwrap_or_default().to_owned(),
        encrypted,
        schema_version: if encrypted {
            None
        } else {
            v["schema_version"]
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
        },
    }
}

/// Đọc phần công khai (app, có mã hoá không) để biết có cần hỏi mật khẩu.
pub fn inspect(bytes: &[u8]) -> Result<Info, Error> {
    let (_, v, _) = open_outer(Cursor::new(bytes), &Rc::default())?;
    Ok(info_of(&v))
}

/// [`inspect`] một tệp trên đĩa - chỉ đọc thư mục trung tâm + bản kê, không đọc cả tệp.
pub fn inspect_file(path: &std::path::Path) -> Result<Info, Error> {
    let f = std::fs::File::open(path).map_err(io_err)?;
    let why: Flag = Rc::default();
    let t = Track {
        r: std::io::BufReader::new(f),
        pos: 0,
        seen: Rc::default(),
        why: why.clone(),
    };
    let (_, v, _) = open_outer(t, &why)?;
    Ok(info_of(&v))
}

fn into_backup(manifest: Manifest, sink: MemSink) -> Backup {
    let mut by: std::collections::HashMap<String, Vec<u8>> = sink.0.into_iter().collect();
    let entries = manifest
        .entries
        .iter()
        .map(|i| Entry {
            path: i.path.clone(),
            data: by.remove(&i.path).unwrap_or_default(),
        })
        .collect();
    Backup { manifest, entries }
}

/// Mở `.tsubak` (trong bộ nhớ) của đúng `app`. Có mã hoá mà `password` = `None` ⇒ [`Error::WrongPassword`].
pub fn import(bytes: &[u8], app: &str, password: Option<&str>) -> Result<Backup, Error> {
    let mut sink = MemSink::default();
    let m = open_with(
        Cursor::new(bytes),
        app,
        password,
        &mut sink,
        &mut Control::default(),
    )?;
    Ok(into_backup(m, sink))
}

/// Đọc tệp `.tsubak` vào bộ nhớ rồi kiểm như [`import`] (nội dung trả về vẫn nằm trong bộ nhớ; tệp lớn ⇒
/// [`extract_with`]).
pub fn read_file(
    path: &std::path::Path,
    app: &str,
    password: Option<&str>,
) -> Result<Backup, Error> {
    read_file_with(path, app, password, &mut Control::default())
}

/// [`read_file`] có tiến độ + huỷ; đọc tệp theo luồng (không giữ thêm bản sao của tệp `.tsubak`).
pub fn read_file_with(
    path: &std::path::Path,
    app: &str,
    password: Option<&str>,
    ctl: &mut Control<'_>,
) -> Result<Backup, Error> {
    let f = std::fs::File::open(path).map_err(io_err)?;
    let mut sink = MemSink::default();
    let m = open_with(std::io::BufReader::new(f), app, password, &mut sink, ctl)?;
    Ok(into_backup(m, sink))
}

/// Mở `.tsubak` và bung các tệp ra thư mục MỚI `dest` (chưa tồn tại): bung vào thư mục tạm cạnh `dest`, `fsync`, rồi
/// đổi tên nguyên tử - lỗi giữa chừng không để lại thư mục dở. Mọi tệp đã kiểm SHA-256 + đường dẫn an toàn trước khi
/// đổi tên. Trả bản kê.
pub fn extract(
    path: &std::path::Path,
    app: &str,
    password: Option<&str>,
    dest: &std::path::Path,
) -> Result<Manifest, Error> {
    extract_with(path, app, password, dest, &mut Control::default())
}

/// [`extract`] có tiến độ + huỷ, theo luồng (ADR-0006): bộ nhớ không tỉ lệ kích thước tệp; huỷ ⇒ xoá thư mục tạm.
pub fn extract_with(
    path: &std::path::Path,
    app: &str,
    password: Option<&str>,
    dest: &std::path::Path,
    ctl: &mut Control<'_>,
) -> Result<Manifest, Error> {
    if dest.exists() {
        return Err(bad(Fault::Destination));
    }
    let tmp = temp_beside(dest)?;
    let f = std::fs::File::open(path).map_err(io_err)?;
    std::fs::create_dir(&tmp).map_err(io_err)?;
    let mut sink = DirSink {
        root: tmp.clone(),
        cur: None,
    };
    let res = open_with(std::io::BufReader::new(f), app, password, &mut sink, ctl).and_then(|m| {
        drop(sink.cur.take());
        std::fs::rename(&tmp, dest).map_err(io_err)?;
        Ok(m)
    });
    if res.is_err() {
        drop(sink.cur.take());
        let _ = std::fs::remove_dir_all(&tmp);
    }
    res
}

/// Móc cho fuzz: đọc tuần tự `bytes` như zip trong của bản mã hoá (đường này không fuzz xuyên được AEAD).
#[doc(hidden)]
pub mod fuzzing {
    /// Đọc tuần tự một zip trong (không mã hoá) của `app` - như sau khi giải mã `payload.ts01`.
    pub fn read_inner(mut bytes: &[u8], app: &str) -> Result<super::Manifest, super::Error> {
        let mut sink = super::MemSink::default();
        super::read_sequential(
            &mut bytes,
            app,
            &mut sink,
            &mut || Ok(()),
            &Default::default(),
        )
    }
}

/// Vector đối chiếu `conformance/tsubak-vectors-v1.json` cho ràng buộc (Dart/.NET chạy lại cùng vector qua thư viện
/// đã dựng). KHÔNG dùng trong app: sai mật mã ở đây trả [`Fault::ChecksumMismatch`].
#[doc(hidden)]
pub mod conformance {
    use super::{Error, crypto, map_crypto};

    /// Giải mã `TS 01` với khoá dữ liệu 32 byte và ngữ cảnh `(namespace, kind, id)`; `kind` là `rec`/`file`.
    pub fn stream_decrypt(
        data_key: &[u8],
        namespace: &str,
        kind: &str,
        id: &str,
        ciphertext: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let key: [u8; 32] = data_key
            .try_into()
            .map_err(|_| Error::InvalidInput("khoá 32 byte"))?;
        let kind = crypto::Kind::from_name(kind).ok_or(Error::InvalidInput("kind"))?;
        let ctx = crypto::CipherContext::new(namespace, kind, id);
        crypto::decrypt(&key, &ctx, ciphertext).map_err(map_crypto)
    }

    /// Suy khoá Argon2id: trả `(data_key, check)`.
    pub fn derive(
        password: &str,
        salt: &[u8],
        ops: u64,
        mem: u64,
    ) -> Result<(Vec<u8>, Vec<u8>), Error> {
        let d = crypto::derive_raw(password, salt, ops, mem).map_err(map_crypto)?;
        Ok((d.data_key.to_vec(), d.check.to_vec()))
    }

    /// Mở khoá theo tham số KDF JSON: trả `data_key`.
    pub fn unlock(password: &str, params_json: &str) -> Result<Vec<u8>, Error> {
        let v: serde_json::Value = serde_json::from_str(params_json)
            .map_err(|_| Error::InvalidInput("JSON tham số KDF"))?;
        let k = crypto::unlock_keys(password, &v).map_err(map_crypto)?;
        Ok(k.data_key.to_vec())
    }
}

#[cfg(test)]
mod tests;
