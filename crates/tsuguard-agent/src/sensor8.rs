//! S8 - tư thế máy: chạy thăm dò Windows (chỉ đọc), đối chiếu IOC, kiểm tính toàn vẹn công cụ hệ thống mà Tsu Guard dựa
//! vào (DLL PowerShell trong GAC, ISS-20261126-2315-954d), theo dõi trạng thái task khả nghi. Dùng chung CLI + daemon.

use crate::alert::Alert;
use crate::probe::WindowsHost;
use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;
use tsuguard_core::hash::sha256_hex;
use tsuguard_core::ioc::{IocSet, Severity, builtin_ioc_sets};
use tsuguard_core::posture::{Finding, FindingKind, evaluate};
use tsuguard_core::snapshot::HostSnapshot;

const GAC_DIR: &str = "Windows/Microsoft.NET/assembly/GAC_MSIL";
const GAC_PREFIXES: &[&str] = &["Microsoft.PowerShell.", "System.Management.Automation"];

pub struct PostureRun {
    pub sets: Vec<IocSet>,
    pub findings: Vec<Finding>,
    pub probe_errors: Vec<String>,
    pub snapshot: HostSnapshot,
}

/// Một lần quét tư thế máy (không ghi gì).
pub fn run() -> Result<PostureRun, String> {
    let sets = builtin_ioc_sets().map_err(|e| e.to_string())?;
    let host = WindowsHost::detect();
    let snapshot = match &host {
        Some(host) => host.snapshot(&sets),
        None => HostSnapshot {
            probe_errors: vec![
                "không phải Windows/WSL: cảm biến S8 hiện chỉ hỗ trợ Windows".into(),
            ],
            ..Default::default()
        },
    };
    let mut findings = evaluate(&sets, &snapshot);
    let mut probe_errors = snapshot.probe_errors.clone();
    if let Some(host) = &host {
        let (broken, error) = gac_integrity(&host.root().join(GAC_DIR), |p| host.display_path(p));
        findings.extend(broken);
        probe_errors.extend(error);
    }
    Ok(PostureRun {
        sets,
        findings,
        probe_errors,
        snapshot,
    })
}

/// DLL PowerShell trong GAC phải bắt đầu bằng `MZ`. Header bị xoá ⇒ PowerShell hỏng âm thầm (mọi cmdlet Utility chết),
/// có thể do mã độc phá công cụ phòng vệ. Chỉ đọc 2 byte đầu mỗi tệp.
pub fn gac_integrity(
    gac: &Path,
    display: impl Fn(&Path) -> String,
) -> (Vec<Finding>, Option<String>) {
    let Ok(entries) = std::fs::read_dir(gac) else {
        return (
            Vec::new(),
            Some(format!("không đọc được GAC {}", display(gac))),
        );
    };
    let mut broken = Vec::new();
    let mut checked = 0usize;
    for assembly in entries.flatten() {
        let name = assembly.file_name().to_string_lossy().into_owned();
        if !GAC_PREFIXES.iter().any(|p| name.starts_with(p)) || name.ends_with(".Resources") {
            continue;
        }
        let Ok(versions) = std::fs::read_dir(assembly.path()) else {
            continue;
        };
        for version in versions.flatten() {
            let Ok(files) = std::fs::read_dir(version.path()) else {
                continue;
            };
            for file in files.flatten() {
                let path = file.path();
                if !path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("dll"))
                {
                    continue;
                }
                checked += 1;
                let mut head = [0u8; 2];
                let ok = std::fs::File::open(&path)
                    .and_then(|mut f| f.read_exact(&mut head))
                    .is_ok()
                    && &head == b"MZ";
                if !ok {
                    let shown = display(&path);
                    broken.push(Finding {
                        id: sha256_hex(format!("gac-integrity|{}", shown.to_lowercase()).as_bytes())[..16]
                            .to_owned(),
                        ioc_id: "system-integrity".into(),
                        ioc_name: "Công cụ hệ thống bị hỏng".into(),
                        severity: Severity::High,
                        kind: FindingKind::Integrity,
                        subject: shown,
                        detail: "DLL PowerShell trong GAC không có header MZ (bị xoá/sửa) - PowerShell có thể hỏng âm thầm"
                            .into(),
                    });
                }
            }
        }
    }
    let error =
        (checked == 0).then(|| format!("không thấy DLL PowerShell nào trong GAC {}", display(gac)));
    (broken, error)
}

/// Theo dõi trạng thái các task khả nghi (task từng khớp IOC): Ready ⇒ Disabled ⇒ biến mất đều sinh cảnh báo.
#[derive(Default)]
pub struct TaskWatch {
    known: Option<BTreeMap<String, String>>,
}

