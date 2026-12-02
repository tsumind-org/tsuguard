//! Tsu Guard - quyền tệp bí mật trên Windows (S7): nhóm rộng (Everyone, Users, Authenticated Users...) có ĐỌC được
//! tệp/thư mục không, theo DACL của NTFS. Tương đương kiểm `mode & 0o077` trên Unix.
//!
//! Tách hai phần (ADR-0012):
//! - đánh giá DACL thuần ([`broad_readers`]) - không `unsafe`, test được trên mọi nền tảng;
//! - đọc DACL từ hệ thống (`ffi`, chỉ Windows) - nơi DUY NHẤT trong workspace có `unsafe`.
//!
//! Giới hạn đã biết (đủ cho mục đích cảnh báo, không phải kiểm quyền chính xác như `AccessCheck`): chỉ so SID đúng của
//! ACE với danh sách nhóm rộng (không mở rộng thành viên lồng nhau, trừ ACE từ chối cho Everyone áp cho mọi nhóm); bỏ
//! qua ACE kiểu đối tượng/callback/điều kiện.

#[cfg(windows)]
mod ffi;

/// Loại ACE quan tâm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AceKind {
    /// `ACCESS_ALLOWED_ACE_TYPE`.
    Allow,
    /// `ACCESS_DENIED_ACE_TYPE`.
    Deny,
    /// Loại khác (đối tượng, callback, kiểm toán...) - bỏ qua khi đánh giá.
    Other,
}

/// Một ACE đã giải mã.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ace {
    pub kind: AceKind,
    /// `AceFlags` (kế thừa...).
    pub flags: u8,
    /// `ACCESS_MASK`.
    pub mask: u32,
    /// SID dạng chuỗi `S-1-...` (rỗng với [`AceKind::Other`]).
    pub sid: String,
}

/// DACL của một đối tượng.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Dacl {
    /// DACL NULL: Windows cho MỌI người toàn quyền.
    Null,
    /// Danh sách ACE theo đúng thứ tự trong ACL (rỗng = không ai có quyền).
    Entries(Vec<Ace>),
}

/// `INHERIT_ONLY_ACE`: ACE chỉ để kế thừa xuống con, không áp cho chính đối tượng.
const INHERIT_ONLY_ACE: u8 = 0x08;
/// Bit cho phép đọc nội dung: `FILE_READ_DATA` (= `FILE_LIST_DIRECTORY`), `GENERIC_ALL`, `GENERIC_READ`.
const READ_BITS: u32 = 0x0000_0001 | 0x1000_0000 | 0x8000_0000;
const EVERYONE: &str = "S-1-1-0";

/// So một SID dạng chuỗi.
type SidMatch = fn(&str) -> bool;

/// Nhóm rộng: tên hiển thị + cách so SID.
const BROAD: &[(&str, SidMatch)] = &[
    ("Everyone", |s| s == EVERYONE),
    ("Authenticated Users", |s| s == "S-1-5-11"),
    ("Users", |s| s == "S-1-5-32-545"),
    ("Guests", |s| s == "S-1-5-32-546"),
    ("ANONYMOUS LOGON", |s| s == "S-1-5-7"),
    ("INTERACTIVE", |s| s == "S-1-5-4"),
    ("NETWORK", |s| s == "S-1-5-2"),
    ("Domain Users", is_domain_users),
];

/// `S-1-5-21-<miền>-513` (Domain Users / "None" trên máy không vào miền).
fn is_domain_users(sid: &str) -> bool {
    sid.strip_prefix("S-1-5-21-")
        .and_then(|rest| rest.strip_suffix("-513"))
        .is_some_and(|mid| !mid.is_empty() && mid.split('-').all(|p| p.parse::<u32>().is_ok()))
}

/// Tên các nhóm rộng ĐỌC được đối tượng theo DACL (rỗng = chỉ chủ sở hữu/quản trị/SYSTEM...).
///
/// Duyệt ACE theo thứ tự như Windows: ACE đầu tiên khớp SID và chạm bit đọc quyết định (từ chối hay cho phép).
#[must_use]
pub fn broad_readers(dacl: &Dacl) -> Vec<&'static str> {
    let Dacl::Entries(aces) = dacl else {
        return vec!["Everyone (DACL NULL)"];
    };
    let mut out = Vec::new();
    for (name, matches) in BROAD {
        for ace in aces {
            if ace.flags & INHERIT_ONLY_ACE != 0 || ace.mask & READ_BITS == 0 {
                continue;
            }
            match ace.kind {
                AceKind::Deny if matches(&ace.sid) || ace.sid == EVERYONE => break,
                AceKind::Allow if matches(&ace.sid) => {
                    out.push(*name);
                    break;
                }
                _ => {}
            }
        }
    }
    out
}

