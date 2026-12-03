//! Regras de negócio puras. Não depende de Tauri, SQLite nem de executáveis
//! externos, o que permite testá-las isoladamente.

pub mod download;
pub mod settings;
pub mod url;
