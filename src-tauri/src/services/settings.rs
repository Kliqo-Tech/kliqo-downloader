use std::collections::HashMap;
use std::path::Path;

use crate::domain::settings::SettingKey;
use crate::errors::{AppError, AppResult};
use crate::infrastructure::database::Database;
use crate::repositories;

/// Configurações efetivas: valores salvos sobre os padrões.
pub fn get_all(
    db: &Database,
    default_download_dir: Option<&Path>,
) -> AppResult<HashMap<String, String>> {
    let stored = repositories::settings::all(&*db.conn()?)?;
    let mut out = HashMap::with_capacity(SettingKey::ALL.len());
    for key in SettingKey::ALL {
        let value = stored
            .get(key.as_str())
            .cloned()
            .unwrap_or_else(|| match key {
                SettingKey::DownloadDir => default_download_dir
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                _ => key.default_value().to_string(),
            });
        out.insert(key.as_str().to_string(), value);
    }
    Ok(out)
}

pub fn set(db: &Database, key: &str, value: &str) -> AppResult<()> {
    let k = SettingKey::parse(key)
        .ok_or_else(|| AppError::Validation(format!("Configuração desconhecida: {key}")))?;
    k.validate(value).map_err(AppError::Validation)?;
    repositories::settings::upsert(&*db.conn()?, k.as_str(), value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_and_read_back() {
        let db = Database::in_memory().unwrap();
        set(&db, "theme", "dark").unwrap();
        set(&db, "maxConcurrentDownloads", "4").unwrap();
        let all = get_all(&db, Some(Path::new("/tmp"))).unwrap();
        assert_eq!(all["theme"], "dark");
        assert_eq!(all["maxConcurrentDownloads"], "4");
        assert_eq!(all["language"], "auto");
        assert_eq!(all["downloadDir"], "/tmp");
    }

    #[test]
    fn rejects_unknown_and_invalid() {
        let db = Database::in_memory().unwrap();
        assert!(matches!(
            set(&db, "evil", "1"),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            set(&db, "theme", "neon"),
            Err(AppError::Validation(_))
        ));
    }
}
