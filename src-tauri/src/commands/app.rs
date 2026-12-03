use tauri::{AppHandle, State};

use crate::domain::url::{self, ValidatedUrl};
use crate::errors::{AppError, AppResult};
use crate::infrastructure::engines::EngineStatus;
use crate::models::{AppInfo, DashboardStats, DownloadSummary};
use crate::services;
use crate::state::AppState;

#[tauri::command]
pub fn get_app_info(app: AppHandle, state: State<'_, AppState>) -> AppInfo {
    let pkg = app.package_info();
    AppInfo {
        name: pkg.name.clone(),
        version: pkg.version.to_string(),
        identifier: app.config().identifier.clone(),
        os: std::env::consts::OS,
        arch: std::env::consts::ARCH,
        data_dir: state.data_dir.to_string_lossy().into_owned(),
    }
}

/// Executa os binários com `--version`; roda em thread de bloqueio para não
/// travar a interface (RNF002/RNF003).
#[tauri::command]
pub async fn get_engine_status(app: AppHandle) -> AppResult<Vec<EngineStatus>> {
    use tauri::Manager;
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        services::engines::check_all(&state.engines, &state.db)
    })
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
}

#[tauri::command]
pub fn get_dashboard_stats(state: State<'_, AppState>) -> AppResult<DashboardStats> {
    services::stats::dashboard(&state.db)
}

#[tauri::command]
pub fn list_recent_downloads(
    state: State<'_, AppState>,
    limit: Option<u32>,
) -> AppResult<Vec<DownloadSummary>> {
    services::stats::recent(&state.db, limit.unwrap_or(5))
}

#[tauri::command]
pub fn validate_url(input: String) -> AppResult<ValidatedUrl> {
    url::validate(&input).map_err(|e| AppError::Validation(e.message().into()))
}
