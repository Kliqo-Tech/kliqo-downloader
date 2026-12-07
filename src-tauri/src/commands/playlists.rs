use tauri::{AppHandle, Manager};

use crate::errors::{AppError, AppResult};
use crate::services::playlists::{self, Playlist, PlaylistRequest};
use crate::state::AppState;

#[tauri::command]
pub async fn inspect_playlist(app: AppHandle, input: String) -> AppResult<Playlist> {
    tauri::async_runtime::spawn_blocking(move || {
        playlists::inspect(&app.state::<AppState>(), &input)
    })
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
}

#[tauri::command]
pub async fn enqueue_playlist(app: AppHandle, playlist: PlaylistRequest) -> AppResult<usize> {
    tauri::async_runtime::spawn_blocking(move || {
        let count = playlists::enqueue(&app.state::<AppState>(), playlist)?;
        super::downloads::refresh(&app);
        Ok(count)
    })
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
}
