//! Cấu hình TOML (Phase PN): `.tsuguard.toml` của repo lạ (không tin cậy) và `config.toml` người dùng - không panic,
//! không nổ bộ nhớ (regex `exclude`/`allow.path` do repo cung cấp).
#![no_main]

use libfuzzer_sys::fuzz_target;
use tsuguard_core::config::Config;
use tsuguard_core::policy::Origin;

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let mut repo = Config::default();
    if repo.merge_toml_from(text, "repo", Origin::Repo).is_ok() {
        let _ = repo.max_file_bytes();
        let _ = repo.excluded("a/b.txt");
    }
    let mut user = Config::default();
    let _ = user.merge_toml(text, "user");
});
