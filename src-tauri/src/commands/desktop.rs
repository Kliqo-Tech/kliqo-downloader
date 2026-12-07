use tauri::{AppHandle, Manager};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_notification::NotificationExt;

use crate::domain::url;
use crate::errors::{AppError, AppResult};
use crate::services::settings;
use crate::state::AppState;

#[tauri::command]
pub async fn read_clipboard_link(app: AppHandle) -> AppResult<Option<String>> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let values = settings::get_all(&state.db, state.default_download_dir.as_deref())?;
        if values["clipboardWatch"] != "true" {
            return Ok(None);
        }
        Ok(app
            .clipboard()
            .read_text()
            .ok()
            .and_then(|text| url::validate(&text).ok())
            .map(|media| media.url))
    })
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
}

#[tauri::command]
pub async fn notify_download(
    app: AppHandle,
    success: bool,
    title: String,
    message: String,
) -> AppResult<()> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let values = settings::get_all(&state.db, state.default_download_dir.as_deref())?;
        let key = if success {
            "notifyOnComplete"
        } else {
            "notifyOnFailure"
        };
        if values[key] == "true" {
            app.notification()
                .builder()
                .title(title.chars().take(120).collect::<String>())
                .body(message.chars().take(240).collect::<String>())
                .show()
                .map_err(|_| AppError::Internal("notificação indisponível".into()))?;
        }
        Ok(())
    })
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
}
