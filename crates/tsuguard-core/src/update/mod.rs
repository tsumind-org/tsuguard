//! Cổng phiên bản + kiểm gói cập nhật (ADR-0013; `APP_INTEGRITY.md` mục 1-2, ADR-0008 bộ quy ước đường E1/E2).
//!
//! Mô-đun này THUẦN, không mạng: CLI tải byte về (chỉ GET tới `UPDATE_HOSTS`) rồi gọi vào đây để quyết. Luật định
//! hình mọi thứ: lỗi mạng, bản kê hỏng, chữ ký sai, phiên bản không đọc được KHÔNG BAO GIỜ khoá người dùng - chỉ bản
//! kê đã qua chữ ký mới khoá. Và với Tsu Guard, "khoá" chỉ là giao diện người dùng: lớp bảo vệ (cổng Git, hook,
//! daemon) KHÔNG BAO GIỜ ngừng vì bản cũ (ADR-0013 mục 4).

pub mod apply;
pub mod jws;
pub mod keys;
pub mod manifest;
pub mod release;
pub mod version;

pub use manifest::{Manifest, Rejected};
pub use version::AppVersion;

/// Mã sản phẩm trong bản kê và trong `X-Tsu-App`.
pub const PRODUCT: &str = "tsuguard";
/// Bản kê chung + chữ ký tách rời (E1). Phục vụ ở tsumind.com (tsudev.com chỉ còn chuyển hướng, mà updater không
/// theo chuyển hướng cho E1).
pub const MANIFEST_URL: &str = "https://tsumind.com/.well-known/tsudev/versions.json";
pub const SIGNATURE_URL: &str = "https://tsumind.com/.well-known/tsudev/versions.json.sig";
/// Trang Release dự phòng khi bản kê không có `url` dùng được.
pub const RELEASES_URL: &str = "https://github.com/tsumind-org/tsuguard/releases/latest";
/// Gốc tải gói (E2): `<gốc>/v<phiên bản>/<tệp>`. GitHub chuyển hướng tới `release-assets.githubusercontent.com`.
pub const DOWNLOAD_BASE: &str = "https://github.com/tsumind-org/tsuguard/releases/download";
/// Miền duy nhất updater được GET, kể cả khi theo chuyển hướng. = `update_hosts` của `network-egress.json` (test giữ
/// hai nơi trùng nhau).
pub const UPDATE_HOSTS: &[&str] = &[
    "tsumind.com",
    "github.com",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
];
/// Header duy nhất gửi kèm E1 (`APP_INTEGRITY.md` I5).
pub const APP_HEADER: &str = "X-Tsu-App";

/// Kênh mà bản đang chạy nhận cập nhật.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    /// Bộ cài từ GitHub Releases (và winget - cùng bộ cài; không phân biệt được từ đường dẫn).
    Github,
    /// `scoop install tsuguard`: Scoop cập nhật, không phải updater.
    Scoop,
}

impl Channel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Github => "github",
            Self::Scoop => "scoop",
        }
    }

    /// Kênh theo đường dẫn tệp thực thi. Scoop cài dưới `...\scoop\apps\tsuguard\`.
    pub fn from_exe_path(path: &str) -> Self {
        let p = path.replace('/', "\\").to_ascii_lowercase();
        if p.contains(&format!("\\scoop\\apps\\{PRODUCT}\\")) {
            Self::Scoop
        } else {
            Self::Github
        }
    }
}

/// Giá trị `X-Tsu-App: tsuguard/<phiên bản>/<kênh>/<nền tảng>`. Không định danh máy/người dùng.
pub fn app_header_value(version: AppVersion, channel: Channel, platform: &str) -> String {
    format!("{PRODUCT}/{version}/{}/{platform}", channel.as_str())
}

/// Kết quả cổng.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Gate {
    /// Cổng không áp: bản tự dựng (phiên bản ngoài khuôn) hoặc bản trong WSL (cập nhật theo gói Windows, ADR-0011).
    NotApplicable(&'static str),
    /// Chưa có bản kê hợp lệ (chưa kiểm, ngoại tuyến, bản đệm hết hạn) - không khoá.
    Unknown,
    /// Bản kê không liệt kê bản mới hơn cho kênh/nền tảng này.
    Current { latest: Option<AppVersion> },
    /// Có bản mới hơn ⇒ khoá giao diện (APP_INTEGRITY I2).
    UpdateRequired {
        current: AppVersion,
        latest: AppVersion,
        url: String,
        /// `k` của `APP_INTEGRITY.md` 2.6: số bản phát hành mới hơn bản đang chạy (≥ 1).
        behind: u32,
    },
}

