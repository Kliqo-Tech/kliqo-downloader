use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// Estados possíveis de um download (escopo, seção 4.5).
// Usado pelo Download Manager a partir da Sprint 03.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DownloadStatus {
    Queued,
    FetchingMetadata,
    Downloading,
    Processing,
    Converting,
    Completed,
    Paused,
    Cancelled,
    Failed,
}

#[allow(dead_code)]
impl DownloadStatus {
    pub const ALL: [DownloadStatus; 9] = [
        Self::Queued,
        Self::FetchingMetadata,
        Self::Downloading,
        Self::Processing,
        Self::Converting,
        Self::Completed,
        Self::Paused,
        Self::Cancelled,
        Self::Failed,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::FetchingMetadata => "fetching_metadata",
            Self::Downloading => "downloading",
            Self::Processing => "processing",
            Self::Converting => "converting",
            Self::Completed => "completed",
            Self::Paused => "paused",
            Self::Cancelled => "cancelled",
            Self::Failed => "failed",
        }
    }

    /// Estados em que há trabalho ativo ou pendente na fila.
    pub fn is_in_progress(self) -> bool {
        matches!(
            self,
            Self::Queued
                | Self::FetchingMetadata
                | Self::Downloading
                | Self::Processing
                | Self::Converting
        )
    }

    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Cancelled | Self::Failed)
    }
}

impl fmt::Display for DownloadStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for DownloadStatus {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|st| st.as_str() == s)
            .ok_or_else(|| format!("status desconhecido: {s}"))
    }
}

/// Formatos de saída suportados para downloads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MediaFormat {
    Mp4,
    Mp3,
    M4a,
    Wav,
    Flac,
    Opus,
    Aac,
}

impl MediaFormat {
    pub const ALL: [MediaFormat; 7] = [
        Self::Mp4,
        Self::Mp3,
        Self::M4a,
        Self::Wav,
        Self::Flac,
        Self::Opus,
        Self::Aac,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Mp4 => "mp4",
            Self::Mp3 => "mp3",
            Self::M4a => "m4a",
            Self::Wav => "wav",
            Self::Flac => "flac",
            Self::Opus => "opus",
            Self::Aac => "aac",
        }
    }

    #[allow(dead_code)]
    pub fn is_audio(self) -> bool {
        !matches!(self, Self::Mp4)
    }
}

impl FromStr for MediaFormat {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|f| f.as_str() == s)
            .ok_or_else(|| format!("formato desconhecido: {s}"))
    }
}

/// Resoluções de vídeo suportadas (escopo, seção 4.2).
pub const VIDEO_QUALITIES: [&str; 8] = ["best", "2160", "1440", "1080", "720", "480", "360", "240"];

/// Qualidades de MP3 em kbps; `vbr` = qualidade variável automática.
pub const AUDIO_QUALITIES: [&str; 7] = ["vbr", "64", "96", "128", "192", "256", "320"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_roundtrip() {
        for st in DownloadStatus::ALL {
            assert_eq!(st.as_str().parse::<DownloadStatus>().unwrap(), st);
        }
        assert!("unknown".parse::<DownloadStatus>().is_err());
    }

    #[test]
    fn status_groups_are_disjoint() {
        for st in DownloadStatus::ALL {
            assert!(!(st.is_in_progress() && st.is_terminal()), "{st}");
        }
    }

    #[test]
    fn format_roundtrip() {
        for f in MediaFormat::ALL {
            assert_eq!(f.as_str().parse::<MediaFormat>().unwrap(), f);
        }
        assert!(!MediaFormat::Mp4.is_audio());
        assert!(MediaFormat::Mp3.is_audio());
    }
}
