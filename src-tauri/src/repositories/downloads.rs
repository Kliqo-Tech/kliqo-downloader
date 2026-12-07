use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::{AppError, AppResult};
use crate::models::{DashboardStats, DownloadSummary};

pub struct QueuedDownload {
    pub id: String,
    pub url: String,
    pub format: String,
    pub quality: String,
    pub destination: String,
    pub keep_history: bool,
}

pub fn recover_interrupted(conn: &Connection) -> AppResult<()> {
    conn.execute(
        "UPDATE downloads SET status = CASE WHEN destination IS NULL THEN 'failed' ELSE 'queued' END
         WHERE status IN ('downloading', 'processing', 'fetching_metadata', 'converting')",
        [],
    )?;
    Ok(())
}

pub struct NewDownload<'a> {
    pub url: &'a str,
    pub title: &'a str,
    pub format: &'a str,
    pub quality: &'a str,
    pub destination: &'a str,
    pub keep_history: bool,
}

pub fn enqueue(conn: &Connection, download: NewDownload<'_>) -> AppResult<String> {
    let mut stmt = conn.prepare(
        "SELECT output_path FROM downloads
         WHERE source_url = ?1 AND format = ?2 AND quality = ?3
         AND status IN ('queued', 'downloading', 'completed') AND (status != 'completed' OR output_path IS NOT NULL)",
    )?;
    let candidates = stmt.query_map(
        params![download.url, download.format, download.quality],
        |row| row.get::<_, Option<String>>(0),
    )?;
    for candidate in candidates {
        let exists = match candidate? {
            Some(path) => std::path::Path::new(&path).is_file(),
            None => true,
        };
        if exists {
            return Err(AppError::DuplicateDownload);
        }
    }
    Ok(conn.query_row(
        "INSERT INTO downloads (id, source_url, title, format, quality, status, destination, keep_history)
         VALUES (lower(hex(randomblob(16))), ?1, ?2, ?3, ?4, 'queued', ?5, ?6) RETURNING id",
        params![download.url, download.title, download.format, download.quality, download.destination, download.keep_history],
        |row| row.get(0),
    )?)
}

pub fn claim(conn: &mut Connection, limit: u8) -> AppResult<Option<QueuedDownload>> {
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let active: i64 = tx.query_row(
        "SELECT COUNT(*) FROM downloads WHERE status IN ('downloading','processing','converting','fetching_metadata')",
        [], |row| row.get(0),
    )?;
    if active >= i64::from(limit) {
        return Ok(None);
    }
    let download = tx
        .query_row(
            "UPDATE downloads SET status = 'downloading' WHERE id = (
            SELECT id FROM downloads WHERE status = 'queued' AND destination IS NOT NULL
            ORDER BY priority DESC, created_at, rowid LIMIT 1
         ) RETURNING id, source_url, format, quality, destination, keep_history",
            [],
            |row| {
                Ok(QueuedDownload {
                    id: row.get(0)?,
                    url: row.get(1)?,
                    format: row.get(2)?,
                    quality: row.get(3)?,
                    destination: row.get(4)?,
                    keep_history: row.get(5)?,
                })
            },
        )
        .optional()?;
    tx.commit()?;
    Ok(download)
}

pub fn cancel_pending(conn: &Connection, id: &str) -> AppResult<Option<String>> {
    let job = conn
        .query_row(
            "UPDATE downloads SET status = 'cancelled'
         WHERE id = ?1 AND status = 'queued' AND destination IS NOT NULL
         RETURNING destination, keep_history",
            [id],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, bool>(1)?)),
        )
        .optional()?;
    if let Some((_, false)) = &job {
        conn.execute("DELETE FROM downloads WHERE id = ?1", [id])?;
    }
    Ok(job.map(|(destination, _)| destination))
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

pub fn fail(conn: &Connection, id: &str, keep: bool, cancelled: bool) -> AppResult<()> {
    if keep {
        conn.execute(
            "UPDATE downloads SET status = ?2 WHERE id = ?1",
            params![id, if cancelled { "cancelled" } else { "failed" }],
        )?;
    } else {
        conn.execute("DELETE FROM downloads WHERE id = ?1", [id])?;
    }
    Ok(())
}

pub fn requeue(conn: &Connection, id: &str) -> AppResult<()> {
    conn.execute("UPDATE downloads SET status = 'queued' WHERE id = ?1", [id])?;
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

pub fn library(conn: &Connection, history: bool) -> AppResult<Vec<DownloadSummary>> {
    let mut stmt = conn.prepare(
        "SELECT id, title, format, quality, status, output_path, file_size, created_at, completed_at
         FROM downloads WHERE
           (?1 AND status IN ('completed','failed','cancelled'))
           OR (NOT ?1 AND status NOT IN ('failed','cancelled')
               AND (status != 'completed' OR output_path IS NOT NULL))
         ORDER BY created_at DESC, rowid DESC",
    )?;
    let rows = stmt.query_map([history], summary)?;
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
    fn queue_claims_in_order_and_recovers_interrupted_jobs() {
        let db = Database::in_memory().unwrap();
        let mut conn = db.conn().unwrap();
        let insert_job = |conn: &Connection, url| {
            enqueue(
                conn,
                NewDownload {
                    url,
                    title: "video",
                    format: "mp4",
                    quality: "1080",
                    destination: "/media",
                    keep_history: true,
                },
            )
        };
        let first = insert_job(&conn, "https://example.com/1").unwrap();
        let second = insert_job(&conn, "https://example.com/2").unwrap();
        assert!(matches!(
            insert_job(&conn, "https://example.com/1"),
            Err(AppError::DuplicateDownload)
        ));
        assert_eq!(claim(&mut conn, 1).unwrap().unwrap().id, first);
        assert!(claim(&mut conn, 1).unwrap().is_none());
        recover_interrupted(&conn).unwrap();
        assert_eq!(claim(&mut conn, 2).unwrap().unwrap().id, first);
        assert_eq!(claim(&mut conn, 2).unwrap().unwrap().id, second);
        assert!(cancel_pending(&conn, &second).unwrap().is_none());
        requeue(&conn, &second).unwrap();
        assert_eq!(
            cancel_pending(&conn, &second).unwrap().as_deref(),
            Some("/media")
        );
        assert!(claim(&mut conn, 2).unwrap().is_none());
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
