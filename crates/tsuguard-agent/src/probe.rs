//! Thu ảnh chụp tư thế máy Windows (chạy thẳng trên Windows hoặc từ WSL qua interop). CHỈ ĐỌC:
//! chỉ gọi công cụ truy vấn (`tasklist`, `schtasks /query`, `netstat`, `reg query`, `sc query`) và đọc/băm tệp.

use std::path::{Path, PathBuf};
use std::process::Command;
use tsuguard_core::hash::sha256_reader;
use tsuguard_core::ioc::IocSet;
use tsuguard_core::snapshot::{
    DefenderStatus, FileObservation, HostSnapshot, IocPathHit, TaskInfo, parse_netstat,
    parse_reg_dwords_set, parse_reg_query, parse_sc_state, parse_schtasks_csv, parse_schtasks_xml,
    parse_tasklist_csv,
};

const PROBE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(90);
const MAX_HASH_BYTES: u64 = 256 * 1024 * 1024;
const MAX_FILES_PER_PATH: usize = 500;
const MAX_DEPTH: usize = 4;
const RUN_KEYS: &[&str] = &[
    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
    r"HKCU\Software\Microsoft\Windows\CurrentVersion\RunOnce",
    r"HKLM\Software\Microsoft\Windows\CurrentVersion\Run",
    r"HKLM\Software\Microsoft\Windows\CurrentVersion\RunOnce",
    r"HKLM\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run",
];
const DEFENDER_KEYS: &[&str] = &[
    r"HKLM\SOFTWARE\Policies\Microsoft\Windows Defender",
    r"HKLM\SOFTWARE\Microsoft\Windows Defender\Real-Time Protection",
];
const DEFENDER_OFF_VALUES: &[&str] = &[
    "DisableAntiSpyware",
    "DisableAntiVirus",
    "DisableRealtimeMonitoring",
    "DisableBehaviorMonitoring",
    "DisableOnAccessProtection",
];
const SKIP_USERS: &[&str] = &["Public", "Default", "Default User", "All Users"];

pub struct WindowsHost {
    /// Gốc ổ hệ thống: `/mnt/c` (WSL) hoặc `C:\` (Windows).
    root: PathBuf,
    via_wsl: bool,
}

impl WindowsHost {
    /// Gốc ổ hệ thống (`/mnt/c` hoặc `C:\\`).
    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn detect() -> Option<Self> {
        if cfg!(windows) {
            let drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
            return Some(Self {
                root: PathBuf::from(format!("{drive}\\")),
                via_wsl: false,
            });
        }
        let is_wsl = Path::new("/proc/sys/fs/binfmt_misc/WSLInterop").exists()
            || std::fs::read_to_string("/proc/version")
                .is_ok_and(|v| v.to_lowercase().contains("microsoft"));
        let root = PathBuf::from("/mnt/c");
        (is_wsl && root.join("Windows/System32").is_dir()).then_some(Self {
            root,
            via_wsl: true,
        })
    }

