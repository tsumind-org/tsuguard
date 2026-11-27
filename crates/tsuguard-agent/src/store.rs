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
    #[serde(flatten)]
    pub alert: Alert,
    pub first_seen: i64,
    pub last_seen: i64,
    pub count: i64,
    /// Kênh đã báo: `toast`, `notify-send`, `history` (không tới được màn hình), `suppressed` (giới hạn tần suất).
    pub delivery: Option<String>,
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
                "UPDATE alerts SET last_seen = ?1, count = count + 1 WHERE id = ?2",
                params![now, id],
            )?;
            return Ok(false);
        }
        self.conn.execute(
            "INSERT INTO alerts (key, location, sensor, severity, title, body, first_seen, last_seen)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)",
            params![
                alert.key,
                alert.location,
                alert.sensor,
                alert.severity,
                alert.title,
                alert.body,
                now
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
        let mut stmt = self.conn.prepare(
            "SELECT key, sensor, severity, title, body, location, first_seen, last_seen, count, delivery
             FROM alerts ORDER BY last_seen DESC, id DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![i64::try_from(limit).unwrap_or(i64::MAX)], |row| {
            Ok(StoredAlert {
                alert: Alert {
                    key: row.get(0)?,
                    sensor: row.get(1)?,
                    severity: row.get(2)?,
                    title: row.get(3)?,
                    body: row.get(4)?,
                    location: row.get(5)?,
                },
                first_seen: row.get(6)?,
                last_seen: row.get(7)?,
                count: row.get(8)?,
                delivery: row.get(9)?,
            })
        })?;
        rows.collect()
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
