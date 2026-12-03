//! FFI đọc DACL qua `GetNamedSecurityInfoW` (advapi32). Mô-đun DUY NHẤT của workspace được dùng `unsafe` (ADR-0012):
//! mỗi khối một thao tác không an toàn + chú thích `// SAFETY:`; mọi bộ nhớ do hệ thống cấp phát được giải phóng qua
//! [`LocalBox`] (kể cả khi trả lỗi giữa chừng). Không ghi, không đổi ACL - chỉ đọc.
#![allow(unsafe_code)]

use std::ffi::c_void;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr::null_mut;

use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::Security::Authorization::{
    ConvertSidToStringSidW, GetNamedSecurityInfoW, SE_FILE_OBJECT,
};
use windows_sys::Win32::Security::{
    ACCESS_ALLOWED_ACE, ACE_HEADER, ACL, ACL_SIZE_INFORMATION, AclSizeInformation,
    DACL_SECURITY_INFORMATION, GetAce, GetAclInformation, IsValidSid, PSECURITY_DESCRIPTOR,
};

use crate::{Ace, AceKind, Dacl};

/// `ACCESS_ALLOWED_ACE_TYPE` / `ACCESS_DENIED_ACE_TYPE` (winnt.h) - hai loại có cùng bố cục `ACCESS_ALLOWED_ACE`.
const ALLOWED: u8 = 0;
const DENIED: u8 = 1;
/// SID chuỗi dài nhất hợp lệ cỡ 184 ký tự; chặn trên để vòng đếm độ dài không chạy vô hạn.
const MAX_SID_CHARS: usize = 256;

/// Bộ nhớ `LocalAlloc` do API trả về; giải phóng khi rơi khỏi phạm vi.
struct LocalBox(*mut c_void);

impl Drop for LocalBox {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: con trỏ do API hệ thống cấp bằng LocalAlloc (tài liệu GetNamedSecurityInfoW /
            // ConvertSidToStringSidW yêu cầu LocalFree), chỉ giải phóng đúng một lần ở đây.
            unsafe { LocalFree(self.0) };
        }
    }
}

pub(crate) fn read_dacl(path: &Path) -> io::Result<Dacl> {
    let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    if wide.contains(&0) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "đường dẫn chứa ký tự NUL",
        ));
    }
    wide.push(0);

    let mut dacl: *mut ACL = null_mut();
    let mut sd: PSECURITY_DESCRIPTOR = null_mut();
    // SAFETY: `wide` là UTF-16 kết thúc NUL, sống tới hết lời gọi; con trỏ ra trỏ tới biến cục bộ hợp lệ; không yêu cầu
    // owner/group/SACL nên truyền null cho chúng (được tài liệu cho phép).
    let err = unsafe {
        GetNamedSecurityInfoW(
            wide.as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            &mut dacl,
            null_mut(),
            &mut sd,
        )
    };
    let _sd = LocalBox(sd);
    if err != 0 {
        return Err(io::Error::from_raw_os_error(err.cast_signed()));
    }
    if dacl.is_null() {
        return Ok(Dacl::Null);
    }

    let mut info = ACL_SIZE_INFORMATION::default();
    // SAFETY: `dacl` trỏ vào bộ mô tả bảo mật `_sd` còn sống; `info` đúng kiểu + kích thước của lớp AclSizeInformation.
    let ok = unsafe {
        GetAclInformation(
            dacl,
            (&raw mut info).cast(),
            u32::try_from(size_of::<ACL_SIZE_INFORMATION>()).unwrap_or(u32::MAX),
            AclSizeInformation,
        )
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }

    let mut aces = Vec::with_capacity(usize::try_from(info.AceCount).unwrap_or(0).min(1024));
    for index in 0..info.AceCount {
        aces.push(read_ace(dacl, index)?);
    }
    Ok(Dacl::Entries(aces))
}

fn read_ace(dacl: *const ACL, index: u32) -> io::Result<Ace> {
    let mut raw: *mut c_void = null_mut();
    // SAFETY: `dacl` hợp lệ (người gọi giữ bộ mô tả sống); `index` < AceCount; `raw` là biến cục bộ.
    if unsafe { GetAce(dacl, index, &mut raw) } == 0 || raw.is_null() {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: GetAce trả con trỏ tới một ACE nằm trọn trong ACL; mọi ACE bắt đầu bằng ACE_HEADER. Đọc không căn hàng
    // để không giả định căn lề.
    let header = unsafe { raw.cast::<ACE_HEADER>().read_unaligned() };
    let kind = match header.AceType {
        ALLOWED => AceKind::Allow,
        DENIED => AceKind::Deny,
        _ => AceKind::Other,
    };
    if kind == AceKind::Other {
        return Ok(Ace {
            kind,
            flags: header.AceFlags,
            mask: 0,
            sid: String::new(),
        });
    }
    if usize::from(header.AceSize) < size_of::<ACCESS_ALLOWED_ACE>() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "ACE ngắn hơn cấu trúc",
        ));
    }
    // SAFETY: loại cho phép/từ chối có bố cục ACCESS_ALLOWED_ACE (ACCESS_DENIED_ACE giống hệt) và AceSize vừa kiểm đủ.
    let ace = unsafe { raw.cast::<ACCESS_ALLOWED_ACE>().read_unaligned() };
    // SID bắt đầu tại trường `SidStart`, vẫn trong phạm vi AceSize của ACE.
    let sid = raw
        .cast::<u8>()
        .wrapping_add(std::mem::offset_of!(ACCESS_ALLOWED_ACE, SidStart))
        .cast::<c_void>();
    Ok(Ace {
        kind,
        flags: header.AceFlags,
        mask: ace.Mask,
        sid: sid_to_string(sid)?,
    })
}

fn sid_to_string(sid: *mut c_void) -> io::Result<String> {
    // SAFETY: `sid` trỏ vào vùng SID trong một ACE hợp lệ của ACL hệ thống trả; IsValidSid chỉ đọc cấu trúc SID.
    if unsafe { IsValidSid(sid) } == 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "SID không hợp lệ trong ACE",
        ));
    }
    let mut text: *mut u16 = null_mut();
    // SAFETY: `sid` đã được IsValidSid xác nhận; `text` là biến cục bộ nhận chuỗi do hệ thống cấp (LocalBox giải phóng).
    if unsafe { ConvertSidToStringSidW(sid, &mut text) } == 0 || text.is_null() {
        return Err(io::Error::last_os_error());
    }
    let _text = LocalBox(text.cast());
    let mut len = 0;
    while len < MAX_SID_CHARS {
        // SAFETY: chuỗi do ConvertSidToStringSidW cấp kết thúc NUL; đọc dừng ở NUL đầu tiên (hoặc chặn trên), không
        // vượt quá ký tự kết thúc.
        if unsafe { text.wrapping_add(len).read() } == 0 {
            break;
        }
        len += 1;
    }
    if len == MAX_SID_CHARS {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "chuỗi SID quá dài",
        ));
    }
    // SAFETY: `len` ký tự đầu đã được đọc ở trên và đều nằm trước NUL kết thúc; vùng nhớ sống tới hết `_text`.
    let chars = unsafe { std::slice::from_raw_parts(text, len) };
    Ok(String::from_utf16_lossy(chars))
}