impl Gate {
    /// Huy hiệu "bản cũ" (`APP_INTEGRITY.md` 2.6). Chỉ có khi cổng khoá - kể cả khoá dính (ADR-0013 2.4: bản kê đã
    /// qua chữ ký vẫn nói có bản mới thì biểu tượng phải nói cùng điều với modal).
    pub fn badge(&self) -> Option<Badge> {
        match self {
            Self::UpdateRequired { behind, .. } => Some(Badge::from_behind(*behind)),
            _ => None,
        }
    }
}

/// Mức huy hiệu chấm than (bộ chung `templates/update-badge/` của bộ quy ước).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Badge {
    /// Chậm đúng 1 bản - vàng.
    Warning,
    /// Chậm ≥ 2 bản - đỏ.
    Critical,
}

impl Badge {
    pub fn from_behind(behind: u32) -> Self {
        if behind >= 2 {
            Self::Critical
        } else {
            Self::Warning
        }
    }

    /// Tên mức = hậu tố tệp của bộ biểu tượng chung (`badge-update-<mức>`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Warning => "warning",
            Self::Critical => "critical",
        }
    }

    /// Nhãn trợ năng bắt buộc, nguyên văn `APP_INTEGRITY.md` 2.6 (tooltip, mục menu, `aria-label`).
    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Self::Warning, Lang::Vi) => "Có phiên bản mới - cần cập nhật",
            (Self::Warning, Lang::En) => "Update available - please update",
            (Self::Critical, Lang::Vi) => "Đã cũ nhiều phiên bản - cần cập nhật ngay",
            (Self::Critical, Lang::En) => "Several versions behind - update now",
        }
    }
}

/// Ngôn ngữ của văn bản bắt buộc (APP_INTEGRITY 2.2, 2.6): tiếng Việt khi hệ thống dùng tiếng Việt, còn lại tiếng Anh.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Vi,
    En,
}

impl Lang {
    /// Từ thẻ ngôn ngữ hệ thống (`vi-VN`, `vi_VN.UTF-8`, `en-US`...). Không đọc được ⇒ tiếng Việt (sản phẩm tiếng Việt).
    pub fn from_tag(tag: Option<&str>) -> Self {
        match tag
            .map(str::trim)
            .filter(|t| !t.is_empty() && *t != "C" && *t != "POSIX")
        {
            None => Self::Vi,
            Some(t) if t.get(..2).is_some_and(|p| p.eq_ignore_ascii_case("vi")) => Self::Vi,
            Some(_) => Self::En,
        }
    }
}

/// `k` (APP_INTEGRITY 2.6): số phần tử của `recent` lớn hơn bản đang chạy. Thiếu `recent` ⇒ 1 (không đoán số bản từ
/// hiệu số phiên bản - khuôn `YY.M.DDNN` là ngày). Luôn ≥ 1 vì `latest` đã lớn hơn bản đang chạy.
fn count_behind(recent: Option<&[String]>, current: AppVersion) -> u32 {
    let n = recent.map_or(0, |list| {
        let mut seen: Vec<AppVersion> = list
            .iter()
            .filter_map(|s| AppVersion::from_manifest(s))
            .filter(|v| *v > current)
            .collect();
        seen.sort_unstable();
        seen.dedup();
        seen.len()
    });
    u32::try_from(n).unwrap_or(u32::MAX).max(1)
}

