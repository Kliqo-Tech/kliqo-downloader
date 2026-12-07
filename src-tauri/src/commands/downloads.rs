use std::path::Path;
use std::sync::{
    atomic::{AtomicU8, Ordering},
    Arc,
};
use std::time::Duration;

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
        let id = downloads::enqueue(&state, request)?;
        refresh(&app);
        Ok(id)
    })
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
}

#[tauri::command]
pub async fn cancel_download(app: AppHandle, id: String) -> AppResult<()> {
    tauri::async_runtime::spawn_blocking(move || {
        downloads::cancel(&app.state::<AppState>(), &id)?;
        refresh(&app);
        Ok(())
    })
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
}

pub fn run_queue(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_millis(500));
        loop {
            interval.tick().await;
            let app = app.clone();
            let _ = tauri::async_runtime::spawn_blocking(move || dispatch(&app)).await;
        }
    });
}

pub fn stop_queue(app: &AppHandle, api: tauri::ExitRequestApi) {
    let state = app.state::<AppState>();
    if state.shutting_down.load(Ordering::Acquire) {
        return;
    }
    api.prevent_exit();
    state.shutting_down.store(true, Ordering::Release);
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        loop {
            let done = {
                let state = app.state::<AppState>();
                let Ok(running) = state.running_downloads.lock() else {
                    break;
                };
                for signal in running.values() {
                    let _ = signal.compare_exchange(
                        downloads::RUNNING,
                        downloads::PAUSING,
                        Ordering::AcqRel,
                        Ordering::Acquire,
                    );
                }
                running.is_empty()
            };
            if done {
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        app.exit(0);
    });
}

fn dispatch(app: &AppHandle) -> AppResult<()> {
    let state = app.state::<AppState>();
    let options =
        crate::services::settings::get_all(&state.db, state.default_download_dir.as_deref())?;
    let limit = options["maxConcurrentDownloads"].parse().unwrap_or(2);
    loop {
        let mut running = state
            .running_downloads
            .lock()
            .map_err(|_| AppError::Internal("fila indisponível".into()))?;
        if state.shutting_down.load(Ordering::Acquire) {
            return Ok(());
        }
        let Some(job) = repositories::downloads::claim(&mut *state.db.conn()?, limit)? else {
            return Ok(());
        };
        let signal = Arc::new(AtomicU8::new(downloads::RUNNING));
        running.insert(job.id.clone(), signal.clone());
        drop(running);
        refresh(app);

        let app = app.clone();
        tauri::async_runtime::spawn_blocking(move || {
            let state = app.state::<AppState>();
            let id = job.id.clone();
            let result = downloads::execute(&state, job, &signal, |id, progress| {
                let _ = app.emit("download-progress", ProgressEvent { id, progress });
            });
            if let Ok(mut running) = state.running_downloads.lock() {
                running.remove(&id);
            }
            let _ = app.emit(
                "download-result",
                DownloadResult {
                    name: result.as_ref().ok().map(String::as_str),
                    error: result.as_ref().err().map(AppError::code),
                },
            );
            refresh(&app);
        });
    }
}

#[derive(Clone, Serialize)]
struct DownloadResult<'a> {
    name: Option<&'a str>,
    error: Option<&'static str>,
}

pub(super) fn refresh(app: &AppHandle) {
    let _ = app.emit("downloads-changed", ());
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
pub async fn list_downloads(app: AppHandle, history: bool) -> AppResult<Vec<DownloadSummary>> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let conn = state.db.conn()?;
        repositories::downloads::library(&conn, history)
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
