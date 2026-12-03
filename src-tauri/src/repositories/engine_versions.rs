use rusqlite::{params, Connection};

use crate::errors::AppResult;

pub fn upsert(conn: &Connection, engine: &str, version: &str, path: Option<&str>) -> AppResult<()> {
    conn.execute(
        "INSERT INTO engine_versions (engine, version, path) VALUES (?1, ?2, ?3)
         ON CONFLICT(engine) DO UPDATE SET
            version = excluded.version,
            path = excluded.path,
            updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE engine_versions.version IS NOT excluded.version
            OR engine_versions.path IS NOT excluded.path",
        params![engine, version, path],
    )?;
    Ok(())
}
