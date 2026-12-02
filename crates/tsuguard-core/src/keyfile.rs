//! Tiêu đề phiên bản + thuật toán cho tệp khoá (crypto-agility, `LANGUAGE_SELECTION.md` 5.2 quy tắc 6; ADR-0008 mục 7).
//!
//! Định dạng v1: một dòng ASCII rồi tới phần tải (byte thô):
//!
//! ```text
//! tsuguard-key v=1 kind=<loại> alg=<thuật toán khoá> wrap=<cách bọc>\n<phần tải>
//! ```
//!
//! - `kind`: `fingerprint` (khoá HMAC vân tay) hoặc `history` (khoá HMAC chuỗi lịch sử).
//! - `alg`: thuật toán dùng khoá (`hmac-sha256-128`, `hmac-sha256`).
//! - `wrap`: `none` (khoá thô, tệp 600) hoặc `dpapi-currentuser` (blob DPAPI CurrentUser).
//!
//! Tệp không có tiêu đề là **bản cũ** (trước Phase PN): đọc được với thuật toán ngầm định của loại đó. Phiên bản,
//! loại, thuật toán hay cách bọc lạ ⇒ lỗi rõ ràng (bản Tsu Guard mới hơn đã ghi?), không bao giờ đoán.

pub const MAGIC: &str = "tsuguard-key ";
/// Phiên bản tiêu đề mà bản này ghi và đọc.
pub const VERSION: u32 = 1;
/// Tiêu đề dài nhất chấp nhận (chặn đọc rác vô hạn).
const MAX_HEADER: usize = 256;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    pub version: u32,
    pub kind: String,
    pub alg: String,
    pub wrap: String,
}

impl Header {
    pub fn new(kind: &str, alg: &str, wrap: &str) -> Self {
        Self {
            version: VERSION,
            kind: kind.to_owned(),
            alg: alg.to_owned(),
            wrap: wrap.to_owned(),
        }
    }

    fn line(&self) -> String {
        format!(
            "{MAGIC}v={} kind={} alg={} wrap={}\n",
            self.version, self.kind, self.alg, self.wrap
        )
    }
}

/// Ghép tiêu đề + phần tải.
pub fn encode(header: &Header, payload: &[u8]) -> Vec<u8> {
    let mut out = header.line().into_bytes();
    out.extend_from_slice(payload);
    out
}

/// Kết quả tách: `header = None` ⇒ tệp bản cũ không tiêu đề (cả tệp là phần tải).
#[derive(Debug, PartialEq, Eq)]
pub struct Parsed<'a> {
    pub header: Option<Header>,
    pub payload: &'a [u8],
}

/// Tách tiêu đề. Chỉ kiểm cú pháp; `expect` kiểm loại/thuật toán/cách bọc.
pub fn parse(bytes: &[u8]) -> Result<Parsed<'_>, String> {
    if !bytes.starts_with(MAGIC.as_bytes()) {
        return Ok(Parsed {
            header: None,
            payload: bytes,
        });
    }
    let end = bytes
        .iter()
        .take(MAX_HEADER)
        .position(|&b| b == b'\n')
        .ok_or("tiêu đề tệp khoá thiếu xuống dòng hoặc quá dài")?;
    let line = std::str::from_utf8(bytes.get(MAGIC.len()..end).unwrap_or_default())
        .map_err(|_| "tiêu đề tệp khoá không phải ASCII")?;
    let (mut version, mut kind, mut alg, mut wrap) = (None, None, None, None);
    for field in line.split(' ').filter(|f| !f.is_empty()) {
        let (name, value) = field
            .split_once('=')
            .ok_or_else(|| format!("trường tiêu đề khoá sai: {field:.40}"))?;
        let slot = match name {
            "v" => {
                version = Some(
                    value
                        .parse::<u32>()
                        .map_err(|_| format!("phiên bản tệp khoá sai: {value:.20}"))?,
                );
                continue;
            }
            "kind" => &mut kind,
            "alg" => &mut alg,
            "wrap" => &mut wrap,
            // Trường lạ: có thể do bản mới hơn thêm - bỏ qua chỉ khi phiên bản là bản này hiểu (kiểm dưới).
            _ => continue,
        };
        if !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
            || value.is_empty()
        {
            return Err(format!("giá trị tiêu đề khoá sai: {name}"));
        }
        *slot = Some(value.to_owned());
    }
    let version = version.ok_or("tiêu đề tệp khoá thiếu v=")?;
    if version != VERSION {
        return Err(format!(
            "tệp khoá phiên bản v{version}, bản Tsu Guard này chỉ hiểu v{VERSION} (bản mới hơn đã ghi?) - không đoán"
        ));
    }
    let header = Header {
        version,
        kind: kind.ok_or("tiêu đề tệp khoá thiếu kind=")?,
        alg: alg.ok_or("tiêu đề tệp khoá thiếu alg=")?,
        wrap: wrap.ok_or("tiêu đề tệp khoá thiếu wrap=")?,
    };
    Ok(Parsed {
        header: Some(header),
        payload: bytes.get(end + 1..).unwrap_or_default(),
    })
}

