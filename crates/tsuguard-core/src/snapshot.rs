//! Ảnh chụp trạng thái máy (dữ liệu thô đã phân tích) + bộ phân tích đầu ra công cụ Windows.
//! Đầu ra công cụ là dữ liệu không tin cậy: không bao giờ panic, dòng hỏng thì bỏ qua.

#[derive(Debug, Clone, Default)]
pub struct HostSnapshot {
    pub processes: Vec<ProcessInfo>,
    pub tasks: Vec<TaskInfo>,
    pub connections: Vec<Connection>,
    pub autoruns: Vec<String>,
    pub files: Vec<FileObservation>,
    /// Đường dẫn IOC (thư mục/tệp) đang tồn tại trên máy.
    pub ioc_paths_present: Vec<IocPathHit>,
    /// Trạng thái Microsoft Defender; `None` = không đọc được (đã ghi vào `probe_errors`) hoặc không phải Windows.
    pub defender: Option<DefenderStatus>,
    /// Nguồn nào không đọc được (vd. không chạy được `schtasks.exe`) - báo cho người dùng, không im lặng.
    pub probe_errors: Vec<String>,
}

/// Microsoft Defender (chỉ đọc: `sc query WinDefend` + khoá chính sách trong registry).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DefenderStatus {
    /// Dịch vụ `WinDefend` đang `RUNNING`.
    pub service_running: bool,
    /// Trạng thái thô của dịch vụ (vd. `STOPPED`) để hiển thị.
    pub service_state: String,
    /// Giá trị chính sách/registry đang tắt Defender (vd. `DisableAntiSpyware = 1`).
    pub disabled_by: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessInfo {
    pub name: String,
    pub pid: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskInfo {
    pub name: String,
    pub command: String,
    pub status: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Connection {
    pub remote_host: String,
    pub remote_port: u16,
    pub state: String,
    pub pid: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileObservation {
    /// Đường dẫn hiển thị (dạng Windows nếu quét qua WSL).
    pub path: String,
    pub sha256: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IocPathHit {
    pub ioc_id: String,
    pub path: String,
}

/// Tách một dòng CSV đơn giản kiểu `"a","b,c","d"` (đầu ra của tasklist/schtasks).
pub fn split_csv_line(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut chars = line.trim_end_matches(['\r', '\n']).chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if in_quotes && chars.peek() == Some(&'"') => {
                current.push('"');
                chars.next();
            }
            '"' => in_quotes = !in_quotes,
            ',' if !in_quotes => fields.push(std::mem::take(&mut current)),
            _ => current.push(c),
        }
    }
    fields.push(current);
    fields
}

/// `tasklist /fo csv /nh` hoặc có tiêu đề: cột 0 = tên ảnh, cột 1 = PID.
pub fn parse_tasklist_csv(text: &str) -> Vec<ProcessInfo> {
    text.lines()
        .filter_map(|line| {
            let fields = split_csv_line(line);
            let pid = fields.get(1)?.trim().parse().ok()?;
            Some(ProcessInfo {
                name: fields.first()?.trim().to_owned(),
                pid,
            })
        })
        .collect()
}

/// `schtasks /query /fo csv /v`: tìm cột theo tiêu đề (lặp lại mỗi thư mục task), dự phòng vị trí 1/8/3.
pub fn parse_schtasks_csv(text: &str) -> Vec<TaskInfo> {
    let mut name_col = 1;
    let mut command_col = 8;
    let mut status_col = 3;
    let mut tasks = Vec::new();
    for line in text.lines() {
        let fields = split_csv_line(line);
        if fields.len() < 3 {
            continue;
        }
        if fields.iter().any(|f| f == "TaskName") {
            for (index, field) in fields.iter().enumerate() {
                match field.as_str() {
                    "TaskName" => name_col = index,
                    "Task To Run" => command_col = index,
                    "Status" => status_col = index,
                    _ => {}
                }
            }
            continue;
        }
        let get = |index: usize| {
            fields
                .get(index)
                .map(|s| s.trim().to_owned())
                .unwrap_or_default()
        };
        let name = get(name_col);
        if name.is_empty() {
            continue;
        }
        let task = TaskInfo {
            name,
            command: get(command_col),
            status: get(status_col),
        };
        if !tasks.contains(&task) {
            tasks.push(task);
        }
    }
    tasks
}

/// `netstat -ano`: `TCP  10.0.0.2:5000  1.2.3.4:8886  ESTABLISHED  9064` (cả IPv6 `[::1]:443`).
pub fn parse_netstat(text: &str) -> Vec<Connection> {
    text.lines()
        .filter_map(|line| {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() != 5 || !parts[0].eq_ignore_ascii_case("TCP") {
                return None;
            }
            let (host, port) = parts[2].rsplit_once(':')?;
            Some(Connection {
                remote_host: host.trim_matches(['[', ']']).to_owned(),
                remote_port: port.parse().ok()?,
                state: parts[3].to_owned(),
                pid: parts[4].parse().ok()?,
            })
        })
        .collect()
}

/// `reg query <khoá Run>`: giữ dòng giá trị `   Ten    REG_SZ    "C:\..."`.
pub fn parse_reg_query(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| line.contains("REG_SZ") || line.contains("REG_EXPAND_SZ"))
        .map(str::to_owned)
        .collect()
}

/// `schtasks /query /xml ONE` (~1 s, thay `/fo csv /v` ~11-13 s): mỗi task là một khối `<!-- \\Tên -->` + `<Task>`.
/// Trạng thái chỉ còn `Ready`/`Disabled` (XML không có `Running`; tiến trình đang chạy đã có `tasklist`).
pub fn parse_schtasks_xml(text: &str) -> Vec<TaskInfo> {
    let mut tasks = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("<!--") {
        let after = &rest[start + 4..];
        let Some(end) = after.find("-->") else { break };
        let name = after[..end].trim().to_owned();
        let body_all = &after[end + 3..];
        let body_end = body_all.find("<!--").unwrap_or(body_all.len());
        let body = &body_all[..body_end];
        rest = &body_all[body_end..];
        if name.is_empty() || !body.contains("<Task") {
            continue;
        }
        let mut commands = Vec::new();
        for exec in elements(body, "Exec") {
            let command = elements(exec, "Command").first().map(|c| xml_unescape(c));
            let args = elements(exec, "Arguments").first().map(|a| xml_unescape(a));
            match (command, args) {
                (Some(c), Some(a)) if !a.is_empty() => {
                    commands.push(format!("{} {}", c.trim(), a.trim()))
                }
                (Some(c), _) => commands.push(c.trim().to_owned()),
                _ => {}
            }
        }
        for handler in elements(body, "ComHandler") {
            if let Some(class) = elements(handler, "ClassId").first() {
                commands.push(format!("COM handler {}", xml_unescape(class).trim()));
            }
        }
        // Chỉ `<Enabled>` là con trực tiếp của `<Settings>` (trigger cũng có `<Enabled>` riêng).
        let disabled = elements(body, "Settings").first().is_some_and(|settings| {
            direct_child_text(settings, "Enabled")
                .is_some_and(|v| v.trim().eq_ignore_ascii_case("false"))
        });
        let task = TaskInfo {
            name: xml_unescape(&name),
            command: commands.join(" ; "),
            status: if disabled { "Disabled" } else { "Ready" }.into(),
        };
        if !tasks.contains(&task) {
            tasks.push(task);
        }
    }
    tasks
}

/// Nội dung mọi phần tử `<tag ...>...</tag>` (không lồng cùng tên). Bộ đọc tối giản cho đầu ra `schtasks`, không phải XML
/// tổng quát: dữ liệu hỏng ⇒ bỏ qua, không panic.
fn elements<'a>(text: &'a str, tag: &str) -> Vec<&'a str> {
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find(&open) {
        let after = &rest[start + open.len()..];
        // `<Exec>` chứ không phải `<ExecutionTimeLimit>`.
        if !after.starts_with(['>', ' ', '\t', '\r', '\n', '/']) {
            rest = after;
            continue;
        }
        let Some(gt) = after.find('>') else { break };
        if after[..gt].ends_with('/') {
            rest = &after[gt + 1..];
            continue;
        }
        let inner = &after[gt + 1..];
        let Some(end) = inner.find(&close) else { break };
        out.push(&inner[..end]);
        rest = &inner[end + close.len()..];
    }
    out
}

