//! Gộp cấu hình quét: người dùng (`config.toml`) ← repo (`.tsuguard.toml`, `.gitleaksignore`: nguồn *repo*, không đáng
//! tin) ← tệp `--config` (người dùng). Dùng chung bởi CLI (scan/hook) và daemon (S4).

use crate::paths;
use std::path::Path;
use tsuguard_core::config::{Config, Origin};
use tsuguard_core::scan::repo_root;

pub fn load_config(base: &Path, extra: Option<&Path>) -> Result<Config, String> {
    let mut c = Config::default();
    c.merge_file(&paths::config_dir().join("config.toml"))?;
    let mut roots = vec![base.to_path_buf()];
    if let Some(top) = repo_root(base)
        && !roots.contains(&top)
    {
        roots.push(top);
    }
    for r in roots {
        c.merge_file_from(&r.join(".tsuguard.toml"), Origin::Repo)?;
        c.merge_gitleaksignore(&r.join(".gitleaksignore"));
    }
    if let Some(p) = extra {
        let text = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
        c.merge_toml(&text, &p.display().to_string())?;
    }
    Ok(c)
}

/// Chỉ cấu hình người dùng (thư mục gốc dự án cho S4/posture).
pub fn user_config() -> Config {
    let mut c = Config::default();
    let _ = c.merge_file(&paths::config_dir().join("config.toml"));
    c
}
