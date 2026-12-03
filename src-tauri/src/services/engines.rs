use crate::errors::AppResult;
use crate::infrastructure::database::Database;
use crate::infrastructure::engines::{Engine, EngineLocator, EngineStatus};
use crate::repositories;

/// Verifica todos os motores e registra as versões encontradas.
/// Executa processos externos: chame fora da thread principal.
pub fn check_all(locator: &EngineLocator, db: &Database) -> AppResult<Vec<EngineStatus>> {
    let statuses: Vec<EngineStatus> = Engine::ALL.iter().map(|e| locator.status(*e)).collect();
    let conn = db.conn()?;
    for st in statuses.iter().filter(|s| s.available) {
        if let Some(v) = &st.version {
            repositories::engine_versions::upsert(&conn, st.engine.id(), v, st.path.as_deref())?;
        }
    }
    Ok(statuses)
}