/// Văn bản của phần tử con trực tiếp `tag` (bỏ qua phần tử con lồng sâu hơn).
fn direct_child_text<'a>(parent: &'a str, tag: &str) -> Option<&'a str> {
    let mut depth = 0usize;
    let mut i = 0usize;
    let bytes = parent.as_bytes();
    let open = format!("<{tag}>");
    while i < bytes.len() {
        if bytes[i] == b'<' {
            let rest = &parent[i..];
            if depth == 0 && rest.starts_with(&open) {
                let inner = &rest[open.len()..];
                return inner.find('<').map(|end| &inner[..end]);
            }
            let gt = rest.find('>')?;
            let tag_text = &rest[..=gt];
            if tag_text.starts_with("</") {
                depth = depth.saturating_sub(1);
            } else if !tag_text.ends_with("/>")
                && !tag_text.starts_with("<!")
                && !tag_text.starts_with("<?")
            {
                depth += 1;
            }
            i += gt + 1;
        } else {
            i += 1;
        }
    }
    None
}

fn xml_unescape(text: &str) -> String {
    text.replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

/// `sc query <dịch vụ>`: dòng `STATE : 4  RUNNING` ⇒ `RUNNING`.
pub fn parse_sc_state(text: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let (key, value) = line.split_once(':')?;
        (key.trim() == "STATE").then(|| value.split_whitespace().last().unwrap_or("").to_owned())
    })
}

