//! Bộ ghi zip tối giản cho `.tsubak` (ADR-0006 mục 3): tiêu đề cục bộ mang sẵn CRC-32 + kích thước (không data
//! descriptor) ⇒ ghi vào `Write` không cần `Seek` (bản mã theo luồng) và đọc lại tuần tự được. Tất định: cùng đầu vào
//! ⇒ cùng byte. Kích thước nén phải biết trước (lượt băm của [`super`] tính bằng [`deflated_len`]).

use std::io::{self, Write};

use flate2::{Compress, Compression, FlushCompress, Status};

const LOCAL_SIG: u32 = 0x0403_4b50;
const CENTRAL_SIG: u32 = 0x0201_4b50;
const EOCD_SIG: u32 = 0x0605_4b50;
const ZIP64_EOCD_SIG: u32 = 0x0606_4b50;
const ZIP64_LOCATOR_SIG: u32 = 0x0706_4b50;
const METHOD_DEFLATE: u16 = 8;
const VERSION_NEEDED: u16 = 20;
/// Unix (3) + đặc tả 2.0: để `external_attributes` mang quyền `0600` như bản crate `zip` cũ.
const VERSION_MADE_BY: u16 = (3 << 8) | 20;
const ZIP64_VERSION: u16 = 45;
/// Cờ 11: tên UTF-8.
const FLAG_UTF8: u16 = 1 << 11;
/// MS-DOS 1980-01-01 00:00:00.
const DOS_DATE: u16 = (1 << 5) | 1;
const UNIX_FILE_0600: u32 = 0o100_600 << 16;

/// Mức nén cố định (lượt băm và lượt ghi PHẢI cùng mức).
pub(super) fn level() -> Compression {
    Compression::default()
}

/// Deflate thô dùng lại giữa các mục (`reset`), nạp từng mẩu như nhau ở cả hai lượt ⇒ cùng đầu ra.
pub(super) struct Deflater {
    c: Compress,
    buf: Vec<u8>,
}

impl Deflater {
    pub(super) fn new() -> Self {
        Self {
            c: Compress::new(level(), false),
            buf: vec![0u8; 64 * 1024],
        }
    }

    fn run(
        &mut self,
        mut input: &[u8],
        flush: FlushCompress,
        out: &mut dyn Write,
    ) -> io::Result<u64> {
        let mut emitted = 0u64;
        loop {
            let (i0, o0) = (self.c.total_in(), self.c.total_out());
            let st = self
                .c
                .compress(input, &mut self.buf, flush)
                .map_err(io::Error::other)?;
            let used = (self.c.total_in() - i0) as usize;
            let made = (self.c.total_out() - o0) as usize;
            out.write_all(&self.buf[..made])?;
            emitted += made as u64;
            input = &input[used..];
            let done = match flush {
                FlushCompress::Finish => st == Status::StreamEnd,
                _ => input.is_empty() && made < self.buf.len(),
            };
            if done {
                return Ok(emitted);
            }
        }
    }

    /// Nén `input`, ghi phần đã ra vào `out`; trả số byte nén đã ghi.
    pub(super) fn write(&mut self, input: &[u8], out: &mut dyn Write) -> io::Result<u64> {
        self.run(input, FlushCompress::None, out)
    }

    /// Kết thúc mục (khối deflate cuối) rồi đặt lại cho mục sau.
    pub(super) fn finish(&mut self, out: &mut dyn Write) -> io::Result<u64> {
        let n = self.run(&[], FlushCompress::Finish, out)?;
        self.c.reset();
        Ok(n)
    }
}

/// Bỏ đi mọi byte (lượt băm chỉ cần đếm).
struct Discard;