/// Tách + kiểm khớp `expected`. Trả (phần tải, `true` nếu là bản cũ cần nâng định dạng).
pub fn expect<'a>(bytes: &'a [u8], expected: &Header) -> Result<(&'a [u8], bool), String> {
    let parsed = parse(bytes)?;
    match parsed.header {
        None => Ok((parsed.payload, true)),
        Some(h) if h == *expected => Ok((parsed.payload, false)),
        Some(h) => Err(format!(
            "tệp khoá là kind={} alg={} wrap={}, cần kind={} alg={} wrap={} - thuật toán lạ, không dùng",
            h.kind, h.alg, h.wrap, expected.kind, expected.alg, expected.wrap
        )),
    }
}

/// Ghi đè nguyên tử (tệp tạm 600 + fsync + đổi tên) - để nâng định dạng tệp khoá mà người đọc song song luôn thấy
/// bản cũ hoặc bản mới nguyên vẹn.
pub fn write_atomic_private(path: &std::path::Path, data: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension(format!("tmp-{}", std::process::id()));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let result = options.open(&tmp).and_then(|mut file| {
        std::io::Write::write_all(&mut file, data)?;
        file.sync_all()
    });
    match result.and_then(|()| std::fs::rename(&tmp, path)) {
        Ok(()) => Ok(()),
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            Err(e)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fp() -> Header {
        Header::new("fingerprint", "hmac-sha256-128", "none")
    }

    #[test]
    fn roundtrip_and_legacy() -> Result<(), String> {
        let payload = [7u8; 32];
        let bytes = encode(&fp(), &payload);
        assert!(
            bytes.starts_with(b"tsuguard-key v=1 kind=fingerprint alg=hmac-sha256-128 wrap=none\n")
        );
        assert_eq!(expect(&bytes, &fp())?, (&payload[..], false));
        // Bản cũ: cả tệp là phần tải.
        assert_eq!(expect(&payload, &fp())?, (&payload[..], true));
        Ok(())
    }

    #[test]
    fn rejects_unknown_version_alg_and_garbage() {
        let other = Header::new("fingerprint", "blake3-128", "none");
        assert!(expect(&encode(&other, b"x"), &fp()).is_err());
        let future = b"tsuguard-key v=2 kind=fingerprint alg=hmac-sha256-128 wrap=none\nxx";
        assert!(
            expect(future, &fp())
                .err()
                .unwrap_or_default()
                .contains("v2")
        );
        assert!(parse(b"tsuguard-key v=1 kind=a").is_err());
        assert!(parse(b"tsuguard-key kind=a alg=b wrap=c\n").is_err());
        assert!(parse(b"tsuguard-key v=1 kind=a/b alg=b wrap=c\n").is_err());
        let long = [MAGIC.as_bytes(), &[b'a'; 400]].concat();
        assert!(parse(&long).is_err());
    }
}
