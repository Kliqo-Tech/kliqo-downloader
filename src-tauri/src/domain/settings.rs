//! Chaves de configuração permitidas e validação dos valores.
//!
//! Apenas chaves conhecidas podem ser gravadas pelo frontend; qualquer outra
//! é rejeitada. Isso mantém a tabela `settings` previsível entre versões.

use std::path::Path;

use super::download::{MediaFormat, AUDIO_QUALITIES, VIDEO_QUALITIES};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingKey {
    Theme,
    Language,
    DownloadDir,
    DownloadDestination,
    DefaultFormat,
    DefaultVideoQuality,
    DefaultAudioQuality,
    MaxConcurrentDownloads,
    NotifyOnComplete,
    NotifyOnFailure,
    ClipboardWatch,
    KeepHistory,
}

impl SettingKey {
    pub const ALL: [SettingKey; 12] = [
        Self::Theme,
        Self::Language,
        Self::DownloadDir,
        Self::DownloadDestination,
        Self::DefaultFormat,
        Self::DefaultVideoQuality,
        Self::DefaultAudioQuality,
        Self::MaxConcurrentDownloads,
        Self::NotifyOnComplete,
        Self::NotifyOnFailure,
        Self::ClipboardWatch,
        Self::KeepHistory,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Theme => "theme",
            Self::Language => "language",
            Self::DownloadDir => "downloadDir",
            Self::DownloadDestination => "downloadDestination",
            Self::DefaultFormat => "defaultFormat",
            Self::DefaultVideoQuality => "defaultVideoQuality",
            Self::DefaultAudioQuality => "defaultAudioQuality",
            Self::MaxConcurrentDownloads => "maxConcurrentDownloads",
            Self::NotifyOnComplete => "notifyOnComplete",
            Self::NotifyOnFailure => "notifyOnFailure",
            Self::ClipboardWatch => "clipboardWatch",
            Self::KeepHistory => "keepHistory",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.as_str() == s)
    }

    /// Valor padrão. `DownloadDir` depende do sistema e é resolvido no serviço.
    pub fn default_value(self) -> &'static str {
        match self {
            Self::Theme => "system",
            Self::Language => "auto",
            Self::DownloadDir => "",
            Self::DownloadDestination => "default",
            Self::DefaultFormat => "mp4",
            Self::DefaultVideoQuality => "1080",
            Self::DefaultAudioQuality => "320",
            Self::MaxConcurrentDownloads => "2",
            Self::NotifyOnComplete => "true",
            Self::NotifyOnFailure => "true",
            // Detecção de área de transferência somente mediante autorização (RF075).
            Self::ClipboardWatch => "false",
            Self::KeepHistory => "true",
        }
    }

    pub fn validate(self, value: &str) -> Result<(), String> {
        let ok = match self {
            Self::Theme => matches!(value, "system" | "light" | "dark"),
            Self::Language => matches!(value, "auto" | "pt-BR" | "en" | "es"),
            Self::DownloadDir => {
                let p = Path::new(value);
                if !p.is_absolute() {
                    return Err("A pasta de destino precisa ser um caminho absoluto.".into());
                }
                if !p.is_dir() {
                    return Err("A pasta de destino não existe.".into());
                }
                true
            }
            Self::DownloadDestination => matches!(value, "default" | "ask"),
            Self::DefaultFormat => value.parse::<MediaFormat>().is_ok(),
            Self::DefaultVideoQuality => VIDEO_QUALITIES.contains(&value),
            Self::DefaultAudioQuality => AUDIO_QUALITIES.contains(&value),
            Self::MaxConcurrentDownloads => matches!(value.parse::<u8>(), Ok(1..=5)),
            Self::NotifyOnComplete
            | Self::NotifyOnFailure
            | Self::ClipboardWatch
            | Self::KeepHistory => {
                matches!(value, "true" | "false")
            }
        };
        if ok {
            Ok(())
        } else {
            Err(format!("Valor inválido para {}.", self.as_str()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid() {
        for k in SettingKey::ALL {
            if k != SettingKey::DownloadDir {
                k.validate(k.default_value())
                    .unwrap_or_else(|e| panic!("{e}"));
            }
        }
    }

    #[test]
    fn rejects_out_of_range() {
        assert!(SettingKey::MaxConcurrentDownloads.validate("0").is_err());
        assert!(SettingKey::MaxConcurrentDownloads.validate("6").is_err());
        assert!(SettingKey::Theme.validate("blue").is_err());
        assert!(SettingKey::DownloadDir.validate("relative/path").is_err());
        assert!(SettingKey::parse("unknownKey").is_none());
    }

    #[test]
    fn accepts_existing_absolute_dir() {
        let dir = tempfile::tempdir().unwrap();
        SettingKey::DownloadDir
            .validate(dir.path().to_str().unwrap())
            .unwrap();
    }
}
