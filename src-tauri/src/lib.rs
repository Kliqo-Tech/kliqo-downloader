//! Kliqo Downloader — backend nativo.
//!
//! Camadas: `domain` (regras puras) → `services` (casos de uso) →
//! `repositories` / `infrastructure` (SQLite, processos, motores) →
//! `commands` (ponte IPC com o frontend).

mod commands;
mod domain;
mod errors;
mod infrastructure;
mod models;
mod repositories;
mod services;
mod state;

use tauri::Manager;

use infrastructure::database::Database;
use infrastructure::engines::EngineLocator;
use state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let paths = app.path();
            let data_dir = paths.app_data_dir()?;
            let engines_dir = data_dir.join("engines");
            std::fs::create_dir_all(&engines_dir)?;

            let db = Database::open(&data_dir.join("kliqo.db"))?;
            repositories::downloads::recover_interrupted(&*db.conn()?)?;
            app.manage(AppState {
                db,
                engines: EngineLocator::new(engines_dir),
                data_dir,
                default_download_dir: paths.download_dir().ok(),
                installing: Default::default(),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app::get_app_info,
            commands::app::get_engine_status,
            commands::app::get_dashboard_stats,
            commands::app::list_recent_downloads,
            commands::app::validate_url,
            commands::engines::install_engine,
            commands::downloads::start_download,
            commands::downloads::get_media_metadata,
            commands::downloads::open_download,
            commands::downloads::list_downloads,
            commands::downloads::delete_download_file,
            commands::settings::get_settings,
            commands::settings::set_setting,
        ])
        .run(tauri::generate_context!())
        .expect("falha ao iniciar o Kliqo Downloader");
}