    fn run(&self, exe: &str, args: &[&str]) -> Result<String, String> {
        let program = if self.via_wsl {
            self.root.join("Windows/System32").join(exe)
        } else {
            PathBuf::from(exe)
        };
        let mut command = Command::new(&program);
        command.args(args).current_dir(&self.root);
        // Interop WSL có lúc treo (ADR-0003) ⇒ luôn có thời hạn chờ; `schtasks /v` thường ~13 s.
        let output = crate::exec::run(command, None, PROBE_TIMEOUT)
            .map_err(|e| format!("không chạy được {exe}: {e}"))?;
        if !output.success && output.stdout.is_empty() {
            return Err(format!("{exe} {} trả lỗi", args.join(" ")));
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    /// Chạy một công cụ truy vấn chỉ đọc trong `System32` (có thời hạn chờ) - dùng cho S9.
    pub fn query(&self, exe: &str, args: &[&str]) -> Result<String, String> {
        self.run(exe, args)
    }

    /// `C:\a\b` ⇒ `/mnt/c/a/b` (WSL) hoặc giữ nguyên (Windows). Đường dẫn không có ổ đĩa ⇒ `None`.
    pub fn local_path(&self, windows: &str) -> Option<PathBuf> {
        if !self.via_wsl {
            return Some(PathBuf::from(windows));
        }
        let (drive, rest) = windows.split_once(":\\")?;
        let drive = drive.trim_start_matches(r"\\?\");
        if drive.len() != 1 || !drive.chars().all(|c| c.is_ascii_alphabetic()) {
            return None;
        }
        let mount = self.root.parent().unwrap_or(Path::new("/mnt"));
        Some(
            mount
                .join(drive.to_ascii_lowercase())
                .join(rest.replace('\\', "/")),
        )
    }

    /// Đường dẫn hiển thị dạng Windows (`C:\ProgramData\...`) dù quét từ WSL.
    pub fn display_path(&self, path: &Path) -> String {
        if !self.via_wsl {
            return path.display().to_string();
        }
        let relative = path.strip_prefix(&self.root).unwrap_or(path);
        format!("C:\\{}", relative.display().to_string().replace('/', "\\"))
    }

    fn user_profiles(&self) -> Vec<PathBuf> {
        let Ok(entries) = std::fs::read_dir(self.root.join("Users")) else {
            return Vec::new();
        };
        entries
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
            .filter(|e| !SKIP_USERS.iter().any(|skip| e.file_name() == *skip))
            .map(|e| e.path())
            .collect()
    }

    /// Giải `{APPDATA}/x` thành mọi đường dẫn cụ thể (một cho mỗi hồ sơ người dùng).
    pub fn resolve_template(&self, template: &str) -> Vec<PathBuf> {
        let machine = [
            ("{PROGRAMDATA}", "ProgramData"),
            ("{PROGRAMFILES_X86}", "Program Files (x86)"),
            ("{PROGRAMFILES}", "Program Files"),
        ];
        for (token, dir) in machine {
            if let Some(rest) = template.strip_prefix(token) {
                return vec![
                    self.root
                        .join(dir)
                        .join(rest.trim_start_matches(['/', '\\'])),
                ];
            }
        }
        let per_user = [
            ("{APPDATA}", "AppData/Roaming"),
            ("{LOCALAPPDATA}", "AppData/Local"),
        ];
        for (token, dir) in per_user {
            if let Some(rest) = template.strip_prefix(token) {
                let rest = rest.trim_start_matches(['/', '\\']);
                return self
                    .user_profiles()
                    .into_iter()
                    .map(|profile| profile.join(dir).join(rest))
                    .collect();
            }
        }
        Vec::new()
    }

    /// Các lệnh truy vấn chạy NỐI TIẾP: mở nhiều tiến trình interop WSL cùng lúc làm interop hỏng
    /// (`UtilAcceptVsock ... 110`, thử 02/12/2026). Tăng tốc nhờ `schtasks /xml` (~1 s) thay `/fo csv /v` (~11-13 s).
    pub fn snapshot(&self, sets: &[IocSet]) -> HostSnapshot {
        let mut snapshot = HostSnapshot::default();
        let processes = self.run("tasklist.exe", &["/fo", "csv", "/nh"]);
        let tasks = self.tasks();
        let connections = self.run("netstat.exe", &["-ano"]);
        let autoruns: Vec<String> = RUN_KEYS
            .iter()
            // Khoá không tồn tại (vd. RunOnce rỗng) là bình thường, không coi là lỗi.
            .filter_map(|key| self.run("reg.exe", &["query", key]).ok().map(|t| (key, t)))
            .flat_map(|(key, text)| {
                parse_reg_query(&text)
                    .into_iter()
                    .map(move |v| format!("{key}: {v}"))
            })
            .collect();
        let defender = self.defender();
        match processes {
            Ok(text) => snapshot.processes = parse_tasklist_csv(&text),
            Err(e) => snapshot.probe_errors.push(e),
        }
        match tasks {
            Ok(tasks) => snapshot.tasks = tasks,
            Err(e) => snapshot.probe_errors.push(e),
        }
        match connections {
            Ok(text) => snapshot.connections = parse_netstat(&text),
            Err(e) => snapshot.probe_errors.push(e),
        }
        snapshot.autoruns = autoruns;
        match defender {
            Ok(status) => snapshot.defender = Some(status),
            Err(e) => snapshot.probe_errors.push(e),
        }
        for set in sets {
            for template in &set.paths {
                for path in self.resolve_template(&template.path) {
                    if path.symlink_metadata().is_ok() {
                        let display = self.display_path(&path);
                        snapshot.ioc_paths_present.push(IocPathHit {
                            ioc_id: set.id.clone(),
                            path: display,
                        });
                        self.hash_tree(&path, &mut snapshot);
                    }
                }
            }
        }
        snapshot
    }

    /// Danh sách task: `schtasks /xml ONE` (~1 s); XML không đọc được gì ⇒ dự phòng `/fo csv /v` (~11-13 s).
    fn tasks(&self) -> Result<Vec<TaskInfo>, String> {
        if let Ok(text) = self.run("schtasks.exe", &["/query", "/xml", "ONE"]) {
            let tasks = parse_schtasks_xml(&text);
            if !tasks.is_empty() {
                return Ok(tasks);
            }
        }
        self.run("schtasks.exe", &["/query", "/fo", "csv", "/v"])
            .map(|text| parse_schtasks_csv(&text))
    }

    /// Defender: dịch vụ `WinDefend` + giá trị chính sách/registry tắt bảo vệ. Chỉ đọc.
    fn defender(&self) -> Result<DefenderStatus, String> {
        let sc = self.run("sc.exe", &["query", "WinDefend"])?;
        let state = parse_sc_state(&sc).ok_or("sc query WinDefend: không đọc được STATE")?;
        let mut disabled_by = Vec::new();
        for key in DEFENDER_KEYS {
            if let Ok(text) = self.run("reg.exe", &["query", key, "/s"]) {
                disabled_by.extend(
                    parse_reg_dwords_set(&text, DEFENDER_OFF_VALUES)
                        .into_iter()
                        .map(|v| format!("{key}: {v}")),
                );
            }
        }
        Ok(DefenderStatus {
            service_running: state.eq_ignore_ascii_case("RUNNING"),
            service_state: state,
            disabled_by,
        })
    }

    /// Băm tệp dưới một đường dẫn IOC. Không theo symlink, giới hạn độ sâu/số tệp/kích thước.
    fn hash_tree(&self, start: &Path, snapshot: &mut HostSnapshot) {
        let mut stack = vec![(start.to_path_buf(), 0usize)];
        let mut hashed = 0usize;
        while let Some((path, depth)) = stack.pop() {
            let Ok(meta) = path.symlink_metadata() else {
                continue;
            };
            if meta.is_dir() && depth < MAX_DEPTH {
                if let Ok(entries) = std::fs::read_dir(&path) {
                    stack.extend(entries.flatten().map(|e| (e.path(), depth + 1)));
                }
            } else if meta.is_file() && meta.len() <= MAX_HASH_BYTES && hashed < MAX_FILES_PER_PATH
            {
                hashed += 1;
                let sha256 = std::fs::File::open(&path)
                    .ok()
                    .and_then(|f| sha256_reader(f).ok());
                snapshot.files.push(FileObservation {
                    path: self.display_path(&path),
                    sha256,
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_machine_and_user_templates() -> std::io::Result<()> {
        let root = std::env::temp_dir().join(format!("tsuguard-probe-{}", std::process::id()));
        for user in ["alice", "Public"] {
            std::fs::create_dir_all(root.join("Users").join(user))?;
        }
        let host = WindowsHost {
            root: root.clone(),
            via_wsl: true,
        };
        assert_eq!(
            host.resolve_template("{PROGRAMDATA}/lrpjava"),
            vec![root.join("ProgramData/lrpjava")]
        );
        assert_eq!(
            host.resolve_template("{APPDATA}/x"),
            vec![root.join("Users/alice/AppData/Roaming/x")]
        );
        assert_eq!(
            host.display_path(&root.join("ProgramData/lrpjava")),
            "C:\\ProgramData\\lrpjava"
        );
        assert!(host.resolve_template("/etc/passwd").is_empty());
        let mount = root.parent().map(Path::to_path_buf).unwrap_or_default();
        assert_eq!(
            host.local_path("D:\\wsl\\ext4.vhdx"),
            Some(mount.join("d/wsl/ext4.vhdx"))
        );
        assert_eq!(host.local_path("relative\\x"), None);
        std::fs::remove_dir_all(&root)
    }
}
