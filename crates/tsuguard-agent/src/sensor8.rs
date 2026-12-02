//! S8 - tư thế máy: chạy thăm dò Windows (chỉ đọc), đối chiếu IOC, kiểm tính toàn vẹn công cụ hệ thống mà Tsu Guard dựa
//! vào (DLL PowerShell trong GAC, ISS-20261126-2315-954d), theo dõi trạng thái task khả nghi. Dùng chung CLI + daemon.

use crate::alert::Alert;
use crate::paths;
use crate::probe::WindowsHost;
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use tsuguard_core::hash::sha256_hex;
use tsuguard_core::ioc::{IocSet, Severity, builtin_ioc_sets, parse_ioc_set};
use tsuguard_core::posture::{
    BASELINE_VERSION, Baseline, Finding, FindingKind, defender_findings, evaluate,
};
use tsuguard_core::snapshot::HostSnapshot;

const GAC_DIR: &str = "Windows/Microsoft.NET/assembly/GAC_MSIL";
const GAC_PREFIXES: &[&str] = &["Microsoft.PowerShell.", "System.Management.Automation"];

pub struct PostureRun {
    pub sets: Vec<IocSet>,
    pub findings: Vec<Finding>,
    pub probe_errors: Vec<String>,
    pub snapshot: HostSnapshot,
    /// Mốc task/autorun: vừa tạo lần đầu (không báo gì) hay đã có.
    pub baseline: BaselineState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BaselineState {
    /// Không dùng mốc (không phải Windows, hoặc không đọc được task).
    Skipped,
    /// Lần đầu: vừa ghi mốc từ trạng thái hiện tại.
    Created,
    /// Đã đối chiếu với mốc có sẵn.
    Compared,
    /// Người dùng vừa chấp nhận trạng thái hiện tại vào mốc.
    Accepted,
}

/// Cách dùng mốc trong một lần quét.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BaselineMode {
    /// Đối chiếu; chưa có mốc thì tạo (CLI thường, daemon).
    CompareOrCreate,
    /// Chỉ đối chiếu, không ghi gì (`--no-record`).
    CompareOnly,
    /// Gộp trạng thái hiện tại vào mốc (`--accept-baseline`).
    Accept,
}

pub fn baseline_path() -> PathBuf {
    paths::data_dir().join("posture-baseline.json")
}

/// Thư mục bộ IOC bổ sung của người dùng (`<cấu hình>/ioc/*.toml`). Chưa ký (chữ ký ở P7) - chỉ dùng để CHỈ BÁO, không
/// thể làm Tsu Guard xoá/chặn gì, và không ghi đè được bộ đóng gói sẵn.
pub fn extra_ioc_dir() -> PathBuf {
    paths::config_dir().join("ioc")
}

/// Bộ IOC đóng gói + bộ bổ sung trong `dir`. Tệp lỗi/trùng id ⇒ báo, bỏ qua tệp đó.
pub fn load_ioc_sets(dir: &Path) -> Result<(Vec<IocSet>, Vec<String>), String> {
    let mut sets = builtin_ioc_sets().map_err(|e| e.to_string())?;
    let mut errors = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Ok((sets, errors));
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "toml"))
        .collect();
    files.sort();
    for file in files {
        let name = file.display().to_string();
        let text = match std::fs::metadata(&file) {
            Ok(m) if m.len() > 1024 * 1024 => {
                errors.push(format!("bộ IOC {name}: quá 1 MB, bỏ qua"));
                continue;
            }
            _ => match std::fs::read_to_string(&file) {
                Ok(t) => t,
                Err(e) => {
                    errors.push(format!("bộ IOC {name}: {e}"));
                    continue;
                }
            },
        };
        match parse_ioc_set(&name, &text) {
            Ok(set) if sets.iter().any(|s| s.id == set.id) => {
                errors.push(format!(
                    "bộ IOC {name}: id {} trùng bộ có sẵn, bỏ qua",
                    set.id
                ));
            }
            Ok(set) => sets.push(set),
            Err(e) => errors.push(e.to_string()),
        }
    }
    Ok((sets, errors))
}

/// Một lần quét tư thế máy. Chỉ ghi tệp mốc (theo `mode`), không ghi lịch sử.
pub fn run(mode: BaselineMode) -> Result<PostureRun, String> {
    run_at(mode, &baseline_path(), &extra_ioc_dir())
}

pub fn run_at(
    mode: BaselineMode,
    baseline_file: &Path,
    ioc_dir: &Path,
) -> Result<PostureRun, String> {
    let (sets, ioc_errors) = load_ioc_sets(ioc_dir)?;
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
    probe_errors.extend(ioc_errors);
    let mut baseline = BaselineState::Skipped;
    if let Some(host) = &host {
        let (broken, error) = gac_integrity(&host.root().join(GAC_DIR), |p| host.display_path(p));
        findings.extend(broken);
        probe_errors.extend(error);
        if let Some(status) = &snapshot.defender {
            findings.extend(defender_findings(status));
        }
        let (state, found, error) = compare_baseline(mode, baseline_file, &snapshot);
        baseline = state;
        findings.extend(found);
        probe_errors.extend(error);
    }
    findings.sort_by(|a, b| {
        b.severity
            .cmp(&a.severity)
            .then(a.kind.cmp(&b.kind))
            .then(a.subject.cmp(&b.subject))
    });
    Ok(PostureRun {
        sets,
        findings,
        probe_errors,
        snapshot,
        baseline,
    })
}

