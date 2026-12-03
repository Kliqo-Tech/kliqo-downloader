use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::{AppError, AppResult};
use crate::models::{DashboardStats, DownloadSummary};

pub fn recover_interrupted(conn: &Connection) -> AppResult<()> {
    conn.execute(
        "UPDATE downloads SET status = 'failed' WHERE status = 'downloading'",
        [],
    )?;
    Ok(())
}

pub fn begin(
    conn: &mut Connection,
    url: &str,
    host: &str,
    format: &str,
    quality: &str,
    limit: u8,
) -> AppResult<String> {
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    if stats(&tx)?.in_progress >= i64::from(limit) {
        return Err(AppError::DownloadLimit);
    }
    let id = tx.query_row(
        "INSERT INTO downloads (id, source_url, title, format, quality, status)
         VALUES (lower(hex(randomblob(16))), ?1, ?2, ?3, ?4, 'downloading') RETURNING id",
        params![url, host, format, quality],
        |row| row.get(0),
    )?;
    tx.commit()?;
    Ok(id)
}

pub fn complete(
    conn: &Connection,
    id: &str,
    title: &str,
    path: &str,
    size: i64,
    keep: bool,
) -> AppResult<()> {
    if keep {
        conn.execute(
            "UPDATE downloads SET status = 'completed', title = ?2, output_path = ?3,
             file_size = ?4, completed_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE id = ?1",
            params![id, title, path, size],
        )?;
    } else {
        conn.execute("DELETE FROM downloads WHERE id = ?1", [id])?;
    }
    Ok(())
}

pub fn fail(conn: &Connection, id: &str, keep: bool) -> AppResult<()> {
    let sql = if keep {
        "UPDATE downloads SET status = 'failed' WHERE id = ?1"
    } else {
        "DELETE FROM downloads WHERE id = ?1"
    };
    conn.execute(sql, [id])?;
    Ok(())
}

pub fn completed_output(conn: &Connection, id: &str) -> AppResult<Option<String>> {
    Ok(conn
        .query_row(
            "SELECT output_path FROM downloads
         WHERE id = ?1 AND status = 'completed' AND output_path IS NOT NULL",
            [id],
            |row| row.get(0),
        )
        .optional()?)
}

pub fn stats(conn: &Connection) -> AppResult<DashboardStats> {
    Ok(conn.query_row(
        "SELECT
            COALESCE(SUM(status = 'completed'), 0),
            COALESCE(SUM(status IN ('queued','fetching_metadata','downloading','processing','converting')), 0),
            COALESCE(SUM(status = 'failed'), 0),
            COALESCE(SUM(CASE WHEN status = 'completed' THEN file_size END), 0)
         FROM downloads",
        [],
        |r| {
            Ok(DashboardStats { completed: r.get(0)?, in_progress: r.get(1)?, failed: r.get(2)?, total_bytes: r.get(3)? })
        },
    )?)
}

pub fn recent(conn: &Connection, limit: u32) -> AppResult<Vec<DownloadSummary>> {
    let mut stmt = conn.prepare(
        "SELECT id, title, format, quality, status, output_path, file_size, created_at, completed_at
         FROM downloads ORDER BY created_at DESC LIMIT ?1",
    )?;
    let rows = stmt.query_map(params![limit], summary)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn available(conn: &Connection) -> AppResult<Vec<DownloadSummary>> {
    let mut stmt = conn.prepare(
        "SELECT id, title, format, quality, status, output_path, file_size, created_at, completed_at
         FROM downloads WHERE status NOT IN ('failed', 'cancelled')
         AND (status != 'completed' OR output_path IS NOT NULL)
         ORDER BY created_at DESC, rowid DESC",
    )?;
    let rows = stmt.query_map([], summary)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn clear_output(conn: &Connection, id: &str) -> AppResult<()> {
    conn.execute(
        "UPDATE downloads SET output_path = NULL WHERE id = ?1",
        [id],
    )?;
    Ok(())
}

fn summary(row: &Row<'_>) -> rusqlite::Result<DownloadSummary> {
    Ok(DownloadSummary {
        id: row.get(0)?,
        title: row.get(1)?,
        format: row.get(2)?,
        quality: row.get(3)?,
        status: row.get(4)?,
        output_path: row.get(5)?,
        file_size: row.get(6)?,
        created_at: row.get(7)?,
        completed_at: row.get(8)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::database::Database;

    fn insert(conn: &Connection, id: &str, status: &str, size: Option<i64>) {
        conn.execute(
            "INSERT INTO downloads (id, source_url, title, format, quality, status, file_size)
             VALUES (?1, 'https://e.com/v', ?1, 'mp4', '1080', ?2, ?3)",
            params![id, status, size],
        )
        .unwrap();
    }

    #[test]
    fn computes_stats() {
        let db = Database::in_memory().unwrap();
        let conn = db.conn().unwrap();
        assert_eq!(stats(&conn).unwrap().completed, 0);

        insert(&conn, "a", "completed", Some(100));
        insert(&conn, "b", "completed", Some(50));
        insert(&conn, "c", "downloading", Some(999));
        insert(&conn, "d", "queued", None);
        insert(&conn, "e", "failed", None);

        let s = stats(&conn).unwrap();
        assert_eq!(
            (s.completed, s.in_progress, s.failed, s.total_bytes),
            (2, 2, 1, 150)
        );
        assert_eq!(recent(&conn, 3).unwrap().len(), 3);
    }

    #[test]
    fn completed_output_only_returns_saved_files() {
        let db = Database::in_memory().unwrap();
        let conn = db.conn().unwrap();
        insert(&conn, "complete", "completed", Some(100));
        insert(&conn, "active", "downloading", None);
        conn.execute("UPDATE downloads SET output_path = '/saved/video.mp4'", [])
            .unwrap();

        assert_eq!(
            completed_output(&conn, "complete").unwrap().as_deref(),
            Some("/saved/video.mp4")
        );
        assert_eq!(completed_output(&conn, "active").unwrap(), None);
        assert_eq!(completed_output(&conn, "unknown").unwrap(), None);
    }

    #[test]
    fn rejects_unknown_status() {
        let db = Database::in_memory().unwrap();
        let conn = db.conn().unwrap();
        let res = conn.execute(
            "INSERT INTO downloads (id, source_url, title, format, quality, status) VALUES ('x','u','t','mp4','1080','bogus')",
            [],
        );
        assert!(res.is_err());
    }
}
