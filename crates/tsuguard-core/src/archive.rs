//! Đọc MỤC LỤC tệp nén (chỉ tên mục + cờ mã hoá, không giải nén nội dung) - Phase PD (a), `SECURITY_BASELINE.md` 12.2:
//! phát hiện bí mật bị chép vào bản nén không mã hoá.
//!
//! - ZIP: thư mục trung tâm (EOCD, cả ZIP64); mục mã hoá = cờ bit 0 hoặc phương thức 99 (AES).
//! - tar (POSIX/GNU, không nén): tiêu đề 512 byte, tên dài GNU `L`, tiền tố ustar, bản ghi PAX `path=`.
//!
//! Dữ liệu là không tin cậy (tệp trên ổ rời): mọi độ dài bị chặn trần, không cấp phát theo số đọc từ tệp, có fuzz
//! (`fuzz/fuzz_targets/archive_list.rs`). Nén ngoài (`.gz`, `.zst`, `.xz`, `.7z`, `.rar`) không đọc - người gọi báo riêng.

use std::io::{Read, Seek, SeekFrom};

/// Trần số mục đọc từ một tệp nén.
pub const MAX_ENTRIES: usize = 100_000;
/// Trần kích thước thư mục trung tâm ZIP được đọc.
const MAX_ZIP_DIR: u64 = 64 * 1024 * 1024;
/// Trần tên mục (GNU `L`/PAX) được đọc.
const MAX_NAME: u64 = 64 * 1024;
/// Trần tổng byte tar duyệt (mục lục nằm rải rác giữa nội dung; bỏ qua nội dung bằng seek khi có thể).
const MAX_TAR_HEADERS: usize = MAX_ENTRIES;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub encrypted: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Zip,
    Tar,
    /// Nén ngoài/định dạng không đọc được mục lục (`.gz`, `.zst`, `.xz`, `.bz2`, `.7z`, `.rar`).
    Opaque,
    /// Đã mã hoá cả tệp (`.age`, `.gpg`, `.asc`).
    Encrypted,
}

/// Nhận diện theo tên (chữ thường) + vài byte đầu. `None` = không phải tệp nén.
pub fn detect(lower_name: &str, head: &[u8]) -> Option<Format> {
    if [".age", ".gpg", ".pgp"]
        .iter()
        .any(|e| lower_name.ends_with(e))
        || head.starts_with(b"age-encryption.org/")
    {
        return Some(Format::Encrypted);
    }
    if head.starts_with(b"PK\x03\x04") || head.starts_with(b"PK\x05\x06") {
        return Some(Format::Zip);
    }
    if head.len() >= 262 && &head[257..262] == b"ustar" {
        return Some(Format::Tar);
    }
    let opaque_magic = head.starts_with(&[0x1f, 0x8b])
        || head.starts_with(&[0x28, 0xb5, 0x2f, 0xfd])
        || head.starts_with(&[0xfd, b'7', b'z', b'X', b'Z', 0])
        || head.starts_with(b"BZh")
        || head.starts_with(&[b'7', b'z', 0xbc, 0xaf, 0x27, 0x1c])
        || head.starts_with(b"Rar!\x1a\x07");
    let opaque_ext = [
        ".tar.gz", ".tgz", ".tar.zst", ".tzst", ".tar.xz", ".txz", ".tar.bz2", ".tbz2", ".7z",
        ".rar",
    ]
    .iter()
    .any(|e| lower_name.ends_with(e));
    if lower_name.ends_with(".zip") {
        return Some(Format::Zip);
    }
    if lower_name.ends_with(".tar") {
        return Some(Format::Tar);
    }
    (opaque_ext || opaque_magic).then_some(Format::Opaque)
}

fn u16le(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?))
}
fn u32le(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}
fn u64le(b: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(b.get(at..at + 8)?.try_into().ok()?))
}

fn bad(msg: &str) -> String {
    format!("tệp nén sai định dạng: {msg}")
}

