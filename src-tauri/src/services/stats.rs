use crate::errors::AppResult;
use crate::infrastructure::database::Database;
use crate::models::{DashboardStats, DownloadSummary};
use crate::repositories;

pub fn dashboard(db: &Database) -> AppResult<DashboardStats> {
    repositories::downloads::stats(&*db.conn()?)
}

pub fn recent(db: &Database, limit: u32) -> AppResult<Vec<DownloadSummary>> {
    repositories::downloads::recent(&*db.conn()?, limit.clamp(1, 50))
}