/// Quyết định cổng từ bản kê đã kiểm (`None` = không có bản kê hợp lệ).
pub fn decide(
    manifest: Option<&Manifest>,
    current: Option<AppVersion>,
    channel: Channel,
    platform: &str,
) -> Gate {
    if platform != "windows" {
        return Gate::NotApplicable(
            "bản trong WSL cập nhật theo gói Windows (tsuguard.exe wsl sync)",
        );
    }
    let Some(current) = current else {
        return Gate::NotApplicable("bản tự dựng (phiên bản ngoài khuôn YY.M.DDNN)");
    };
    let Some(manifest) = manifest else {
        return Gate::Unknown;
    };
    let Some(entry) = manifest.channel(channel.as_str()) else {
        return Gate::Current { latest: None };
    };
    let (latest, url, recent) = match entry.platforms.get(platform) {
        Some(p) if p.paused => return Gate::Current { latest: None },
        Some(p) => (
            p.latest.as_deref(),
            p.url.as_deref().or(entry.url.as_deref()),
            // 2.6: `platforms.<nền tảng>.recent` nếu có, không có ⇒ `recent` cấp kênh.
            p.recent.as_deref().or(entry.recent.as_deref()),
        ),
        None => (
            entry.latest.as_deref(),
            entry.url.as_deref(),
            entry.recent.as_deref(),
        ),
    };
    let Some(latest) = latest.and_then(AppVersion::from_manifest) else {
        return Gate::Current { latest: None };
    };
    if current >= latest {
        return Gate::Current {
            latest: Some(latest),
        };
    }
    let url = url
        .filter(|u| is_trusted_page(u))
        .unwrap_or(RELEASES_URL)
        .to_owned();
    Gate::UpdateRequired {
        current,
        latest,
        url,
        behind: count_behind(recent, current),
    }
}

/// Cổng hiệu lực có **khoá dính** (ADR-0013 mục 2.4 điểm 1): bản kê còn hạn quyết trước; không có bản còn hạn (ngoại
/// tuyến, bản đệm quá `expires_at`) mà bản đệm - đã qua chữ ký, bỏ qua hạn - từng nói có bản mới ⇒ VẪN khoá. Chỉ một bản
/// kê có chữ ký mới hơn (thay bản đệm, `issued_at` không lùi) hoặc chính bản mới cài mới gỡ được khoá. `stale` không bao
/// giờ MỞ cổng: nó chỉ có thể giữ khoá.
pub fn decide_sticky(
    live: Option<&Manifest>,
    stale: Option<&Manifest>,
    current: Option<AppVersion>,
    channel: Channel,
    platform: &str,
) -> Gate {
    if live.is_some() {
        return decide(live, current, channel, platform);
    }
    match decide(stale, current, channel, platform) {
        locked @ Gate::UpdateRequired { .. } => locked,
        _ => decide(None, current, channel, platform),
    }
}

/// Lệnh CLI còn chạy được khi bị khoá (ADR-0013 mục 2.4 điểm 2): cập nhật, gỡ cài đặt, xem/xuất dữ liệu (`history`,
/// `export` - APP_INTEGRITY I6, ADR-0015), trợ giúp/phiên bản - và mọi lớp bảo vệ tự động (`hook`, `daemon`, cầu nối
/// khay `agent ipc-relay`), vì Tsu Guard KHÔNG BAO GIỜ ngừng bảo vệ do bản cũ. Còn lại (quét tay, posture, audit,
/// policy, install, wsl...) từ chối.
pub fn allowed_when_locked(command: &str, sub: Option<&str>) -> bool {
    match command {
        "update" | "uninstall" | "history" | "export" | "hook" | "daemon" | "--version" | "-V"
        | "--help" | "-h" | "help" => true,
        "agent" => sub == Some("ipc-relay"),
        _ => false,
    }
}

/// URL được phép mở cho nút "Cập nhật ngay": https, trang Release của chính repo hoặc trang trên tsumind.com. URL lạ
/// trong bản kê (dù có chữ ký) ⇒ dùng `RELEASES_URL` - không mở URL tuỳ ý.
pub fn is_trusted_page(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    if rest
        .bytes()
        .any(|b| b.is_ascii_control() || b == b' ' || b == b'\\' || b == b'@')
    {
        return false;
    }
    let (host, path) = rest.split_once('/').map_or((rest, ""), |(h, p)| (h, p));
    match host {
        "github.com" => path.starts_with("tsumind-org/tsuguard/releases"),
        "tsumind.com" | "guard.tsumind.com" => true,
        _ => false,
    }
}

/// Miền của một URL https nằm trong `UPDATE_HOSTS`? Dùng cho mọi lần GET và mọi bước chuyển hướng.
pub fn is_update_url(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    // Không userinfo, không cổng lạ, không chữ hoa đánh lừa.
    UPDATE_HOSTS.contains(&host)
}

