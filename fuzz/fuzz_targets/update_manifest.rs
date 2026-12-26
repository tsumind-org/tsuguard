//! Bản kê phiên bản (`update/manifest.rs`) sau khi chữ ký đứng vững, rồi quyết định cổng (`update::decide`).
#![no_main]

mod chung;

use libfuzzer_sys::fuzz_target;
use tsuguard_core::update::manifest::{self, MAX_WINDOW_SECS};
use tsuguard_core::update::{self, AppVersion, Channel, Gate};

fuzz_target!(|data: &[u8]| {
    if let Ok(text) = std::str::from_utf8(data) {
        for v in [
            AppVersion::from_manifest(text),
            AppVersion::from_semver(text),
        ] {
            if let Some(v) = v.filter(|v| !v.is_prerelease()) {
                assert_eq!(AppVersion::from_manifest(&v.to_string()), Some(v));
            }
        }
        // Trang mở cho người dùng và miền được tải: chuỗi được nhận phải là https tới đúng miền.
        if update::is_trusted_page(text) || update::is_update_url(text) {
            assert!(text.starts_with("https://"));
        }
    }

    let sig = chung::sign(chung::HEADER, data);
    let Ok(m) = manifest::verify_signature_only(data, &sig, update::PRODUCT, &*chung::KEYS) else {
        return;
    };
    let window = i128::from(m.expires_at) - i128::from(m.issued_at);
    assert!(window > 0 && window <= i128::from(MAX_WINDOW_SECS));
    let verify =
        |now, floor| manifest::verify(data, &sig, update::PRODUCT, now, floor, &*chung::KEYS);
    assert_eq!(verify(m.issued_at, Some(m.issued_at)).as_ref(), Ok(&m));
    assert!(verify(m.expires_at, None).is_err());

    let current = AppVersion::from_manifest("26.12.2401");
    for channel in [Channel::Github, Channel::Scoop] {
        for (live, stale) in [(Some(&m), None), (None, Some(&m))] {
            let gate = update::decide_sticky(live, stale, current, channel, "windows");
            if let Gate::UpdateRequired {
                current: c,
                latest,
                url,
                behind,
            } = gate
            {
                assert!(latest > c && behind >= 1);
                assert!(update::is_trusted_page(&url));
            }
        }
        // Bản trong WSL và bản tự dựng không bao giờ bị khoá.
        for (cur, platform) in [(current, "linux"), (None, "windows")] {
            let gate = update::decide(Some(&m), cur, channel, platform);
            assert!(matches!(gate, Gate::NotApplicable(_)));
        }
    }
});
