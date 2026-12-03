//! Phiên bản sản phẩm `YY.M.DDNN` (bộ quy ước `VERSIONING.md` mục 2) và thứ tự so sánh của updater (ADR-0013).
//!
//! Hai nguồn, hai mức nghiêm: phiên bản của chính bản dựng (Cargo semver, Cargo bỏ số 0 đầu nên `26.12.0101` thành
//! `26.12.101`, có thể kèm `-beta.N`/`-rc.N`) và `latest` trong bản kê (luôn đúng khuôn `YY.M.DDNN`, không hậu tố).
//! Chuỗi nào không đọc được ⇒ `None`: bản tự dựng (`0.1.0`) không bị cổng phiên bản áp, và một `latest` lạ không bao
//! giờ khoá người dùng.

use std::cmp::Ordering;
use std::fmt;

/// Loại bản thử. `beta` < `rc` < bản chính thức cùng số.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PreKind {
    Beta,
    Rc,
}

/// Một phiên bản so sánh được.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppVersion {
    yy: u8,
    m: u8,
    /// `DD * 100 + NN`.
    ddnn: u16,
    /// `None` = bản chính thức.
    pre: Option<(PreKind, u32)>,
}

impl AppVersion {
    fn new(yy: u32, m: u32, ddnn: u32, pre: Option<(PreKind, u32)>) -> Option<Self> {
        let (dd, nn) = (ddnn / 100, ddnn % 100);
        if yy > 99 || !(1..=12).contains(&m) || !(1..=31).contains(&dd) || nn == 0 || ddnn > 3199 {
            return None;
        }
        Some(Self {
            yy: u8::try_from(yy).ok()?,
            m: u8::try_from(m).ok()?,
            ddnn: u16::try_from(ddnn).ok()?,
            pre,
        })
    }

    /// Phiên bản của bản dựng (`env!("CARGO_PKG_VERSION")`): `26.12.101`, `26.12.101-beta.2`, `26.12.101-rc.1`.
    pub fn from_semver(s: &str) -> Option<Self> {
        let s = s.trim();
        let (base, pre) = match s.split_once('-') {
            None => (s, None),
            Some((base, suffix)) => (base, Some(parse_pre(suffix)?)),
        };
        let [yy, m, ddnn] = numbers(base, false)?;
        Self::new(yy, m, ddnn, pre)
    }

    /// `latest` trong bản kê: đúng khuôn `YY.M.DDNN` (YY 2 chữ số, M không số 0 đầu, DDNN 4 chữ số), không hậu tố.
    pub fn from_manifest(s: &str) -> Option<Self> {
        let parts: Vec<&str> = s.split('.').collect();
        let [yy, m, ddnn] = parts.as_slice() else {
            return None;
        };
        if yy.len() != 2 || m.is_empty() || m.len() > 2 || m.starts_with('0') || ddnn.len() != 4 {
            return None;
        }
        let [yy, m, ddnn] = numbers(s, true)?;
        Self::new(yy, m, ddnn, None)
    }

    /// Bản thử?
    pub fn is_prerelease(self) -> bool {
        self.pre.is_some()
    }
}

/// Ba số không dấu, chỉ chữ số ASCII. `strict` = cho phép số 0 đầu (khuôn bản kê đã kiểm độ dài riêng).
fn numbers(s: &str, strict: bool) -> Option<[u32; 3]> {
    let mut out = [0u32; 3];
    let mut parts = s.split('.');
    for slot in &mut out {
        let p = parts.next()?;
        if p.is_empty() || p.len() > 4 || !p.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        // Semver cấm số 0 đầu; Cargo đã chuẩn hoá nên gặp là chuỗi lạ.
        if !strict && p.len() > 1 && p.starts_with('0') {
            return None;
        }
        *slot = p.parse().ok()?;
    }
    parts.next().is_none().then_some(out)
}

fn parse_pre(suffix: &str) -> Option<(PreKind, u32)> {
    let (kind, n) = suffix.split_once('.')?;
    let kind = match kind {
        "beta" => PreKind::Beta,
        "rc" => PreKind::Rc,
        _ => return None,
    };
    if n.is_empty() || n.len() > 6 || !n.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some((kind, n.parse().ok()?))
}

impl Ord for AppVersion {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.yy, self.m, self.ddnn)
            .cmp(&(other.yy, other.m, other.ddnn))
            .then_with(|| match (self.pre, other.pre) {
                (None, None) => Ordering::Equal,
                (None, Some(_)) => Ordering::Greater,
                (Some(_), None) => Ordering::Less,
                (Some(a), Some(b)) => a.cmp(&b),
            })
    }
}

impl PartialOrd for AppVersion {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Dạng hiện cho người dùng và tên thẻ/tệp: `26.12.0101`, `26.12.0101-beta.2` (`VERSIONING.md` 2.5).
impl fmt::Display for AppVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}.{}.{:04}", self.yy, self.m, self.ddnn)?;
        match self.pre {
            None => Ok(()),
            Some((PreKind::Beta, n)) => write!(f, "-beta.{n}"),
            Some((PreKind::Rc, n)) => write!(f, "-rc.{n}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sv(s: &str) -> AppVersion {
        AppVersion::from_semver(s).unwrap_or_else(|| panic!("{s} phải đọc được"))
    }

    #[test]
    fn cargo_semver_va_khuon_ban_ke_cung_mot_phien_ban() {
        assert_eq!(
            Some(sv("26.12.101")),
            AppVersion::from_manifest("26.12.0101")
        );
        assert_eq!(sv("26.12.101").to_string(), "26.12.0101");
        assert_eq!(sv("26.1.3102-rc.3").to_string(), "26.1.3102-rc.3");
    }

    #[test]
    fn thu_tu_theo_thoi_gian_ban_thu_cu_hon_ban_chinh() {
        assert!(sv("26.12.101") < sv("26.12.102"));
        assert!(sv("26.9.3001") < sv("26.10.101"));
        assert!(sv("26.12.3101") < sv("27.1.101"));
        assert!(sv("26.12.101-beta.9") < sv("26.12.101-rc.1"));
        assert!(sv("26.12.101-rc.1") < sv("26.12.101"));
        assert!(sv("26.12.101-beta.2") > sv("26.12.101-beta.1"));
        assert!(sv("26.11.3099") < sv("26.12.101-beta.1"));
    }

    #[test]
    fn ban_tu_dung_va_chuoi_la_khong_doc() {
        for s in [
            "0.1.0",
            "",
            "26.12",
            "26.13.101",
            "26.12.3201",
            "26.12.100",
            "26.12.0101",
            "26.12.101-alpha.1",
            "26.12.101-beta",
            "26.12.101+meta",
            "v26.12.101",
            "026.12.101",
            "26.12.101.0",
            "26.12.1o1",
        ] {
            assert_eq!(AppVersion::from_semver(s), None, "{s}");
        }
        for s in [
            "26.12.101",
            "26.012.0101",
            "2026.12.0101",
            "26.12.0101-beta.1",
            " 26.12.0101",
            "26.0.0101",
            "26.12.0100",
            "26.12.3201",
            "6.12.0101",
        ] {
            assert_eq!(AppVersion::from_manifest(s), None, "{s}");
        }
    }
}