/// Mục lục ZIP từ thư mục trung tâm.
pub fn list_zip<R: Read + Seek>(r: &mut R) -> Result<Vec<Entry>, String> {
    let len = r.seek(SeekFrom::End(0)).map_err(|e| e.to_string())?;
    // EOCD 22 byte + chú thích tối đa 65535 byte.
    let tail_len = len.min(22 + 65_535);
    let mut tail = vec![0u8; usize::try_from(tail_len).map_err(|e| e.to_string())?];
    r.seek(SeekFrom::Start(len - tail_len))
        .map_err(|e| e.to_string())?;
    r.read_exact(&mut tail).map_err(|e| e.to_string())?;
    let eocd = (0..tail.len().saturating_sub(21))
        .rev()
        .find(|&i| tail[i..].starts_with(b"PK\x05\x06"))
        .ok_or_else(|| bad("không thấy EOCD"))?;
    let mut count = u64::from(u16le(&tail, eocd + 10).ok_or_else(|| bad("EOCD"))?);
    let mut size = u64::from(u32le(&tail, eocd + 12).ok_or_else(|| bad("EOCD"))?);
    let mut offset = u64::from(u32le(&tail, eocd + 16).ok_or_else(|| bad("EOCD"))?);
    if count == 0xFFFF || size == 0xFFFF_FFFF || offset == 0xFFFF_FFFF {
        // ZIP64: bộ định vị 20 byte ngay trước EOCD trỏ tới bản ghi EOCD64.
        let loc = eocd
            .checked_sub(20)
            .filter(|&l| tail[l..].starts_with(b"PK\x06\x07"))
            .ok_or_else(|| bad("thiếu bộ định vị ZIP64"))?;
        let at = u64le(&tail, loc + 8).ok_or_else(|| bad("ZIP64"))?;
        let mut rec = [0u8; 56];
        r.seek(SeekFrom::Start(at)).map_err(|e| e.to_string())?;
        r.read_exact(&mut rec).map_err(|e| e.to_string())?;
        if !rec.starts_with(b"PK\x06\x06") {
            return Err(bad("EOCD64"));
        }
        count = u64le(&rec, 32).ok_or_else(|| bad("EOCD64"))?;
        size = u64le(&rec, 40).ok_or_else(|| bad("EOCD64"))?;
        offset = u64le(&rec, 48).ok_or_else(|| bad("EOCD64"))?;
    }
    if size > MAX_ZIP_DIR || offset.checked_add(size).is_none_or(|end| end > len) {
        return Err(bad("thư mục trung tâm vượt tệp/trần"));
    }
    let mut dir = vec![0u8; usize::try_from(size).map_err(|e| e.to_string())?];
    r.seek(SeekFrom::Start(offset)).map_err(|e| e.to_string())?;
    r.read_exact(&mut dir).map_err(|e| e.to_string())?;
    parse_zip_dir(&dir, count)
}

fn parse_zip_dir(dir: &[u8], count: u64) -> Result<Vec<Entry>, String> {
    let mut out = Vec::new();
    let mut at = 0usize;
    let want = usize::try_from(count)
        .unwrap_or(usize::MAX)
        .min(MAX_ENTRIES);
    while out.len() < want {
        if !dir.get(at..).is_some_and(|d| d.starts_with(b"PK\x01\x02")) {
            return Err(bad("mục thư mục trung tâm"));
        }
        let field = |o: usize| {
            u16le(dir, at + o)
                .map(usize::from)
                .ok_or_else(|| bad("mục cắt cụt"))
        };
        let flags = field(8)?;
        let method = field(10)?;
        let (n, x, c) = (field(28)?, field(30)?, field(32)?);
        let name = dir
            .get(at + 46..at + 46 + n)
            .ok_or_else(|| bad("tên mục cắt cụt"))?;
        out.push(Entry {
            name: String::from_utf8_lossy(name).into_owned(),
            encrypted: flags & 1 == 1 || method == 99,
        });
        at += 46 + n + x + c;
    }
    Ok(out)
}

/// Số bát phân trong trường tiêu đề tar (cũng nhận dạng nhị phân base-256 của GNU cho kích thước lớn).
fn tar_number(field: &[u8]) -> Option<u64> {
    if field.first().is_some_and(|b| b & 0x80 != 0) {
        let mut v: u64 = 0;
        for (i, &b) in field.iter().enumerate() {
            let b = if i == 0 { b & 0x7f } else { b };
            v = v.checked_mul(256)?.checked_add(u64::from(b))?;
        }
        return Some(v);
    }
    let s = std::str::from_utf8(field).ok()?;
    let s = s.trim_matches(|c: char| c == '\0' || c == ' ');
    if s.is_empty() {
        return Some(0);
    }
    u64::from_str_radix(s, 8).ok()
}

fn cstr(field: &[u8]) -> String {
    let end = field.iter().position(|&b| b == 0).unwrap_or(field.len());
    String::from_utf8_lossy(&field[..end]).into_owned()
}