impl Write for Discard {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        Ok(b.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Mô tả một tệp đã băm ở lượt 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Meta {
    pub(super) crc: u32,
    pub(super) size: u64,
    pub(super) csize: u64,
}

/// `Write` đếm byte đã ghi (vị trí trong zip).
struct Pos<W: Write> {
    w: W,
    pos: u64,
}

impl<W: Write> Write for Pos<W> {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        let n = self.w.write(b)?;
        self.pos += n as u64;
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.w.flush()
    }
}

fn too_large() -> io::Error {
    io::Error::new(io::ErrorKind::FileTooLarge, "zip quá lớn")
}

fn u32_of(n: u64) -> io::Result<u32> {
    u32::try_from(n)
        .ok()
        .filter(|&v| v != u32::MAX)
        .ok_or_else(too_large)
}

/// Zip đang ghi.
pub(super) struct ZipOut<W: Write> {
    w: Pos<W>,
    central: Vec<u8>,
    count: u64,
    def: Deflater,
}

/// Một mục đang ghi: dữ liệu ghi qua `Write` (deflate), [`end_file`] kiểm số byte nén khớp tiêu đề.
pub(super) struct FileOut<'a, W: Write> {
    z: &'a mut ZipOut<W>,
    csize: u64,
    meta: Meta,
}

impl<W: Write> Write for FileOut<'_, W> {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        let z = &mut *self.z;
        self.csize += z.def.write(b, &mut z.w)?;
        Ok(b.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<W: Write> ZipOut<W> {
    pub(super) fn new(w: W) -> Self {
        Self {
            w: Pos { w, pos: 0 },
            central: Vec::new(),
            count: 0,
            def: Deflater::new(),
        }
    }

    /// Bắt đầu mục `name` với CRC + kích thước đã biết.
    pub(super) fn start_file(&mut self, name: &str, meta: Meta) -> io::Result<FileOut<'_, W>> {
        let offset = u32_of(self.w.pos)?;
        let (crc, csize, size) = (meta.crc, u32_of(meta.csize)?, u32_of(meta.size)?);
        let name_len = u16::try_from(name.len()).map_err(|_| too_large())?;
        let flags = if name.is_ascii() { 0 } else { FLAG_UTF8 };
        let mut h = Vec::with_capacity(30 + name.len());
        h.extend_from_slice(&LOCAL_SIG.to_le_bytes());
        h.extend_from_slice(&VERSION_NEEDED.to_le_bytes());
        h.extend_from_slice(&flags.to_le_bytes());
        h.extend_from_slice(&METHOD_DEFLATE.to_le_bytes());
        h.extend_from_slice(&0u16.to_le_bytes());
        h.extend_from_slice(&DOS_DATE.to_le_bytes());
        h.extend_from_slice(&crc.to_le_bytes());
        h.extend_from_slice(&csize.to_le_bytes());
        h.extend_from_slice(&size.to_le_bytes());
        h.extend_from_slice(&name_len.to_le_bytes());
        h.extend_from_slice(&0u16.to_le_bytes());
        h.extend_from_slice(name.as_bytes());
        self.w.write_all(&h)?;

        let c = &mut self.central;
        c.extend_from_slice(&CENTRAL_SIG.to_le_bytes());
        c.extend_from_slice(&VERSION_MADE_BY.to_le_bytes());
        c.extend_from_slice(&VERSION_NEEDED.to_le_bytes());
        c.extend_from_slice(&flags.to_le_bytes());
        c.extend_from_slice(&METHOD_DEFLATE.to_le_bytes());
        c.extend_from_slice(&0u16.to_le_bytes());
        c.extend_from_slice(&DOS_DATE.to_le_bytes());
        c.extend_from_slice(&crc.to_le_bytes());
        c.extend_from_slice(&csize.to_le_bytes());
        c.extend_from_slice(&size.to_le_bytes());
        c.extend_from_slice(&name_len.to_le_bytes());
        c.extend_from_slice(&[0; 8]); // extra, comment, đĩa, thuộc tính trong
        c.extend_from_slice(&UNIX_FILE_0600.to_le_bytes());
        c.extend_from_slice(&offset.to_le_bytes());
        c.extend_from_slice(name.as_bytes());
        self.count += 1;

        Ok(FileOut {
            z: self,
            csize: 0,
            meta,
        })
    }

    /// Ghi trọn một mục trong bộ nhớ.
    pub(super) fn add_bytes(&mut self, name: &str, data: &[u8]) -> io::Result<()> {
        let mut f = self.start_file(name, meta_of(data)?)?;
        // Nạp đúng từng khối như lượt băm: đầu ra deflate phụ thuộc cách chia đầu vào.
        for c in data.chunks(super::CHUNK) {
            f.write_all(c)?;
        }
        end_file(f)
    }

    /// Thư mục trung tâm + bản ghi kết thúc (zip64 khi > 65 535 mục). Trả `W`.
    pub(super) fn finish(mut self) -> io::Result<W> {
        let cd_offset = self.w.pos;
        let cd_size = self.central.len() as u64;
        let central = std::mem::take(&mut self.central);
        self.w.write_all(&central)?;
        let small = u16::try_from(self.count).ok().filter(|&n| n != u16::MAX);
        if small.is_none() {
            let z64 = self.w.pos;
            let mut r = Vec::with_capacity(76);
            r.extend_from_slice(&ZIP64_EOCD_SIG.to_le_bytes());
            r.extend_from_slice(&44u64.to_le_bytes());
            r.extend_from_slice(&((3u16 << 8) | ZIP64_VERSION).to_le_bytes());
            r.extend_from_slice(&ZIP64_VERSION.to_le_bytes());
            r.extend_from_slice(&[0; 8]); // số đĩa, đĩa chứa thư mục trung tâm
            r.extend_from_slice(&self.count.to_le_bytes());
            r.extend_from_slice(&self.count.to_le_bytes());
            r.extend_from_slice(&cd_size.to_le_bytes());
            r.extend_from_slice(&cd_offset.to_le_bytes());
            r.extend_from_slice(&ZIP64_LOCATOR_SIG.to_le_bytes());
            r.extend_from_slice(&0u32.to_le_bytes());
            r.extend_from_slice(&z64.to_le_bytes());
            r.extend_from_slice(&1u32.to_le_bytes());
            self.w.write_all(&r)?;
        }
        let n = small.unwrap_or(u16::MAX);
        let mut e = Vec::with_capacity(22);
        e.extend_from_slice(&EOCD_SIG.to_le_bytes());
        e.extend_from_slice(&[0; 4]);
        e.extend_from_slice(&n.to_le_bytes());
        e.extend_from_slice(&n.to_le_bytes());
        e.extend_from_slice(&u32_of(cd_size)?.to_le_bytes());
        e.extend_from_slice(&u32_of(cd_offset)?.to_le_bytes());
        e.extend_from_slice(&0u16.to_le_bytes());
        self.w.write_all(&e)?;
        self.w.flush()?;
        Ok(self.w.w)
    }
}

