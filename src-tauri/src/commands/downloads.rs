use std::path::Path;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_opener::OpenerExt;

use crate::errors::{AppError, AppResult};
use crate::models::DownloadSummary;
use crate::services::downloads::{self, DownloadProgress, DownloadRequest};
use crate::services::media::{self, MediaMetadata};
use crate::{repositories, state::AppState};

#[derive(Serialize, Clone)]
struct ProgressEvent<'a> {
    id: &'a str,
    #[serde(flatten)]
    progress: DownloadProgress,
}

#[tauri::command]
pub async fn start_download(app: AppHandle, request: DownloadRequest) -> AppResult<String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let refresh = || {
            let _ = app.emit("downloads-changed", ());
        };
        downloads::start(&state, request, refresh, |id, progress| {
            let _ = app.emit("download-progress", ProgressEvent { id, progress });
        })
    })
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
}

#[tauri::command]
pub async fn open_download(app: AppHandle, id: String, reveal: bool) -> AppResult<()> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let missing = || AppError::NotFound("arquivo do download".into());
        let output = repositories::downloads::completed_output(&*state.db.conn()?, &id)?
            .ok_or_else(missing)?;
        let path = Path::new(&output);
        if !path.is_absolute() || !path.symlink_metadata().is_ok_and(|info| info.is_file()) {
            return Err(missing());
        }

        if reveal {
            app.opener().reveal_item_in_dir(path)
        } else {
            app.opener().open_path(output, None::<&str>)
        }
        .map_err(|_| AppError::Internal("falha ao abrir o arquivo do download".into()))
    })
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
}

#[tauri::command]
pub async fn get_media_metadata(app: AppHandle, input: String) -> AppResult<MediaMetadata> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        media::metadata(&state.engines, &input)
    })
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
}

#[tauri::command]
pub async fn list_downloads(app: AppHandle) -> AppResult<Vec<DownloadSummary>> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let conn = state.db.conn()?;
        repositories::downloads::available(&conn)
    })
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
}

#[tauri::command]
pub async fn delete_download_file(app: AppHandle, id: String) -> AppResult<()> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        downloads::delete_file(&state.db, &id)?;
        let _ = app.emit("downloads-changed", ());
        Ok(())
    })
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
}
