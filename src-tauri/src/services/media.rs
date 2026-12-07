use std::process::{Command, Stdio};

use serde::{de::IgnoredAny, Deserialize, Serialize};

use crate::domain::url::{self, UrlKind, ValidatedUrl};
use crate::errors::{AppError, AppResult};
use crate::infrastructure::{
    engines::{Engine, EngineLocator},
    process,
};

#[derive(Serialize, Deserialize)]
pub struct MediaMetadata {
    title: String,
    duration: Option<f64>,
}

#[derive(Deserialize)]
struct EngineMetadata {
    title: Option<String>,
    duration: Option<f64>,
    entries: Option<IgnoredAny>,
}

pub fn single_media(input: &str) -> AppResult<ValidatedUrl> {
    let media = url::validate(input).map_err(|e| AppError::Validation(e.message().into()))?;
    if media.kind == UrlKind::Playlist {
        return Err(AppError::DownloadPlaylist);
    }
    Ok(media)
}

pub fn yt_dlp_command(engines: &EngineLocator) -> AppResult<Command> {
    let (yt_dlp, _) = engines
        .locate(Engine::YtDlp)
        .ok_or(AppError::DownloadEngines)?;
    let (deno, _) = engines
        .locate(Engine::Deno)
        .ok_or(AppError::DownloadEngines)?;
    let mut cmd = process::command(&yt_dlp);
    cmd.args([
        "--ignore-config",
        "--no-plugin-dirs",
        "--no-cache-dir",
        "--socket-timeout",
        "30",
    ])
    .arg("--js-runtimes")
    .arg(format!("deno:{}", deno.display()));
    Ok(cmd)
}

pub fn metadata(engines: &EngineLocator, input: &str) -> AppResult<MediaMetadata> {
    let media = single_media(input)?;
    let output = yt_dlp_command(engines)?
        .args([
            "--no-playlist",
            "--playlist-items",
            "1",
            "--dump-single-json",
            "--skip-download",
            "--flat-playlist",
            "--extractor-retries",
            "0",
            "--",
        ])
        .arg(media.url)
        .stderr(Stdio::null())
        .output()?;
    if !output.status.success() {
        return Err(AppError::MetadataUnavailable);
    }
    parse_metadata(&output.stdout)
}

fn parse_metadata(json: &[u8]) -> AppResult<MediaMetadata> {
    let result: EngineMetadata =
        serde_json::from_slice(json).map_err(|_| AppError::MetadataUnavailable)?;
    if result.entries.is_some() {
        return Err(AppError::DownloadPlaylist);
    }
    let title = result
        .title
        .map(|title| title.trim().to_owned())
        .filter(|title| !title.is_empty())
        .ok_or(AppError::MetadataUnavailable)?;
    Ok(MediaMetadata {
        title,
        duration: result.duration.filter(|duration| *duration >= 0.0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_only_preview_fields() {
        let result =
            parse_metadata(br#"{"title":" Video ","duration":42.5,"url":"ignored"}"#).unwrap();
        assert_eq!(result.title, "Video");
        assert_eq!(result.duration, Some(42.5));

        let no_duration = parse_metadata(br#"{"title":"Video","duration":null}"#).unwrap();
        assert_eq!(no_duration.duration, None);
        assert!(matches!(
            parse_metadata(br#"{"title":"Playlist","entries":[]}"#),
            Err(AppError::DownloadPlaylist)
        ));
        assert!(matches!(
            parse_metadata(b"{}"),
            Err(AppError::MetadataUnavailable)
        ));
    }

    #[test]
    #[ignore = "requires internet and KLIQO_TEST_ENGINES pointing to installed engines"]
    fn retrieves_metadata_from_real_media() {
        let engines = EngineLocator::new(std::env::var_os("KLIQO_TEST_ENGINES").unwrap().into());
        let result = metadata(
            &engines,
            "https://interactive-examples.mdn.mozilla.net/media/cc0-videos/flower.mp4",
        )
        .unwrap();
        assert!(!result.title.is_empty());
    }
}
