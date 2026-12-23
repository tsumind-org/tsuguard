//! Lối ra ngoài app (MO_NGOAI_APP.md mục 3-4, HD-0105, HD-0248): danh sách trắng GHIM TRONG MÃ, kiểm chuỗi gốc rồi
//! phân tích, mở đúng chuỗi đã tuần tự hoá lại. Giao diện chỉ gọi lệnh `open_external`; không có quyền `opener` rộng.
//!
//! Đích hợp lệ (chỉ `https`, không thông tin đăng nhập, cổng 443, không IDN):
//! - `tsumind.com` và `*.tsumind.com` (so theo nhãn, không so chuỗi con);
//! - trang thu hồi khoá của nhà cung cấp, ghim từng cặp máy chủ + đường dẫn ([`PROVIDER_PAGES`]) - khớp đúng bảng
//!   `tsuguard_agent::revoke` (có test đối chiếu để hai bảng không lệch nhau).

use url::{Host, Url};

/// (máy chủ, tiền tố đường dẫn) của trang hướng dẫn thu hồi khoá. Thêm nhà cung cấp ở `revoke.rs` ⇒ thêm vào đây.
const PROVIDER_PAGES: &[(&str, &str)] = &[
    ("github.com", "/settings/tokens"),
    ("gitlab.com", "/-/user_settings/personal_access_tokens"),
    ("console.aws.amazon.com", "/iam/home"),
    ("console.cloud.google.com", "/apis/credentials"),
    ("portal.azure.com", "/"),
    ("platform.openai.com", "/api-keys"),
    ("console.anthropic.com", "/settings/keys"),
    ("dashboard.stripe.com", "/apikeys"),
    ("api.slack.com", "/apps"),
    ("dash.cloudflare.com", "/profile/api-tokens"),
    ("docs.npmjs.com", "/revoking-access-tokens"),
    ("pypi.org", "/manage/account/token/"),
    ("huggingface.co", "/settings/tokens"),
    ("cloud.digitalocean.com", "/account/api/tokens"),
    ("app.sendgrid.com", "/settings/api_keys"),
    ("console.twilio.com", "/"),
    ("core.telegram.org", "/bots/features"),
    ("discord.com", "/developers/applications"),
    ("dashboard.heroku.com", "/account/applications"),
    ("help.shopify.com", "/en/manual/apps/app-types/custom-apps"),
];

/// Kiểm một URL; hợp lệ ⇒ trả chuỗi ĐÃ TUẦN TỰ HOÁ LẠI từ đối tượng đã phân tích (đây mới là thứ được mở).
pub fn check(raw: &str) -> Option<String> {
    // 1. Chuỗi gốc: ký tự điều khiển, khoảng trắng, `\`, ngoài ASCII ⇒ trượt.
    if raw
        .chars()
        .any(|c| c.is_control() || c.is_whitespace() || c == '\\' || !c.is_ascii())
    {
        return None;
    }
    // `%` trong authority (giữa `//` và `/`, `?`, `#` đầu tiên) ⇒ trượt; `@` ở đó = có thông tin đăng nhập.
    let after = raw.split_once("//")?.1;
    let authority = after.split(['/', '?', '#']).next().unwrap_or("");
    if authority.contains('%') || authority.contains('@') {
        return None;
    }
    // Đường dẫn: `..`, `%2e`, `%2f`, `%5c` ⇒ trượt (kiểm trên chuỗi gốc, trước khi thư viện chuẩn hoá).
    let lower = raw.to_ascii_lowercase();
    if lower.contains("..")
        || lower.contains("%2e")
        || lower.contains("%2f")
        || lower.contains("%5c")
    {
        return None;
    }

    let url = Url::parse(raw).ok()?;
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some_and(|p| p != 443)
    {
        return None;
    }
    let Some(Host::Domain(host)) = url.host() else {
        return None;
    };
    // Host đã chữ thường; kết thúc bằng `.` hoặc nhãn `xn--` ⇒ trượt.
    if host.ends_with('.')
        || host
            .split('.')
            .any(|label| label.is_empty() || label.starts_with("xn--"))
    {
        return None;
    }
    let path = url.path();
    let ok = host_is_tsumind(host)
        || PROVIDER_PAGES
            .iter()
            .any(|(h, p)| *h == host && path_under(path, p));
    ok.then(|| url.as_str().to_owned())
}