/// Đối chiếu ảnh chụp với mốc (tạo/gộp theo `mode`). Không đọc được task ⇒ không tạo mốc (mốc rỗng sẽ báo mọi task là mới).
pub fn compare_baseline(
    mode: BaselineMode,
    file: &Path,
    snapshot: &HostSnapshot,
) -> (BaselineState, Vec<Finding>, Option<String>) {
    let tasks_ok = !snapshot.tasks.is_empty();
    let existing = match std::fs::read(file) {
        Ok(bytes) => match serde_json::from_slice::<Baseline>(&bytes) {
            Ok(b) if b.v == BASELINE_VERSION && b.alg == "sha256" => Some(b),
            Ok(b) => {
                return (
                    BaselineState::Skipped,
                    Vec::new(),
                    Some(format!(
                        "mốc {}: phiên bản {} / {} không hỗ trợ",
                        file.display(),
                        b.v,
                        b.alg
                    )),
                );
            }
            Err(e) => {
                return (
                    BaselineState::Skipped,
                    Vec::new(),
                    Some(format!(
                        "mốc {} hỏng ({e}); chạy tsuguard posture --accept-baseline để tạo lại",
                        file.display()
                    )),
                );
            }
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => {
            return (
                BaselineState::Skipped,
                Vec::new(),
                Some(format!("mốc {}: {e}", file.display())),
            );
        }
    };
    let save = |b: &Baseline| {
        serde_json::to_vec_pretty(b)
            .map_err(|e| e.to_string())
            .and_then(|json| paths::write_private_atomic(file, &json).map_err(|e| e.to_string()))
            .err()
            .map(|e| format!("không ghi được mốc {}: {e}", file.display()))
    };
    match (mode, existing) {
        (BaselineMode::Accept, existing) if tasks_ok => {
            let mut b = existing.unwrap_or_default();
            b.v = BASELINE_VERSION;
            b.alg = "sha256".into();
            b.accept(snapshot);
            (BaselineState::Accepted, Vec::new(), save(&b))
        }
        (_, Some(b)) => (
            BaselineState::Compared,
            b.new_items(snapshot, tasks_ok),
            None,
        ),
        (BaselineMode::CompareOrCreate, None) if tasks_ok => (
            BaselineState::Created,
            Vec::new(),
            save(&Baseline::from_snapshot(snapshot)),
        ),
        _ => (BaselineState::Skipped, Vec::new(), None),
    }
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
            baseline: BaselineState::Skipped,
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

    #[test]
    fn baseline_file_lifecycle_and_extra_ioc_dir() -> std::io::Result<()> {
        let dir = std::env::temp_dir().join(format!("tsuguard-s8-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("ioc"))?;
        let file = dir.join("base/posture-baseline.json");
        let mut snap = HostSnapshot::default();
        snap.tasks.push(TaskInfo {
            name: "\\A".into(),
            command: "a.exe".into(),
            status: "Ready".into(),
        });
        // Không đọc được task ⇒ không tạo mốc rỗng.
        let (state, ..) = compare_baseline(
            BaselineMode::CompareOrCreate,
            &file,
            &HostSnapshot::default(),
        );
        assert_eq!(state, BaselineState::Skipped);
        assert!(!file.exists());
        let (state, found, err) = compare_baseline(BaselineMode::CompareOrCreate, &file, &snap);
        assert_eq!((state, found.len(), err), (BaselineState::Created, 0, None));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(&file)?.permissions().mode() & 0o777,
                0o600
            );
        }
        snap.autoruns
            .push("HKCU\\Run: proxy REG_SZ C:\\Users\\x\\honeygain.exe".into());
        let (state, found, _) = compare_baseline(BaselineMode::CompareOnly, &file, &snap);
        assert_eq!((state, found.len()), (BaselineState::Compared, 1));
        let (state, ..) = compare_baseline(BaselineMode::Accept, &file, &snap);
        assert_eq!(state, BaselineState::Accepted);
        let (_, found, _) = compare_baseline(BaselineMode::CompareOrCreate, &file, &snap);
        assert!(found.is_empty());
        std::fs::write(&file, b"{not json")?;
        let (state, _, err) = compare_baseline(BaselineMode::CompareOrCreate, &file, &snap);
        assert_eq!(state, BaselineState::Skipped);
        assert!(err.is_some_and(|e| e.contains("hỏng")));

        let ioc = dir.join("ioc");
        std::fs::write(
            ioc.join("mine.toml"),
            "id='mine'\nname='Của tôi'\nseverity='high'\nautorun_patterns=['EvilThing']\n",
        )?;
        std::fs::write(
            ioc.join("dup.toml"),
            "id='proxyware-pup'\nname='x'\nseverity='low'\n",
        )?;
        std::fs::write(ioc.join("bad.toml"), "id=")?;
        std::fs::write(ioc.join("note.txt"), "bỏ qua")?;
        let (sets, errors) = load_ioc_sets(&ioc).map_err(std::io::Error::other)?;
        assert!(
            sets.iter()
                .any(|s| s.id == "mine" && s.autorun_patterns == ["evilthing"])
        );
        assert_eq!(sets.iter().filter(|s| s.id == "proxyware-pup").count(), 1);
        assert_eq!(errors.len(), 2, "{errors:?}");
        std::fs::remove_dir_all(&dir)
    }
}
