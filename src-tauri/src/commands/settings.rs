use std::collections::HashMap;

use tauri::State;

use crate::errors::AppResult;
use crate::services;
use crate::state::AppState;

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> AppResult<HashMap<String, String>> {
    services::settings::get_all(&state.db, state.default_download_dir.as_deref())
}

#[tauri::command]
pub fn set_setting(state: State<'_, AppState>, key: String, value: String) -> AppResult<()> {
    services::settings::set(&state.db, &key, &value)
}
