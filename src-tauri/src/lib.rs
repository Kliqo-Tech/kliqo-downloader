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

use fs2::FileExt;
use tauri::Manager;

use infrastructure::database::Database;
use infrastructure::engines::EngineLocator;
use state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let paths = app.path();
            let data_dir = paths.app_data_dir()?;
            let engines_dir = data_dir.join("engines");
            std::fs::create_dir_all(&engines_dir)?;

            let instance = std::fs::OpenOptions::new()
                .create(true)
                .truncate(false)
                .read(true)
                .write(true)
                .open(data_dir.join("instance.lock"))?;
            FileExt::try_lock_exclusive(&instance)?;
            let db = Database::open(&data_dir.join("kliqo.db"))?;
            repositories::downloads::recover_interrupted(&*db.conn()?)?;
            app.manage(AppState {
                db,
                _instance: Some(instance),
                shutting_down: Default::default(),
                engines: EngineLocator::new(engines_dir),
                data_dir,
                default_download_dir: paths.download_dir().ok(),
                running_downloads: Default::default(),
                installing: Default::default(),
            });
            commands::downloads::run_queue(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app::get_app_info,
            commands::desktop::read_clipboard_link,
            commands::desktop::notify_download,
            commands::app::get_engine_status,
            commands::app::get_dashboard_stats,
            commands::app::list_recent_downloads,
            commands::app::validate_url,
            commands::engines::install_engine,
            commands::downloads::start_download,
            commands::downloads::cancel_download,
            commands::playlists::inspect_playlist,
            commands::playlists::enqueue_playlist,
            commands::downloads::get_media_metadata,
            commands::downloads::open_download,
            commands::downloads::list_downloads,
            commands::downloads::delete_download_file,
            commands::settings::get_settings,
            commands::settings::set_setting,
        ])
        .build(tauri::generate_context!())
        .expect("falha ao iniciar o Kliqo Downloader")
        .run(|app, event| {
            if let tauri::RunEvent::ExitRequested { api, .. } = event {
                commands::downloads::stop_queue(app, api);
            }
        });
}

#[cfg(feature = "sidecar-prep")]
/// Prepara os motores verificados para um bundle gerado no próprio target.
pub async fn prepare_sidecars(
    target: &str,
    directory: &std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
    use infrastructure::engines::{installer, Engine};

    let expected = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("macos", "x86_64") => "x86_64-apple-darwin",
        ("macos", "aarch64") => "aarch64-apple-darwin",
        ("windows", "x86_64") => "x86_64-pc-windows-msvc",
        ("linux", "x86_64") => "x86_64-unknown-linux-gnu",
        ("linux", "aarch64") => "aarch64-unknown-linux-gnu",
        _ => return Err("target sem instalador para todos os motores".into()),
    };
    if target != expected {
        return Err(format!("execute a preparação no target nativo {target}").into());
    }
    std::fs::create_dir_all(directory)?;
    let staging = tempfile::tempdir_in(directory)?;
    for engine in Engine::ALL {
        if staging.path().join(engine.file_name()).is_file() {
            continue;
        }
        eprintln!("Preparando {}", engine.id());
        let source = installer::source(engine, std::env::consts::OS, std::env::consts::ARCH)
            .ok_or("motor indisponível")?;
        installer::install(&source, staging.path(), |_| {}).await?;
    }
    let extension = if cfg!(windows) { ".exe" } else { "" };
    for engine in Engine::ALL {
        let output = directory.join(format!("{}-{target}{extension}", engine.id()));
        std::fs::rename(staging.path().join(engine.file_name()), output)?;
    }
    Ok(())
}
