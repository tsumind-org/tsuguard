//! Mô tả gói cập nhật (`update/release.rs`) sau khi chữ ký đứng vững: gói được nhận phải đúng bản, đúng tên, đúng dạng.
#![no_main]

mod chung;

use libfuzzer_sys::fuzz_target;
use tsuguard_core::update::AppVersion;
use tsuguard_core::update::release::{self, FileCheck, MAX_INSTALLER_BYTES, ReleaseRejected};

fuzz_target!(|data: &[u8]| {
    let version = |s| AppVersion::from_manifest(s).expect("phiên bản đúng khuôn");
    let (expected, current) = (version("26.12.2501"), version("26.12.2401"));
    let sig = chung::sign(chung::HEADER, data);
    let Ok(r) = release::verify(data, &sig, &*chung::KEYS, expected, current) else {
        return;
    };
    assert_eq!(r.version, expected);
    assert_eq!(r.installer.name, release::installer_name(expected));
    assert!((1..=MAX_INSTALLER_BYTES).contains(&r.installer.size));
    assert_eq!(r.installer.sha256.len(), 64);
    // Cùng mô tả gói trên máy đã có bản đó: không cài lại, không hạ cấp.
    assert_eq!(
        release::verify(data, &sig, &*chung::KEYS, expected, expected),
        Err(ReleaseRejected::NotNewer)
    );
    // Tệp tải về không phải bộ cài đã ký: không bao giờ qua.
    let mut check = FileCheck::new(&r.installer);
    assert!(check.update(data).is_err() || check.finish().is_err());
});
