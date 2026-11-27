//! Đối chiếu ảnh chụp máy với các bộ IOC ⇒ danh sách phát hiện. Hàm thuần, không I/O.

use crate::hash::sha256_hex;
use crate::ioc::{IocSet, Severity};
use crate::snapshot::HostSnapshot;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingKind {
    FileHash,
    Path,
    Process,
    ScheduledTask,
    Autorun,
    Network,
    /// Công cụ hệ thống mà Tsu Guard dựa vào bị hỏng/bị sửa (vd. DLL PowerShell trong GAC mất header MZ).
    Integrity,
}

impl FindingKind {
    pub fn label_vi(self) -> &'static str {
        match self {
            FindingKind::FileHash => "tệp khớp mã băm",
            FindingKind::Path => "thư mục/tệp mã độc",
            FindingKind::Process => "tiến trình đang chạy",
            FindingKind::ScheduledTask => "scheduled task",
            FindingKind::Autorun => "tự khởi động (Run)",
            FindingKind::Network => "kết nối mạng",
            FindingKind::Integrity => "công cụ hệ thống bị hỏng",
        }
    }
}

/// Một phát hiện. `id` ổn định giữa các lần quét (không chứa PID/cổng nguồn) để lịch sử mở/đóng đúng.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finding {
    pub id: String,
    pub ioc_id: String,
    pub ioc_name: String,
    pub severity: Severity,
    pub kind: FindingKind,
    pub subject: String,
    pub detail: String,
}

fn finding(set: &IocSet, kind: FindingKind, subject: String, detail: String) -> Finding {
    let key = format!("{}|{:?}|{}", set.id, kind, subject.to_lowercase());
    let id = sha256_hex(key.as_bytes())[..16].to_owned();
    Finding {
        id,
        ioc_id: set.id.clone(),
        ioc_name: set.name.clone(),
        severity: set.severity,
        kind,
        subject,
        detail,
    }
}

const ACTIVE_STATES: &[&str] = &["ESTABLISHED", "SYN_SENT", "SYN_RECEIVED", "CLOSE_WAIT"];