/// Nội dung modal khoá NGUYÊN VĂN (APP_INTEGRITY 2.2): tiêu đề, thân, hai nút - không thêm nút nào.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockText {
    pub title: &'static str,
    pub body: String,
    /// Nút chính.
    pub update_now: &'static str,
    /// Nút phụ (I6: không bao giờ giam dữ liệu để ép cập nhật).
    pub export: &'static str,
}

/// Văn bản khoá theo ngôn ngữ; `current`/`latest` là chuỗi phiên bản như CLI in ra.
pub fn lock_text_in(lang: Lang, current: &str, latest: &str) -> LockText {
    match lang {
        Lang::Vi => LockText {
            title: "Cần cập nhật ứng dụng",
            body: format!(
                "Đã có phiên bản {latest}. Để bảo vệ an toàn cho bạn và hệ thống, phiên bản {current} không còn được sử \
                 dụng. Vui lòng cập nhật lên phiên bản mới nhất."
            ),
            update_now: "Cập nhật ngay",
            export: "Xuất dữ liệu",
        },
        Lang::En => LockText {
            title: "Update required",
            body: format!(
                "Version {latest} is available. To keep you and the system safe, version {current} can no longer be \
                 used. Please update to the latest version."
            ),
            update_now: "Update now",
            export: "Export data",
        },
    }
}

/// Nội dung khoá nguyên văn - tiếng Việt (CLI).
pub fn lock_text(current: AppVersion, latest: AppVersion) -> (&'static str, String) {
    let t = lock_text_in(Lang::Vi, &current.to_string(), &latest.to_string());
    (t.title, t.body)
}

#[cfg(test)]
mod tests {
    use super::manifest::{ChannelEntry, PlatformEntry};
    use super::*;
    use std::collections::BTreeMap;

    fn v(s: &str) -> Option<AppVersion> {
        AppVersion::from_semver(s)
    }

    fn manifest(entry: ChannelEntry) -> Manifest {
        Manifest {
            issued_at: 0,
            expires_at: 1,
            channels: BTreeMap::from([("github".to_owned(), entry)]),
        }
    }

    fn chan(latest: &str) -> ChannelEntry {
        ChannelEntry {
            latest: Some(latest.into()),
            ..Default::default()
        }
    }

    #[test]
    fn co_ban_moi_thi_khoa_cung_hoac_moi_hon_thi_khong() {
        let m = manifest(chan("26.12.0201"));
        let gate = decide(Some(&m), v("26.12.101"), Channel::Github, "windows");
        assert!(
            matches!(gate, Gate::UpdateRequired { ref url, .. } if url == RELEASES_URL),
            "{gate:?}"
        );
        assert!(matches!(
            decide(Some(&m), v("26.12.201"), Channel::Github, "windows"),
            Gate::Current { .. }
        ));
        assert!(matches!(
            decide(Some(&m), v("26.12.301"), Channel::Github, "windows"),
            Gate::Current { .. }
        ));
        // Bản thử cùng số cũ hơn bản chính ⇒ khoá.
        assert!(matches!(
            decide(Some(&m), v("26.12.201-rc.1"), Channel::Github, "windows"),
            Gate::UpdateRequired { .. }
        ));
    }

    #[test]
    fn khong_ban_ke_tu_dung_wsl_kenh_khac_deu_khong_khoa() {
        let m = manifest(chan("26.12.0201"));
        assert_eq!(
            decide(None, v("26.12.101"), Channel::Github, "windows"),
            Gate::Unknown
        );
        assert!(matches!(
            decide(Some(&m), v("0.1.0"), Channel::Github, "windows"),
            Gate::NotApplicable(_)
        ));
        assert!(matches!(
            decide(Some(&m), v("26.12.101"), Channel::Github, "linux"),
            Gate::NotApplicable(_)
        ));
        // Chốt chặn theo kênh: `latest` mới ở github không khoá bản scoop.
        assert_eq!(
            decide(Some(&m), v("26.12.101"), Channel::Scoop, "windows"),
            Gate::Current { latest: None }
        );
        // `latest` lạ ⇒ không khoá.
        let odd = manifest(chan("99.99.9999-x"));
        assert_eq!(
            decide(Some(&odd), v("26.12.101"), Channel::Github, "windows"),
            Gate::Current { latest: None }
        );
    }