/// Bỏ qua `n` byte của luồng (đọc rồi vứt, theo khối) - luồng tar có thể không seek được.
fn skip(r: &mut impl Read, n: u64) -> Result<(), String> {
    let got = std::io::copy(&mut r.take(n), &mut std::io::sink()).map_err(|e| e.to_string())?;
    if got == n {
        Ok(())
    } else {
        Err(bad("nội dung tar cắt cụt"))
    }
}

/// Kích thước nội dung tar tính cả phần đệm tới bội 512. Số đọc từ tệp có thể sát `u64::MAX` ⇒ lỗi, không tràn.
fn padded(size: u64) -> Result<u64, String> {
    size.checked_next_multiple_of(512)
        .ok_or_else(|| bad("kích thước tar"))
}

/// Đọc `size` byte (≤ `MAX_NAME`) làm tên/bản ghi PAX, rồi bỏ phần đệm.
fn read_meta(r: &mut impl Read, size: u64) -> Result<Vec<u8>, String> {
    if size > MAX_NAME {
        return Err(bad("tên mục quá dài"));
    }
    let mut buf = Vec::new();
    r.take(size)
        .read_to_end(&mut buf)
        .map_err(|e| e.to_string())?;
    if buf.len() as u64 != size {
        return Err(bad("tên mục cắt cụt"));
    }
    skip(r, padded(size)? - size)?;
    Ok(buf)
}

fn pax_path(rec: &[u8]) -> Option<String> {
    // Mỗi bản ghi: "<độ dài> khoá=giá trị\n".
    let text = String::from_utf8_lossy(rec);
    text.lines()
        .filter_map(|l| l.split_once(' ').map(|(_, kv)| kv))
        .find_map(|kv| kv.strip_prefix("path=").map(str::to_owned))
}

/// Mục lục tar không nén. Tar không mã hoá được từng mục ⇒ `encrypted` luôn `false`.
pub fn list_tar(mut r: impl Read) -> Result<Vec<Entry>, String> {
    let mut out = Vec::new();
    let mut header = [0u8; 512];
    let mut long_name: Option<String> = None;
    for _ in 0..MAX_TAR_HEADERS {
        match r.read_exact(&mut header) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof && !out.is_empty() => break,
            Err(e) => return Err(e.to_string()),
        }
        if header.iter().all(|&b| b == 0) {
            break;
        }
        let size = tar_number(&header[124..136]).ok_or_else(|| bad("kích thước tar"))?;
        let kind = header[156];
        match kind {
            b'L' | b'x' => {
                let meta = read_meta(&mut r, size)?;
                long_name = if kind == b'L' {
                    Some(cstr(&meta))
                } else {
                    pax_path(&meta)
                };
                continue;
            }
            b'g' | b'K' => {
                skip(&mut r, padded(size)?)?;
                continue;
            }
            _ => {}
        }
        let name = long_name.take().unwrap_or_else(|| {
            let base = cstr(&header[0..100]);
            let prefix = if &header[257..262] == b"ustar" {
                cstr(&header[345..500])
            } else {
                String::new()
            };
            if prefix.is_empty() {
                base
            } else {
                format!("{prefix}/{base}")
            }
        });
        // Chỉ tệp thường (0, NUL, 7) mang nội dung; thư mục/liên kết không.
        if matches!(kind, b'0' | 0 | b'7') {
            out.push(Entry {
                name,
                encrypted: false,
            });
            skip(&mut r, padded(size)?)?;
        }
        if out.len() >= MAX_ENTRIES {
            break;
        }
    }
    Ok(out)
}