/// `reg query <khoá> /s`: các giá trị `REG_DWORD` khác 0 có tên trong `names` ⇒ `Tên = n`.
pub fn parse_reg_dwords_set(text: &str, names: &[&str]) -> Vec<String> {
    text.lines()
        .filter_map(|line| {
            let parts: Vec<&str> = line.split_whitespace().collect();
            let [name, kind, value] = parts.as_slice() else {
                return None;
            };
            if *kind != "REG_DWORD" || !names.iter().any(|n| n.eq_ignore_ascii_case(name)) {
                return None;
            }
            let n = u32::from_str_radix(value.trim_start_matches("0x"), 16).ok()?;
            (n != 0).then(|| format!("{name} = {n}"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schtasks_xml_reads_commands_and_task_level_enabled_only() {
        let text = "\r\n<Tasks>\r\n<!-- \\infatica -->\r\n<Task version=\"1.2\"><Settings><ExecutionTimeLimit>PT0S</ExecutionTimeLimit>\
<Enabled>false</Enabled><IdleSettings><StopOnIdleEnd>true</StopOnIdleEnd></IdleSettings></Settings><Actions><Exec>\
<Command>C:\\x\\infatica_agent.exe</Command><Arguments>-a &quot;b&quot;</Arguments></Exec></Actions></Task>\r\n\
<!-- \\Microsoft\\Office\\Upd -->\r\n<Task><Settings><IdleSettings><Enabled>false</Enabled></IdleSettings></Settings>\
<Triggers><TimeTrigger><Enabled>false</Enabled></TimeTrigger></Triggers><Actions><ComHandler><ClassId>{1-2}</ClassId>\
</ComHandler></Actions></Task>\r\n</Tasks>";
        let tasks = parse_schtasks_xml(text);
        assert_eq!(tasks.len(), 2, "{tasks:?}");
        assert_eq!(tasks[0].name, "\\infatica");
        assert_eq!(tasks[0].status, "Disabled");
        assert_eq!(tasks[0].command, "C:\\x\\infatica_agent.exe -a \"b\"");
        assert_eq!(
            tasks[1].status, "Ready",
            "Enabled của trigger/IdleSettings không phải của task"
        );
        assert_eq!(tasks[1].command, "COM handler {1-2}");
    }

    #[test]
    fn defender_parsers() {
        let sc = "SERVICE_NAME: WinDefend\r\n        TYPE               : 10  WIN32_OWN_PROCESS\r\n        STATE              : 4  RUNNING\r\n";
        assert_eq!(parse_sc_state(sc).as_deref(), Some("RUNNING"));
        let reg = "HKEY_LOCAL_MACHINE\\SOFTWARE\\Policies\\Microsoft\\Windows Defender\r\n    DisableAntiSpyware    REG_DWORD    0x1\r\n    Other    REG_DWORD    0x1\r\n    DisableRealtimeMonitoring    REG_DWORD    0x0\r\n";
        assert_eq!(
            parse_reg_dwords_set(reg, &["DisableAntiSpyware", "DisableRealtimeMonitoring"]),
            vec!["DisableAntiSpyware = 1"]
        );
    }

    #[test]
    fn csv_handles_quotes_and_commas() {
        assert_eq!(
            split_csv_line(r#""a","b,c","d""e""#),
            vec!["a", "b,c", "d\"e"]
        );
    }

    #[test]
    fn tasklist_parses_and_skips_header() {
        let text = "\"Image Name\",\"PID\"\r\n\"infatica_agent.exe\",\"9064\",\"Console\"\r\n";
        assert_eq!(
            parse_tasklist_csv(text),
            vec![ProcessInfo {
                name: "infatica_agent.exe".into(),
                pid: 9064
            }]
        );
    }

    #[test]
    fn schtasks_uses_header_columns_and_dedups() {
        let header = "\"HostName\",\"TaskName\",\"Next Run Time\",\"Status\",\"Logon Mode\",\"Last Run Time\",\"Last Result\",\"Author\",\"Task To Run\"";
        let row = "\"PC\",\"\\infatica\",\"N/A\",\"Running\",\"Interactive\",\"x\",\"0\",\"N/A\",\"\"\"C:\\Program Files (x86)\\Infatica\\infatica_agent.exe\"\" \"";
        let text = format!("{header}\n{row}\n{header}\n{row}\n");
        let tasks = parse_schtasks_csv(&text);
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].status, "Running");
        assert!(tasks[0].command.contains("infatica_agent.exe"));
    }

    #[test]
    fn netstat_parses_v4_v6_and_ignores_udp() {
        let text = "  TCP    192.168.1.2:53988    89.222.107.247:8886    ESTABLISHED     9064\n  TCP    [::1]:5000    [::1]:443    TIME_WAIT    0\n  UDP    0.0.0.0:5353    *:*    1200\n";
        let conns = parse_netstat(text);
        assert_eq!(conns.len(), 2);
        assert_eq!(conns[0].remote_port, 8886);
        assert_eq!(conns[1].remote_host, "::1");
    }

    #[test]
    fn garbage_input_never_panics() {
        for text in [
            "",
            "\"",
            ",,,,",
            "TCP a b c d",
            "\u{0}\u{1b}[31m",
            "<!--",
            "<!-- x --><Task><Settings><Enabled",
            "<!-- x --><Task><Exec><Command>",
            "<Settings></x></y><Enabled>",
            "STATE :",
            "a REG_DWORD 0xzz",
        ] {
            let _ = (
                parse_tasklist_csv(text),
                parse_schtasks_csv(text),
                parse_netstat(text),
                parse_reg_query(text),
                parse_schtasks_xml(text),
                parse_sc_state(text),
                parse_reg_dwords_set(text, &["a"]),
            );
        }
    }
}
