//! SQLite của daemon (P3): CHỈ dữ liệu đã che (`Alert`). Tệp 600 trong thư mục dữ liệu 700.

use crate::alert::Alert;
use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;
use std::path::Path;

pub struct Store {
    conn: Connection,
}

#[derive(Debug, Clone, Serialize)]
pub struct StoredAlert {
    /// Khoá ổn định trong SQLite - khay chỉ gửi số này khi yêu cầu thao tác.
    pub id: i64,
    #[serde(flatten)]
    pub alert: Alert,
    pub first_seen: i64,
    pub last_seen: i64,
    pub count: i64,
    /// Kênh đã báo: `toast`, `notify-send`, `history` (không tới được màn hình), `suppressed` (giới hạn tần suất).
    pub delivery: Option<String>,
    /// Đã xử lý: `gitignored`, `false_positive` (P4a). `None` = còn mở.
    pub resolution: Option<String>,
    pub resolved_at: Option<i64>,
}

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS alerts (
    id INTEGER PRIMARY KEY,
    key TEXT NOT NULL,
    location TEXT NOT NULL,
    sensor TEXT NOT NULL,
    severity TEXT NOT NULL,
    title TEXT NOT NULL,
    body TEXT NOT NULL,
    first_seen INTEGER NOT NULL,
    last_seen INTEGER NOT NULL,
    count INTEGER NOT NULL DEFAULT 1,
    delivery TEXT,
    UNIQUE (key, location)
);
CREATE INDEX IF NOT EXISTS alerts_last_seen ON alerts (last_seen);
";

/// Cột thêm sau P3 (SQLite cũ của P3 được nâng tại chỗ khi mở).
const ADDED_COLUMNS: &[(&str, &str)] = &[
    ("path", "TEXT"),
    ("resolution", "TEXT"),
    ("resolved_at", "INTEGER"),
    ("rule", "TEXT"),
];

const SELECT: &str = "SELECT id, key, sensor, severity, title, body, location, first_seen, last_seen, count, delivery,
     path, resolution, resolved_at, rule FROM alerts";

fn row_to_alert(row: &rusqlite::Row<'_>) -> rusqlite::Result<StoredAlert> {
    Ok(StoredAlert {
        id: row.get(0)?,
        alert: Alert {
            key: row.get(1)?,
            sensor: row.get(2)?,
            severity: row.get(3)?,
            title: row.get(4)?,
            body: row.get(5)?,
            location: row.get(6)?,
            path: row.get(11)?,
            rule: row.get(14)?,
        },
        first_seen: row.get(7)?,
        last_seen: row.get(8)?,
        count: row.get(9)?,
        delivery: row.get(10)?,
        resolution: row.get(12)?,
        resolved_at: row.get(13)?,
    })
}