/// Đọc DACL của tệp/thư mục (theo liên kết tượng trưng như `GetNamedSecurityInfoW`).
///
/// # Errors
/// Không đọc được bảo mật của đối tượng (không tồn tại, không có quyền `READ_CONTROL`...).
#[cfg(windows)]
pub fn read_dacl(path: &std::path::Path) -> std::io::Result<Dacl> {
    ffi::read_dacl(path)
}

/// [`broad_readers`] của [`read_dacl`].
///
/// # Errors
/// Như [`read_dacl`].
#[cfg(windows)]
pub fn broad_readers_of(path: &std::path::Path) -> std::io::Result<Vec<&'static str>> {
    read_dacl(path).map(|d| broad_readers(&d))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ME: &str = "S-1-5-21-1111111111-2222222222-3333333333-1001";

    fn ace(kind: AceKind, sid: &str, mask: u32) -> Ace {
        Ace {
            kind,
            flags: 0,
            mask,
            sid: sid.to_string(),
        }
    }

    #[test]
    fn owner_only_is_clean() {
        let d = Dacl::Entries(vec![
            ace(AceKind::Allow, ME, 0x001F_01FF),
            ace(AceKind::Allow, "S-1-5-18", 0x001F_01FF),
            ace(AceKind::Allow, "S-1-5-32-544", 0x001F_01FF),
        ]);
        assert!(broad_readers(&d).is_empty());
        assert!(broad_readers(&Dacl::Entries(vec![])).is_empty());
    }

    #[test]
    fn null_dacl_means_everyone() {
        assert_eq!(broad_readers(&Dacl::Null), vec!["Everyone (DACL NULL)"]);
    }

    #[test]
    fn default_non_profile_drive_acl_is_flagged() {
        // ACL kế thừa điển hình của `D:\` hay `C:\dev`: Authenticated Users sửa, Users đọc + chạy.
        let d = Dacl::Entries(vec![
            ace(AceKind::Allow, "S-1-5-32-544", 0x001F_01FF),
            ace(AceKind::Allow, "S-1-5-18", 0x001F_01FF),
            ace(AceKind::Allow, "S-1-5-32-545", 0x0012_00A9),
            ace(AceKind::Allow, "S-1-5-11", 0x0013_01BF),
        ]);
        assert_eq!(broad_readers(&d), vec!["Authenticated Users", "Users"]);
    }

    #[test]
    fn generic_rights_count_as_read() {
        let all = Dacl::Entries(vec![ace(AceKind::Allow, EVERYONE, 0x1000_0000)]);
        assert_eq!(broad_readers(&all), vec!["Everyone"]);
        let read = Dacl::Entries(vec![ace(AceKind::Allow, "S-1-5-32-546", 0x8000_0000)]);
        assert_eq!(broad_readers(&read), vec!["Guests"]);
    }

    #[test]
    fn non_read_rights_are_ignored() {
        // Chỉ đọc thuộc tính / quyền đồng bộ: không đọc được nội dung.
        let d = Dacl::Entries(vec![ace(AceKind::Allow, EVERYONE, 0x0010_0080)]);
        assert!(broad_readers(&d).is_empty());
    }

    #[test]
    fn deny_before_allow_wins_and_order_matters() {
        let denied = Dacl::Entries(vec![
            ace(AceKind::Deny, "S-1-5-32-545", 0x0000_0001),
            ace(AceKind::Allow, "S-1-5-32-545", 0x0012_00A9),
        ]);
        assert!(broad_readers(&denied).is_empty());
        let allowed_first = Dacl::Entries(vec![
            ace(AceKind::Allow, "S-1-5-32-545", 0x0012_00A9),
            ace(AceKind::Deny, "S-1-5-32-545", 0x0000_0001),
        ]);
        assert_eq!(broad_readers(&allowed_first), vec!["Users"]);
        // Từ chối Everyone chặn mọi nhóm.
        let deny_all = Dacl::Entries(vec![
            ace(AceKind::Deny, EVERYONE, 0x8000_0000),
            ace(AceKind::Allow, "S-1-5-11", 0x0012_00A9),
        ]);
        assert!(broad_readers(&deny_all).is_empty());
    }

    #[test]
    fn inherit_only_and_other_aces_are_skipped() {
        let mut inherit_only = ace(AceKind::Allow, EVERYONE, 0x0012_00A9);
        inherit_only.flags = INHERIT_ONLY_ACE;
        let d = Dacl::Entries(vec![inherit_only, ace(AceKind::Other, "", 0x0012_00A9)]);
        assert!(broad_readers(&d).is_empty());
    }

    #[test]
    fn domain_users_pattern() {
        assert!(is_domain_users("S-1-5-21-1-2-3-513"));
        assert!(!is_domain_users("S-1-5-21-1-2-3-1001"));
        assert!(!is_domain_users("S-1-5-21--513"));
        assert!(!is_domain_users("S-1-5-21-x-513"));
        assert!(!is_domain_users(ME));
    }
}