    #[test]
    fn nen_tang_rieng_paused_va_url_loc() {
        let mut entry = chan("26.12.0101");
        entry.url = Some("https://evil.example/x".into());
        entry.platforms.insert(
            "windows".into(),
            PlatformEntry {
                latest: Some("26.12.0301".into()),
                url: Some(
                    "https://github.com/tsumind-org/tsuguard/releases/tag/v26.12.0301".into(),
                ),
                paused: false,
                recent: None,
            },
        );
        let m = manifest(entry.clone());
        let gate = decide(Some(&m), v("26.12.201"), Channel::Github, "windows");
        assert!(
            matches!(gate, Gate::UpdateRequired { ref url, .. } if url.ends_with("/tag/v26.12.0301")),
            "{gate:?}"
        );
        // Nền tảng paused ⇒ không khoá dù latest kênh mới hơn.
        if let Some(p) = entry.platforms.get_mut("windows") {
            p.paused = true;
        }
        let m = manifest(entry.clone());
        assert_eq!(
            decide(Some(&m), v("26.11.101"), Channel::Github, "windows"),
            Gate::Current { latest: None }
        );
        // Thiếu platforms.windows ⇒ latest kênh; url lạ ⇒ RELEASES_URL.
        entry.platforms.clear();
        let gate = decide(
            Some(&manifest(entry)),
            v("26.11.101"),
            Channel::Github,
            "windows",
        );
        assert!(
            matches!(gate, Gate::UpdateRequired { ref url, .. } if url == RELEASES_URL),
            "{gate:?}"
        );
    }

    fn behind(gate: &Gate) -> Option<u32> {
        match gate {
            Gate::UpdateRequired { behind, .. } => Some(*behind),
            _ => None,
        }
    }

    /// Bốn ca bắt buộc của `APP_INTEGRITY.md` 2.6 (khai ở `app-integrity.json` `update_gate.badge.test`).
    #[test]
    fn huy_hieu_k0_khong_k1_vang_k2_do_thieu_recent_vang() {
        let recent = |list: &[&str]| Some(list.iter().map(|s| (*s).to_owned()).collect());
        let mut entry = chan("26.12.1501");
        entry.recent = recent(&["26.12.1501", "26.12.0101", "26.11.2501"]);
        let m = manifest(entry.clone());
        let at = |cur: &str| decide(Some(&m), v(cur), Channel::Github, "windows");
        // k = 0: đang chạy bản mới nhất ⇒ không huy hiệu.
        assert_eq!(at("26.12.1501").badge(), None);
        // k = 1 ⇒ vàng.
        let g = at("26.12.101");
        assert_eq!((behind(&g), g.badge()), (Some(1), Some(Badge::Warning)));
        // k = 2 ⇒ đỏ; k = 3 (cũ hơn mọi mục) ⇒ đỏ.
        let g = at("26.11.2501");
        assert_eq!((behind(&g), g.badge()), (Some(2), Some(Badge::Critical)));
        let g = at("26.10.101");
        assert_eq!((behind(&g), g.badge()), (Some(3), Some(Badge::Critical)));
        // Thiếu `recent` ⇒ vàng dù cách xa (không đoán theo hiệu số).
        let bare = manifest(chan("26.12.1501"));
        let g = decide(Some(&bare), v("25.1.101"), Channel::Github, "windows");
        assert_eq!((behind(&g), g.badge()), (Some(1), Some(Badge::Warning)));
        // `platforms.windows.recent` thắng `recent` cấp kênh; mục lặp/lạ không được đếm thêm.
        entry.platforms.insert(
            "windows".into(),
            PlatformEntry {
                latest: Some("26.12.1501".into()),
                recent: recent(&["26.12.1501", "26.12.1501", "rác"]),
                ..Default::default()
            },
        );
        let g = decide(
            Some(&manifest(entry)),
            v("26.10.101"),
            Channel::Github,
            "windows",
        );
        assert_eq!((behind(&g), g.badge()), (Some(1), Some(Badge::Warning)));
        // Khoá dính (bản kê hết hạn) vẫn mang huy hiệu như modal.
        let g = decide_sticky(None, Some(&m), v("26.11.2501"), Channel::Github, "windows");
        assert_eq!(g.badge(), Some(Badge::Critical));
        // Không bản kê ⇒ không biết ⇒ không huy hiệu.
        assert_eq!(
            decide(None, v("26.11.2501"), Channel::Github, "windows").badge(),
            None
        );
    }

