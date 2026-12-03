use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Mutex;

use crate::infrastructure::database::Database;
use crate::infrastructure::engines::EngineLocator;

/// Estado compartilhado, gerenciado pelo Tauri.
pub struct AppState {
    pub db: Database,
    pub engines: EngineLocator,
    pub data_dir: PathBuf,
    pub default_download_dir: Option<PathBuf>,
    /// Motores com instalação em andamento (evita instalações duplicadas).
    pub installing: Mutex<HashSet<&'static str>>,
}
