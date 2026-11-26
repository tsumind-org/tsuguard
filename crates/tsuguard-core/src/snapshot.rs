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
    /// Nguồn nào không đọc được (vd. không chạy được `schtasks.exe`) - báo cho người dùng, không im lặng.
    pub probe_errors: Vec<String>,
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

#[cfg(test)]
mod tests {
    use super::*;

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
        for text in ["", "\"", ",,,,", "TCP a b c d", "\u{0}\u{1b}[31m"] {
            let _ = (
                parse_tasklist_csv(text),
                parse_schtasks_csv(text),
                parse_netstat(text),
                parse_reg_query(text),
            );
        }
    }
}