    #[test]
    fn nhan_tro_nang_nguyen_van_va_ngon_ngu() {
        assert_eq!(
            Badge::Warning.label(Lang::Vi),
            "Có phiên bản mới - cần cập nhật"
        );
        assert_eq!(
            Badge::Critical.label(Lang::En),
            "Several versions behind - update now"
        );
        assert_eq!(Lang::from_tag(Some("vi-VN")), Lang::Vi);
        assert_eq!(Lang::from_tag(Some("vi_VN.UTF-8")), Lang::Vi);
        assert_eq!(Lang::from_tag(Some("en-US")), Lang::En);
        assert_eq!(Lang::from_tag(Some("C")), Lang::Vi);
        assert_eq!(Lang::from_tag(None), Lang::Vi);
    }

    #[test]
    fn loc_url_va_mien_cap_nhat() {
        assert!(is_trusted_page(
            "https://github.com/tsumind-org/tsuguard/releases/latest"
        ));
        assert!(is_trusted_page("https://guard.tsumind.com/tai"));
        for bad in [
            "http://github.com/tsumind-org/tsuguard/releases",
            "https://github.com/tsumind-org/khac/releases",
            "https://github.com.evil.example/tsumind-org/tsuguard/releases",
            "https://user@github.com/tsumind-org/tsuguard/releases",
            "https://evil.example/https://github.com/tsumind-org/tsuguard/releases",
            "javascript:alert(1)",
        ] {
            assert!(!is_trusted_page(bad), "{bad}");
        }
        assert!(is_update_url(MANIFEST_URL));
        assert!(is_update_url(
            "https://release-assets.githubusercontent.com/github-production-release-asset/1/x?a=b"
        ));
        for bad in [
            "http://tsumind.com/x",
            "https://tsumind.com.evil.example/",
            "https://a@tsumind.com/",
            "https://tsumind.com:444/",
            "https://TSUMIND.COM/",
            "https://evil.example/?tsumind.com",
        ] {
            assert!(!is_update_url(bad), "{bad}");
        }
    }

    #[test]
    fn header_chi_san_pham_phien_ban_kenh_nen_tang() {
        let h = app_header_value(
            AppVersion::from_semver("26.12.101").unwrap_or_else(|| unreachable!()),
            Channel::Scoop,
            "windows",
        );
        assert_eq!(h, "tsuguard/26.12.0101/scoop/windows");
        assert_eq!(
            Channel::from_exe_path(r"C:\Users\a\scoop\apps\tsuguard\current\tsuguard.exe"),
            Channel::Scoop
        );
        assert_eq!(
            Channel::from_exe_path(r"C:\Users\a\AppData\Local\Programs\TsuGuard\tsuguard.exe"),
            Channel::Github
        );
    }

    #[test]
    fn khoa_dinh_khi_ban_ke_het_han_chi_giu_khoa_khong_mo() {
        let newer = manifest(chan("26.12.0201"));
        let same = manifest(chan("26.12.0101"));
        let cur = v("26.12.101");
        // Ngoại tuyến, bản đệm hết hạn từng nói có bản mới ⇒ vẫn khoá.
        assert!(matches!(
            decide_sticky(None, Some(&newer), cur, Channel::Github, "windows"),
            Gate::UpdateRequired { .. }
        ));
        // Bản đệm hết hạn nói "đang mới nhất" ⇒ Unknown (không dùng bản hết hạn để khẳng định).
        assert_eq!(
            decide_sticky(None, Some(&same), cur, Channel::Github, "windows"),
            Gate::Unknown
        );
        // Bản còn hạn luôn thắng.
        assert!(matches!(
            decide_sticky(Some(&same), Some(&newer), cur, Channel::Github, "windows"),
            Gate::Current { .. }
        ));
        // Đã cài bản mới ⇒ hết khoá; bản tự dựng/WSL không bao giờ khoá.
        assert!(matches!(
            decide_sticky(
                None,
                Some(&newer),
                v("26.12.201"),
                Channel::Github,
                "windows"
            ),
            Gate::Unknown
        ));
        assert!(matches!(
            decide_sticky(None, Some(&newer), v("0.1.0"), Channel::Github, "windows"),
            Gate::NotApplicable(_)
        ));
    }

