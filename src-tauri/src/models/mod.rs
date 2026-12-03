//! Estruturas trafegadas pelo IPC (serializadas em camelCase para o frontend).

use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub identifier: String,
    pub os: &'static str,
    pub arch: &'static str,
    pub data_dir: String,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardStats {
    pub completed: i64,
    pub in_progress: i64,
    pub failed: i64,
    pub total_bytes: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadSummary {
    pub id: String,
    pub title: String,
    pub format: String,
    pub quality: String,
    pub status: String,
    pub output_path: Option<String>,
    pub file_size: Option<i64>,
    pub created_at: String,
    pub completed_at: Option<String>,
}