/// `path` bằng `prefix` hoặc nằm dưới nó theo ranh giới `/` (`/apps` khớp `/apps/x`, không khớp `/appsx`).
fn path_under(path: &str, prefix: &str) -> bool {
    path.strip_prefix(prefix)
        .is_some_and(|rest| rest.is_empty() || prefix.ends_with('/') || rest.starts_with('/'))
}

/// `tsumind.com` hoặc đúng một hay nhiều nhãn đứng trước `.tsumind.com`.
fn host_is_tsumind(host: &str) -> bool {
    host == "tsumind.com"
        || host
            .strip_suffix(".tsumind.com")
            .is_some_and(|rest| !rest.is_empty())
}

/// Tên miền để in đậm trong modal (đã kiểm hợp lệ).
pub fn host_of(checked: &str) -> Option<String> {
    Url::parse(checked).ok()?.host_str().map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bang_ca_danh_sach_trang_qua() {
        for u in [
            "https://tsumind.com/hop-tac/x?a=1",
            "HTTPS://TSUMIND.COM/",
            "https://files.tsumind.com/",
            "https://tsumind.com:443/",
            "https://tsumind.com/a%20b",
        ] {
            assert!(check(u).is_some(), "phải qua: {u}");
        }
    }

    #[test]
    fn bang_ca_danh_sach_trang_truot() {
        for u in [
            "http://tsumind.com/",
            "https://tsumind.com.evil.vn/",
            "https://eviltsumind.com/",
            "https://user@tsumind.com/",
            "https://@tsumind.com/",
            "https://:@tsumind.com/",
            "https://tsumind.com:8443/",
            "https://tsumind.com./",
            "https://tsumind.com\\@evil.vn/",
            "https://%74sumind.com/",
            // GHLINK-MAY: ca test chứng minh GitHub của hệ KHÔNG nằm trong danh sách trắng (ADR-0036)
            "https://github.com/tsumind-org/tsuguard",
            // GHLINK-MAY: như trên, trang Release cũng không được mở (ADR-0036)
            "https://github.com/tsumind-org/tsuguard/releases/latest",
            "https://github.com/khac/tsuguard",
            "https://github.com/tsumind-orgx/a",
            // GHLINK-MAY: ca test đường dẫn đi ngược thư mục phải trượt
            "https://github.com/tsumind-org/../khac/x",
            "https://github.com.evil.vn/tsumind-org/",
            "https://xn--tsumnd-x.com/",
            "https://tsumínd.com/",
            "javascript:alert(1)",
            "intent://x",
            "file:///etc/passwd",
            "data:text/html,x",
            "https://.tsumind.com/",
            "https://tsumind.com/%2e%2e/x",
            "https://tsumind.com/a b",
            "",
        ] {
            assert!(check(u).is_none(), "phải trượt: {u}");
        }
    }

    #[test]
    fn mo_chuoi_da_tuan_tu_hoa_lai() {
        assert_eq!(
            check("HTTPS://TSUMIND.COM").as_deref(),
            Some("https://tsumind.com/")
        );
        assert_eq!(
            host_of("https://files.tsumind.com/x").as_deref(),
            Some("files.tsumind.com")
        );
    }

    #[test]
    fn moi_trang_thu_hoi_khoa_deu_qua_danh_sach_trang() {
        let mut n = 0;
        for guide in tsuguard_agent::revoke::all() {
            assert!(
                check(guide.url).is_some(),
                "trang thu hồi {} không qua danh sách trắng: {}",
                guide.id,
                guide.url
            );
            n += 1;
        }
        assert!(n >= 20, "bảng thu hồi bất thường ({n} mục)");
    }

    #[test]
    fn trang_tai_thu_cong_qua() {
        assert!(check(tsuguard_core::update::DOWNLOAD_PAGE).is_some());
    }
}
