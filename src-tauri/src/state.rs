use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{
    atomic::{AtomicBool, AtomicU8},
    Arc, Mutex,
};

use crate::infrastructure::database::Database;
use crate::infrastructure::engines::EngineLocator;

/// Estado compartilhado, gerenciado pelo Tauri.
pub struct AppState {
    pub db: Database,
    pub _instance: Option<std::fs::File>,
    pub shutting_down: AtomicBool,
    pub engines: EngineLocator,
    pub data_dir: PathBuf,
    pub default_download_dir: Option<PathBuf>,
    /// Motores com instalação em andamento (evita instalações duplicadas).
    pub running_downloads: Mutex<HashMap<String, Arc<AtomicU8>>>,
    pub installing: Mutex<HashSet<&'static str>>,
}
