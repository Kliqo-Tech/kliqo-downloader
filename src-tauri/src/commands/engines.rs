use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::errors::{AppError, AppResult};
use crate::infrastructure::engines::installer::{self, Stage};
use crate::infrastructure::engines::{Engine, EngineStatus};
use crate::services;
use crate::state::AppState;

pub const INSTALL_PROGRESS_EVENT: &str = "engine-install-progress";

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct InstallProgressPayload {
    engine: &'static str,
    stage: &'static str,
    downloaded: u64,
    total: Option<u64>,
}

/// Remove o motor da lista de instalações ao sair do escopo, mesmo em erro.
struct InstallGuard<'a> {
    app: &'a AppHandle,
    id: &'static str,
}

impl Drop for InstallGuard<'_> {
    fn drop(&mut self) {
        if let Ok(mut set) = self.app.state::<AppState>().installing.lock() {
            set.remove(self.id);
        }
    }
}

/// Instala um motor ausente e devolve o estado atualizado de todos os motores.
#[tauri::command]
pub async fn install_engine(app: AppHandle, engine: String) -> AppResult<Vec<EngineStatus>> {
    let engine = Engine::parse(&engine)
        .ok_or_else(|| AppError::Validation(format!("Motor desconhecido: {engine}")))?;
    let src = installer::source(engine, std::env::consts::OS, std::env::consts::ARCH).ok_or_else(
        || AppError::Validation("Instalação automática indisponível nesta plataforma.".into()),
    )?;

    let id = engine.id();
    {
        let state = app.state::<AppState>();
        let mut set = state
            .installing
            .lock()
            .map_err(|_| AppError::Internal("estado indisponível".into()))?;
        if !set.insert(id) {
            return Err(AppError::Validation(
                "A instalação deste motor já está em andamento.".into(),
            ));
        }
    }
    let _guard = InstallGuard { app: &app, id };

    let dest = app.state::<AppState>().engines.managed_dir().to_path_buf();
    let emitter = app.clone();
    installer::install(&src, &dest, move |p| {
        let stage = match p.stage {
            Stage::Downloading => "downloading",
            Stage::Verifying => "verifying",
            Stage::Extracting => "extracting",
        };
        let _ = emitter.emit(
            INSTALL_PROGRESS_EVENT,
            InstallProgressPayload {
                engine: id,
                stage,
                downloaded: p.downloaded,
                total: p.total,
            },
        );
    })
    .await?;

    let app2 = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = app2.state::<AppState>();
        services::engines::check_all(&state.engines, &state.db)
    })
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
}
