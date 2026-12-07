//! Erro único da aplicação, serializado de forma estável para o frontend.

use serde::{Serialize, Serializer};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("erro de banco de dados: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("erro de entrada/saída: {0}")]
    Io(#[from] std::io::Error),

    #[error("{0}")]
    Validation(String),

    #[error("falha de rede: {0}")]
    Network(String),

    #[allow(dead_code)]
    #[error("não encontrado: {0}")]
    NotFound(String),

    #[error("media metadata unavailable")]
    MetadataUnavailable,

    #[error("download already exists")]
    DuplicateDownload,

    #[error("download cancelled")]
    DownloadCancelled,

    #[error("download failed")]
    DownloadFailed,

    #[error("download destination unavailable")]
    DownloadDestination,

    #[error("download engines unavailable")]
    DownloadEngines,

    #[error("playlist requires a single media link")]
    DownloadPlaylist,

    #[error("{0}")]
    Internal(String),
}

impl AppError {
    /// Código estável, usado pelo frontend para escolher a mensagem traduzida.
    pub fn code(&self) -> &'static str {
        match self {
            AppError::Database(_) => "database",
            AppError::Io(_) => "io",
            AppError::Validation(_) => "validation",
            AppError::Network(_) => "network",
            AppError::NotFound(_) => "not_found",
            AppError::MetadataUnavailable => "metadata_unavailable",
            AppError::DuplicateDownload => "download_duplicate",
            AppError::DownloadCancelled => "download_cancelled",
            AppError::DownloadFailed => "download_failed",
            AppError::DownloadDestination => "download_destination",
            AppError::DownloadEngines => "download_engines",
            AppError::DownloadPlaylist => "download_playlist",
            AppError::Internal(_) => "internal",
        }
    }
}

impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut s = serializer.serialize_struct("AppError", 2)?;
        s.serialize_field("code", self.code())?;
        s.serialize_field("message", &self.to_string())?;
        s.end()
    }
}

pub type AppResult<T> = Result<T, AppError>;