pub fn evaluate(sets: &[IocSet], snapshot: &HostSnapshot) -> Vec<Finding> {
    let mut findings = Vec::new();
    for set in sets {
        for file in &snapshot.files {
            let Some(hash) = &file.sha256 else { continue };
            if let Some(known) = set.hashes.iter().find(|h| &h.sha256 == hash) {
                let detail = format!("sha256 {}… = {}", &hash[..12], known.name);
                findings.push(finding(
                    set,
                    FindingKind::FileHash,
                    file.path.clone(),
                    detail,
                ));
            }
        }
        for hit in snapshot
            .ioc_paths_present
            .iter()
            .filter(|hit| hit.ioc_id == set.id)
        {
            findings.push(finding(
                set,
                FindingKind::Path,
                hit.path.clone(),
                "đường dẫn đã biết của mã độc còn tồn tại".into(),
            ));
        }
        let mut malicious_pids = Vec::new();
        for process in &snapshot.processes {
            if set.processes.contains(&process.name.to_lowercase()) {
                malicious_pids.push(process.pid);
                let detail = format!("PID {}", process.pid);
                if !findings.iter().any(|f| {
                    f.kind == FindingKind::Process && f.subject.eq_ignore_ascii_case(&process.name)
                }) {
                    findings.push(finding(
                        set,
                        FindingKind::Process,
                        process.name.clone(),
                        detail,
                    ));
                }
            }
        }
        for task in &snapshot.tasks {
            let haystack = format!("{} {}", task.name, task.command).to_lowercase();
            if set
                .task_patterns
                .iter()
                .any(|p| haystack.contains(p.as_str()))
            {
                let detail = format!("trạng thái {}; lệnh {}", task.status, task.command);
                findings.push(finding(
                    set,
                    FindingKind::ScheduledTask,
                    task.name.clone(),
                    detail,
                ));
            }
        }
        for value in &snapshot.autoruns {
            let lower = value.to_lowercase();
            if set
                .autorun_patterns
                .iter()
                .any(|p| lower.contains(p.as_str()))
            {
                findings.push(finding(
                    set,
                    FindingKind::Autorun,
                    value.clone(),
                    "mục Run trỏ tới mã độc".into(),
                ));
            }
        }
        let active: Vec<_> = snapshot
            .connections
            .iter()
            .filter(|c| ACTIVE_STATES.contains(&c.state.as_str()))
            .filter(|c| {
                set.remote_hosts.contains(&c.remote_host)
                    || (set.remote_ports.contains(&c.remote_port)
                        && malicious_pids.contains(&c.pid))
            })
            .collect();
        if !active.is_empty() {
            let mut hosts: Vec<_> = active
                .iter()
                .map(|c| format!("{}:{}", c.remote_host, c.remote_port))
                .collect();
            hosts.sort();
            hosts.dedup();
            let detail = format!(
                "{} kết nối tới máy chủ của mã độc: {}",
                active.len(),
                hosts.join(", ")
            );
            findings.push(finding(
                set,
                FindingKind::Network,
                "máy chủ điều khiển/proxy".into(),
                detail,
            ));
        }
    }
    findings.sort_by(|a, b| {
        b.severity
            .cmp(&a.severity)
            .then(a.kind.cmp(&b.kind))
            .then(a.subject.cmp(&b.subject))
    });
    findings
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ioc::builtin_ioc_sets;
    use crate::snapshot::{Connection, FileObservation, IocPathHit, ProcessInfo, TaskInfo};

    fn infected_snapshot() -> HostSnapshot {
        HostSnapshot {
            processes: vec![ProcessInfo {
                name: "infatica_agent.exe".into(),
                pid: 9064,
            }],
            tasks: vec![TaskInfo {
                name: "\\infatica".into(),
                command: "C:\\x\\infatica_agent.exe".into(),
                status: "Running".into(),
            }],
            connections: vec![
                Connection {
                    remote_host: "203.0.113.9".into(),
                    remote_port: 8886,
                    state: "ESTABLISHED".into(),
                    pid: 9064,
                },
                Connection {
                    remote_host: "203.0.113.10".into(),
                    remote_port: 8886,
                    state: "ESTABLISHED".into(),
                    pid: 1,
                },
                Connection {
                    remote_host: "162.244.34.11".into(),
                    remote_port: 8886,
                    state: "TIME_WAIT".into(),
                    pid: 0,
                },
            ],
            autoruns: vec![],
            files: vec![FileObservation {
                path: "C:\\ProgramData\\lrpjava\\SilverCluster.exe".into(),
                sha256: Some(
                    "43ddff4132840a1fabb723b327eac4d5b194827ce562fc862b361b7a95c60602".into(),
                ),
            }],
            ioc_paths_present: vec![IocPathHit {
                ioc_id: "infatica-kmspico-2026".into(),
                path: "C:\\ProgramData\\lrpjava".into(),
            }],
            probe_errors: vec![],
        }
    }

    #[test]
    fn detects_every_signal_of_the_real_incident() -> Result<(), crate::ioc::IocError> {
        let sets = builtin_ioc_sets()?;
        let findings = evaluate(&sets, &infected_snapshot());
        let kinds: Vec<_> = findings.iter().map(|f| f.kind).collect();
        for kind in [
            FindingKind::FileHash,
            FindingKind::Path,
            FindingKind::Process,
            FindingKind::ScheduledTask,
            FindingKind::Network,
        ] {
            assert!(kinds.contains(&kind), "thiếu {kind:?}");
        }
        let network = findings
            .iter()
            .find(|f| f.kind == FindingKind::Network)
            .map(|f| f.detail.clone())
            .unwrap_or_default();
        // Chỉ kết nối của PID mã độc; kết nối 8886 của tiến trình khác và TIME_WAIT không tính.
        assert!(network.starts_with("1 kết nối"), "{network}");
        Ok(())
    }

    #[test]
    fn clean_host_has_no_findings() {
        let Ok(sets) = builtin_ioc_sets() else {
            panic!("bộ IOC dựng sẵn lỗi")
        };
        let snapshot = HostSnapshot {
            processes: vec![ProcessInfo {
                name: "explorer.exe".into(),
                pid: 4,
            }],
            connections: vec![Connection {
                remote_host: "198.51.100.1".into(),
                remote_port: 8886,
                state: "ESTABLISHED".into(),
                pid: 4,
            }],
            ..HostSnapshot::default()
        };
        assert!(evaluate(&sets, &snapshot).is_empty());
    }

    #[test]
    fn finding_ids_are_stable_across_pid_changes() {
        let Ok(sets) = builtin_ioc_sets() else {
            panic!("bộ IOC dựng sẵn lỗi")
        };
        let mut second = infected_snapshot();
        second.processes[0].pid = 1234;
        second.connections[0].pid = 1234;
        let ids = |s: &HostSnapshot| {
            evaluate(&sets, s)
                .into_iter()
                .map(|f| f.id)
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(&infected_snapshot()), ids(&second));
    }
}