/// Kết thúc mục: số byte nén phải đúng như tiêu đề đã ghi (nguồn đổi giữa hai lượt ⇒ lỗi `InvalidData`).
pub(super) fn end_file<W: Write>(f: FileOut<'_, W>) -> io::Result<()> {
    let FileOut { z, csize, meta } = f;
    let csize = csize + z.def.finish(&mut z.w)?;
    if csize != meta.csize {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "kích thước nén lệch",
        ));
    }
    Ok(())
}

/// CRC + kích thước + kích thước nén của dữ liệu trong bộ nhớ (nạp đúng từng khối như lượt ghi).
pub(super) fn meta_of(data: &[u8]) -> io::Result<Meta> {
    let mut h = Hasher::new();
    for c in data.chunks(super::CHUNK) {
        h.update(c)?;
    }
    h.take()
}

/// Băm lượt 1: CRC-32 + kích thước + kích thước nén. Dùng lại cho nhiều mục ([`Hasher::take`]).
pub(super) struct Hasher {
    crc: crc32fast::Hasher,
    size: u64,
    csize: u64,
    def: Deflater,
}

impl Hasher {
    pub(super) fn new() -> Self {
        Self {
            crc: crc32fast::Hasher::new(),
            size: 0,
            csize: 0,
            def: Deflater::new(),
        }
    }
    pub(super) fn update(&mut self, c: &[u8]) -> io::Result<()> {
        self.crc.update(c);
        self.size += c.len() as u64;
        self.csize += self.def.write(c, &mut Discard)?;
        Ok(())
    }
    /// Kết quả của mục vừa băm; đặt lại cho mục sau.
    pub(super) fn take(&mut self) -> io::Result<Meta> {
        let csize = self.csize + self.def.finish(&mut Discard)?;
        let crc = std::mem::take(&mut self.crc).finalize();
        let size = std::mem::take(&mut self.size);
        self.csize = 0;
        Ok(Meta { crc, size, csize })
    }
}