impl TaskWatch {
    pub fn update(&mut self, run: &PostureRun) -> Vec<Alert> {
        let tasks_ok = !run.probe_errors.iter().any(|e| e.contains("schtasks"));
        let mut current: BTreeMap<String, String> = run
            .findings
            .iter()
            .filter(|f| f.kind == FindingKind::ScheduledTask)
            .filter_map(|f| {
                run.snapshot
                    .tasks
                    .iter()
                    .find(|t| t.name == f.subject)
                    .map(|t| (t.name.clone(), t.status.clone()))
            })
            .collect();
        let mut alerts = Vec::new();
        if let Some(known) = &self.known {
            for (name, before) in known {
                match run.snapshot.tasks.iter().find(|t| &t.name == name) {
                    Some(task) => {
                        if &task.status != before {
                            alerts.push(Alert::system(
                                &format!("task-state|{name}|{}", task.status),
                                "Tsu Guard: task khả nghi đổi trạng thái",
                                &format!("Task {name}: {before} ⇒ {}", task.status),
                            ));
                        }
                        current.insert(name.clone(), task.status.clone());
                    }
                    // Không đọc được danh sách task ⇒ không kết luận "biến mất".
                    None if !tasks_ok => {
                        current.insert(name.clone(), before.clone());
                    }
                    None => alerts.push(Alert::system(
                        &format!("task-state|{name}|gone"),
                        "Tsu Guard: task khả nghi đã biến mất",
                        &format!("Task {name}: {before} ⇒ không còn"),
                    )),
                }
            }
        }
        self.known = Some(current);
        alerts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tsuguard_core::snapshot::TaskInfo;

    #[test]
    fn flags_dll_without_mz_header() -> std::io::Result<()> {
        let gac = std::env::temp_dir().join(format!("tsuguard-gac-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&gac);
        let good = gac.join("System.Management.Automation/v4.0_3.0.0.0__31bf3856ad364e35");
        let bad = gac.join("Microsoft.PowerShell.Commands.Utility/v4.0_3.0.0.0__31bf3856ad364e35");
        let other = gac.join("Some.Other/v4");
        for d in [&good, &bad, &other] {
            std::fs::create_dir_all(d)?;
        }
        std::fs::write(good.join("System.Management.Automation.dll"), b"MZ\x90\x00")?;
        std::fs::write(
            bad.join("Microsoft.PowerShell.Commands.Utility.dll"),
            b"\0\0\0\0",
        )?;
        std::fs::write(other.join("Some.Other.dll"), b"\0\0")?;
        let (broken, error) = gac_integrity(&gac, |p| p.display().to_string());
        assert!(error.is_none());
        assert_eq!(broken.len(), 1);
        assert!(broken[0].subject.contains("Commands.Utility.dll"));
        assert_eq!(broken[0].kind, FindingKind::Integrity);
        let (none, error) = gac_integrity(&gac.join("missing"), |p| p.display().to_string());
        assert!(none.is_empty() && error.is_some());
        Ok(())
    }

    fn run_with(task: Option<&str>) -> PostureRun {
        let tasks: Vec<TaskInfo> = task
            .map(|status| TaskInfo {
                name: "\\infatica".into(),
                command: "x.exe".into(),
                status: status.into(),
            })
            .into_iter()
            .collect();
        let findings = task
            .map(|_| Finding {
                id: "t".into(),
                ioc_id: "i".into(),
                ioc_name: "i".into(),
                severity: Severity::High,
                kind: FindingKind::ScheduledTask,
                subject: "\\infatica".into(),
                detail: String::new(),
            })
            .into_iter()
            .collect();
        PostureRun {
            sets: Vec::new(),
            findings,
            probe_errors: Vec::new(),
            snapshot: HostSnapshot {
                tasks,
                ..Default::default()
            },
        }
    }

    #[test]
    fn task_state_transitions() {
        let mut watch = TaskWatch::default();
        assert!(watch.update(&run_with(Some("Ready"))).is_empty());
        assert!(watch.update(&run_with(Some("Ready"))).is_empty());
        let disabled = watch.update(&run_with(Some("Disabled")));
        assert_eq!(disabled.len(), 1);
        assert!(disabled[0].body.contains("Ready ⇒ Disabled"));
        let gone = watch.update(&run_with(None));
        assert_eq!(gone.len(), 1);
        assert!(gone[0].body.contains("không còn"));
        assert!(watch.update(&run_with(None)).is_empty());
    }
}