impl Store {
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        if let Some(dir) = path.parent() {
            let _ = crate::paths::create_private_dir(dir);
        }
        // Tạo tệp trước với quyền 600 để SQLite không tạo theo umask.
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create(true).truncate(false);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        if let Err(e) = options.open(path) {
            return Err(rusqlite::Error::ToSqlConversionFailure(Box::new(e)));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
        }
        Self::with(Connection::open(path)?)
    }

    pub fn in_memory() -> rusqlite::Result<Self> {
        Self::with(Connection::open_in_memory()?)
    }

    fn with(conn: Connection) -> rusqlite::Result<Self> {
        conn.execute_batch(SCHEMA)?;
        let existing: Vec<String> = conn
            .prepare("SELECT name FROM pragma_table_info('alerts')")?
            .query_map([], |row| row.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        for (name, kind) in ADDED_COLUMNS {
            if !existing.iter().any(|c| c == name) {
                // Tên cột là hằng trong mã, không đến từ dữ liệu.
                conn.execute_batch(&format!("ALTER TABLE alerts ADD COLUMN {name} {kind}"))?;
            }
        }
        Ok(Self { conn })
    }

    /// Ghi cảnh báo. `true` = lần đầu thấy (key, location) này - nên báo; `false` = đã biết, chỉ cập nhật đếm.
    pub fn record(&self, alert: &Alert, now: i64) -> rusqlite::Result<bool> {
        let existing: Option<i64> = self
            .conn
            .query_row(
                "SELECT id FROM alerts WHERE key = ?1 AND location = ?2",
                params![alert.key, alert.location],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(id) = existing {
            self.conn.execute(
                "UPDATE alerts SET last_seen = ?1, count = count + 1, path = COALESCE(?3, path) WHERE id = ?2",
                params![now, id, alert.path],
            )?;
            return Ok(false);
        }
        self.conn.execute(
            "INSERT INTO alerts (key, location, sensor, severity, title, body, first_seen, last_seen, path, rule)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7, ?8, ?9)",
            params![
                alert.key,
                alert.location,
                alert.sensor,
                alert.severity,
                alert.title,
                alert.body,
                now,
                alert.path,
                alert.rule
            ],
        )?;
        Ok(true)
    }

    pub fn set_delivery(&self, alert: &Alert, delivery: &str) -> rusqlite::Result<()> {
        self.conn.execute(
            "UPDATE alerts SET delivery = ?1 WHERE key = ?2 AND location = ?3",
            params![delivery, alert.key, alert.location],
        )?;
        Ok(())
    }

    /// Mới nhất trước.
    pub fn recent(&self, limit: usize) -> rusqlite::Result<Vec<StoredAlert>> {
        let mut stmt = self.conn.prepare(&format!(
            "{SELECT} ORDER BY last_seen DESC, id DESC LIMIT ?1"
        ))?;
        let rows = stmt.query_map(
            params![i64::try_from(limit).unwrap_or(i64::MAX)],
            row_to_alert,
        )?;
        rows.collect()
    }

    pub fn get(&self, id: i64) -> rusqlite::Result<Option<StoredAlert>> {
        self.conn
            .query_row(
                &format!("{SELECT} WHERE id = ?1"),
                params![id],
                row_to_alert,
            )
            .optional()
    }

    /// Đánh dấu đã xử lý. `false` = không có cảnh báo này.
    pub fn resolve(&self, id: i64, resolution: &str, now: i64) -> rusqlite::Result<bool> {
        let changed = self.conn.execute(
            "UPDATE alerts SET resolution = ?1, resolved_at = ?2 WHERE id = ?3",
            params![resolution, now, id],
        )?;
        Ok(changed > 0)
    }

    pub fn count(&self) -> rusqlite::Result<i64> {
        self.conn
            .query_row("SELECT COUNT(*) FROM alerts", [], |row| row.get(0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alert(key: &str, location: &str) -> Alert {
        Alert {
            key: key.into(),
            sensor: "S4".into(),
            severity: "cao".into(),
            title: "t".into(),
            body: "b".into(),
            location: location.into(),
            path: Some(format!("/tmp/{location}")),
            rule: Some("github-pat".into()),
        }
    }

    #[test]
    fn dedupes_by_key_and_location() -> rusqlite::Result<()> {
        let store = Store::in_memory()?;
        assert!(store.record(&alert("fp1", "a/.env dòng 1"), 10)?);
        assert!(!store.record(&alert("fp1", "a/.env dòng 1"), 20)?);
        assert!(store.record(&alert("fp1", "b/.env dòng 1"), 30)?);
        store.set_delivery(&alert("fp1", "a/.env dòng 1"), "toast")?;
        let recent = store.recent(10)?;
        assert_eq!(recent.len(), 2);
        assert_eq!(recent[0].alert.location, "b/.env dòng 1");
        assert_eq!(recent[1].count, 2);
        assert_eq!(recent[1].delivery.as_deref(), Some("toast"));
        let id = recent[1].id;
        assert!(store.resolve(id, "gitignored", 40)?);
        let got = store.get(id)?.map(|a| (a.resolution, a.resolved_at));
        assert_eq!(got, Some((Some("gitignored".into()), Some(40))));
        assert!(!store.resolve(9999, "x", 1)?);
        Ok(())
    }

    #[test]
    fn upgrades_p3_schema_in_place() -> rusqlite::Result<()> {
        let conn = Connection::open_in_memory()?;
        conn.execute_batch(
            "CREATE TABLE alerts (id INTEGER PRIMARY KEY, key TEXT NOT NULL, location TEXT NOT NULL,
             sensor TEXT NOT NULL, severity TEXT NOT NULL, title TEXT NOT NULL, body TEXT NOT NULL,
             first_seen INTEGER NOT NULL, last_seen INTEGER NOT NULL, count INTEGER NOT NULL DEFAULT 1,
             delivery TEXT, UNIQUE (key, location));
             INSERT INTO alerts (key, location, sensor, severity, title, body, first_seen, last_seen)
             VALUES ('k', 'l', 'S4', 'cao', 't', 'b', 1, 1);",
        )?;
        let store = Store::with(conn)?;
        let old = store.recent(5)?;
        assert_eq!(old.len(), 1);
        assert_eq!(old[0].alert.path, None);
        assert_eq!(old[0].resolution, None);
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn file_is_private() -> Result<(), Box<dyn std::error::Error>> {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("tsuguard-store-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("agent.sqlite");
        Store::open(&path)?.record(&alert("k", "l"), 1)?;
        assert_eq!(
            std::fs::metadata(&path)?.permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(std::fs::metadata(&dir)?.permissions().mode() & 0o777, 0o700);
        Ok(())
    }
}