    #[test]
    fn lenh_duoc_phep_khi_khoa_gom_bao_ve_va_xuat_du_lieu() {
        for (c, s) in [
            ("update", None),
            ("uninstall", None),
            ("history", None),
            ("export", None),
            ("hook", Some("git")),
            ("daemon", None),
            ("agent", Some("ipc-relay")),
            ("--version", None),
            ("help", None),
        ] {
            assert!(allowed_when_locked(c, s), "{c}");
        }
        for (c, s) in [
            ("scan", None),
            ("posture", None),
            ("audit", None),
            ("hygiene", None),
            ("policy", None),
            ("install", None),
            ("wsl", Some("sync")),
            ("shell", None),
            ("agent", Some("status")),
        ] {
            assert!(!allowed_when_locked(c, s), "{c}");
        }
    }

    #[test]
    fn update_hosts_trung_network_egress_json() -> Result<(), String> {
        let text = include_str!("../../../../network-egress.json");
        let json: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let hosts: Vec<&str> = json["update_hosts"]
            .as_array()
            .ok_or("thiếu update_hosts")?
            .iter()
            .filter_map(|h| h.as_str())
            .collect();
        let mut a = hosts.clone();
        a.sort_unstable();
        let mut b = UPDATE_HOSTS.to_vec();
        b.sort_unstable();
        assert_eq!(a, b);
        Ok(())
    }

    /// Văn bản khoá phải KHỚP NGUYÊN VĂN bảng APP_INTEGRITY 2.2 của bộ quy ước (đọc tệp `.standards/` lúc test).
    #[test]
    fn van_ban_khoa_khop_nguyen_van_bo_quy_uoc() -> Result<(), Box<dyn std::error::Error>> {
        // Nhúng lúc dựng: `scripts/test-windows.sh` chạy bản dựng chéo trên Windows gốc, không đọc được đường dẫn Linux.
        let doc = include_str!("../../../../.standards/docs/APP_INTEGRITY.md");
        let start = doc.find("### 2.2.").ok_or("thiếu mục 2.2")?;
        let end = doc[start..].find("### 2.3.").ok_or("thiếu mục 2.3")? + start;
        let row = |label: &str| -> Result<(String, String), String> {
            let line = doc[start..end]
                .lines()
                .map(str::trim)
                .find(|l| l.starts_with(&format!("| {label} |")))
                .ok_or(format!("thiếu dòng {label}"))?;
            let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
            match cells.as_slice() {
                [_, vi, en] => Ok(((*vi).to_owned(), (*en).to_owned())),
                _ => Err(format!("dòng {label} sai khuôn")),
            }
        };
        let sub = |s: &str| {
            s.replace("{mới}", "26.12.1501")
                .replace("{cũ}", "26.12.0101")
        };
        let vi = lock_text_in(Lang::Vi, "26.12.0101", "26.12.1501");
        let en = lock_text_in(Lang::En, "26.12.0101", "26.12.1501");
        for (label, got_vi, got_en) in [
            ("Tiêu đề", vi.title.to_owned(), en.title.to_owned()),
            ("Thân", vi.body.clone(), en.body.clone()),
            (
                "Nút chính",
                vi.update_now.to_owned(),
                en.update_now.to_owned(),
            ),
            ("Nút phụ", vi.export.to_owned(), en.export.to_owned()),
        ] {
            let (want_vi, want_en) = row(label)?;
            assert_eq!(got_vi, sub(&want_vi), "{label} vi");
            assert_eq!(got_en, sub(&want_en), "{label} en");
        }
        // Bản CLI (tiếng Việt) là cùng một văn bản.
        let (t, b) = lock_text(
            AppVersion::from_manifest("26.12.0101").ok_or("phiên bản")?,
            AppVersion::from_manifest("26.12.1501").ok_or("phiên bản")?,
        );
        assert_eq!((t, b), (vi.title, vi.body));
        Ok(())
    }
}
