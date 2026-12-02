//! Bộ dấu hiệu nhận diện (IOC) đọc từ TOML. Chỉ dùng để chỉ báo, không bao giờ để xoá hay chặn.

use serde::Deserialize;

/// Một bộ IOC cho một họ mã độc / phần mềm không mong muốn.
#[derive(Debug, Clone, Deserialize)]
pub struct IocSet {
    pub id: String,
    pub name: String,
    pub severity: Severity,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub advice: String,
    #[serde(default)]
    pub hashes: Vec<HashIoc>,
    #[serde(default)]
    pub paths: Vec<PathIoc>,
    #[serde(default)]
    pub processes: Vec<String>,
    #[serde(default)]
    pub task_patterns: Vec<String>,
    #[serde(default)]
    pub autorun_patterns: Vec<String>,
    #[serde(default)]
    pub remote_ports: Vec<u16>,
    #[serde(default)]
    pub remote_hosts: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HashIoc {
    pub name: String,
    pub sha256: String,
}

/// Đường dẫn có biến `{APPDATA}`, `{PROGRAMDATA}`... được giải theo từng máy.
#[derive(Debug, Clone, Deserialize)]
pub struct PathIoc {
    pub path: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Low,
    Medium,
    High,
    Critical,
}

impl Severity {
    pub fn label_vi(self) -> &'static str {
        match self {
            Severity::Low => "thấp",
            Severity::Medium => "trung bình",
            Severity::High => "cao",
            Severity::Critical => "nghiêm trọng",
        }
    }
}

/// Bộ IOC đóng gói sẵn trong tệp nhị phân (không tải từ mạng).
pub const BUILTIN_IOC_SOURCES: &[(&str, &str)] = &[
    (
        "infatica-kmspico-2026.toml",
        include_str!("../../../rules/ioc/infatica-kmspico-2026.toml"),
    ),
    (
        "proxyware-pup.toml",
        include_str!("../../../rules/ioc/proxyware-pup.toml"),
    ),
];

#[derive(Debug)]
pub struct IocError {
    pub source_name: String,
    pub message: String,
}

impl std::fmt::Display for IocError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "bộ IOC {}: {}", self.source_name, self.message)
    }
}

impl std::error::Error for IocError {}

/// Đọc và kiểm tra một bộ IOC. Mã băm phải là 64 ký tự hex; được chuẩn hoá về chữ thường.
pub fn parse_ioc_set(source_name: &str, text: &str) -> Result<IocSet, IocError> {
    let error = |message: String| IocError {
        source_name: source_name.to_owned(),
        message,
    };
    let mut set: IocSet = toml::from_str(text).map_err(|e| error(e.to_string()))?;
    for hash in &mut set.hashes {
        hash.sha256.make_ascii_lowercase();
        if hash.sha256.len() != 64 || !hash.sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(error(format!("sha256 của {} không hợp lệ", hash.name)));
        }
    }
    for list in [
        &mut set.processes,
        &mut set.task_patterns,
        &mut set.autorun_patterns,
    ] {
        for item in list.iter_mut() {
            item.make_ascii_lowercase();
        }
    }
    Ok(set)
}

pub fn builtin_ioc_sets() -> Result<Vec<IocSet>, IocError> {
    BUILTIN_IOC_SOURCES
        .iter()
        .map(|(name, text)| parse_ioc_set(name, text))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_sets_parse() -> Result<(), IocError> {
        let sets = builtin_ioc_sets()?;
        assert_eq!(sets.len(), 2);
        assert_eq!(sets[1].id, "proxyware-pup");
        assert_eq!(sets[0].severity, Severity::Critical);
        assert!(sets[0].remote_ports.contains(&8886));
        assert_eq!(sets[0].hashes.len(), 3);
        assert!(sets[0].processes.contains(&"infatica_agent.exe".to_owned()));
        Ok(())
    }

    #[test]
    fn rejects_bad_hash() {
        let text = "id='x'\nname='x'\nseverity='low'\n[[hashes]]\nname='a'\nsha256='zz'\n";
        assert!(parse_ioc_set("t", text).is_err());
    }
}