/// Chỉ cho fuzz: đọc mục lục từ byte tuỳ ý theo cả hai định dạng, trả tổng số mục.
#[doc(hidden)]
pub fn fuzz_list(data: &[u8]) -> usize {
    let zip = list_zip(&mut std::io::Cursor::new(data)).map_or(0, |v| v.len());
    let tar = list_tar(data).map_or(0, |v| v.len());
    zip + tar
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tar_header(name: &str, size: usize, kind: u8) -> Vec<u8> {
        let mut h = vec![0u8; 512];
        h[..name.len()].copy_from_slice(name.as_bytes());
        let s = format!("{size:011o}\0");
        h[124..136].copy_from_slice(s.as_bytes());
        h[156] = kind;
        h[257..263].copy_from_slice(b"ustar\0");
        h
    }

    fn tar_with(entries: &[(&str, &[u8], u8)]) -> Vec<u8> {
        let mut out = Vec::new();
        for (name, body, kind) in entries {
            out.extend(tar_header(name, body.len(), *kind));
            out.extend(*body);
            out.resize(out.len().next_multiple_of(512), 0);
        }
        out.extend([0u8; 1024]);
        out
    }

    /// ZIP tối thiểu (chỉ thư mục trung tâm + EOCD là đủ cho bộ đọc mục lục).
    fn zip_with(entries: &[(&str, u16, u16)]) -> Vec<u8> {
        let mut out = b"PK\x03\x04".to_vec();
        let start = out.len();
        for (name, flags, method) in entries {
            let mut h = b"PK\x01\x02".to_vec();
            h.extend([0u8; 4]);
            h.extend(flags.to_le_bytes());
            h.extend(method.to_le_bytes());
            h.extend([0u8; 16]);
            h.extend((name.len() as u16).to_le_bytes());
            h.extend([0u8; 16]);
            h.extend(name.as_bytes());
            out.extend(h);
        }
        let size = (out.len() - start) as u32;
        out.extend(b"PK\x05\x06");
        out.extend([0u8; 4]);
        out.extend((entries.len() as u16).to_le_bytes());
        out.extend((entries.len() as u16).to_le_bytes());
        out.extend(size.to_le_bytes());
        out.extend((start as u32).to_le_bytes());
        out.extend([0u8; 2]);
        out
    }

    #[test]
    fn zip_lists_names_and_encryption() -> Result<(), String> {
        let z = zip_with(&[
            ("app/.env", 0, 8),
            ("keys/release.jks", 1, 8),
            ("a.key", 0, 99),
        ]);
        let got = list_zip(&mut std::io::Cursor::new(&z))?;
        let want = [
            ("app/.env", false),
            ("keys/release.jks", true),
            ("a.key", true),
        ];
        assert_eq!(got.len(), 3);
        for (e, (n, enc)) in got.iter().zip(want) {
            assert_eq!((e.name.as_str(), e.encrypted), (n, enc));
        }
        assert_eq!(detect("x.zip", &z), Some(Format::Zip));
        Ok(())
    }

    #[test]
    fn tar_lists_files_long_names_and_pax() -> Result<(), String> {
        let long = format!("{}/.env.production", "d".repeat(120));
        let pax = b"30 path=pax/dir/updater.key\n";
        let t = tar_with(&[
            ("dir/", b"", b'5'),
            ("dir/.env", b"KEY=test-token-not-real\n", b'0'),
            ("././@LongLink", format!("{long}\0").as_bytes(), b'L'),
            ("short", b"x", b'0'),
            ("PaxHeader", pax, b'x'),
            ("ignored", b"", b'0'),
        ]);
        let names: Vec<String> = list_tar(&t[..])?.into_iter().map(|e| e.name).collect();
        assert_eq!(
            names,
            vec!["dir/.env".to_owned(), long, "pax/dir/updater.key".into()]
        );
        assert_eq!(detect("backup.tar", &t), Some(Format::Tar));
        Ok(())
    }

    #[test]
    fn detects_opaque_and_encrypted() {
        assert_eq!(
            detect("b.tar.zst", &[0x28, 0xb5, 0x2f, 0xfd]),
            Some(Format::Opaque)
        );
        assert_eq!(detect("b.7z", b""), Some(Format::Opaque));
        assert_eq!(
            detect("b.tar.zst.age", b"age-encryption.org/v1"),
            Some(Format::Encrypted)
        );
        assert_eq!(detect("notes.txt", b"hello"), None);
    }

    /// Fuzz tìm ra: kích thước base-256 sát `u64::MAX` làm phép tròn lên 512 tràn số.
    #[test]
    fn tar_size_near_u64_max_is_error() {
        for kind in *b"0gKLx" {
            let mut h = tar_header("x", 0, kind);
            h[124..128].copy_from_slice(&[0x80, 0, 0, 0]);
            h[128..136].fill(0xff);
            h.extend(tar_header("sau", 0, b'0'));
            assert!(list_tar(h.as_slice()).is_err(), "loại {kind}");
        }
    }

    #[test]
    fn garbage_is_error_not_panic() {
        for d in [
            &b""[..],
            b"PK\x05\x06",
            b"PK\x05\x06\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff",
        ] {
            let _ = fuzz_list(d);
        }
        let mut huge = tar_header("x", 0, b'L');
        huge[124..136].copy_from_slice(b"77777777777\0");
        assert!(list_tar(&huge[..]).is_err());
    }
}
