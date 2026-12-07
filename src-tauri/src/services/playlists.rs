use std::path::PathBuf;
use std::process::Stdio;

use serde::{Deserialize, Serialize};

use crate::domain::{download::MediaFormat, url};
use crate::errors::{AppError, AppResult};
use crate::state::AppState;

use super::{downloads, media};

const MAX_ITEMS: usize = 200;

#[derive(Deserialize)]
struct ExtractedPlaylist {
    title: String,
    entries: Vec<Option<ExtractedEntry>>,
}

#[derive(Deserialize)]
struct ExtractedEntry {
    title: Option<String>,
    url: Option<String>,
    ie_key: Option<String>,
}

#[derive(Serialize)]
pub struct Playlist {
    title: String,
    items: Vec<PlaylistItem>,
    limited: bool,
}

#[derive(Serialize, Deserialize)]
struct PlaylistItem {
    title: String,
    url: String,
}

#[derive(Deserialize)]
pub struct PlaylistRequest {
    title: String,
    items: Vec<PlaylistItem>,
    format: MediaFormat,
    quality: String,
    destination: Option<PathBuf>,
}

pub fn inspect(state: &AppState, input: &str) -> AppResult<Playlist> {
    let playlist =
        url::validate(input).map_err(|error| AppError::Validation(error.message().into()))?;
    let limit = (MAX_ITEMS + 1).to_string();
    let output = media::yt_dlp_command(&state.engines)?
        .args([
            "--yes-playlist",
            "--flat-playlist",
            "--playlist-end",
            &limit,
            "--dump-single-json",
            "--skip-download",
            "--extractor-retries",
            "0",
            "--",
        ])
        .arg(playlist.url)
        .stderr(Stdio::null())
        .output()?;
    if !output.status.success() {
        return Err(AppError::MetadataUnavailable);
    }
    parse_playlist(&output.stdout)
}

fn parse_playlist(json: &[u8]) -> AppResult<Playlist> {
    let playlist: ExtractedPlaylist =
        serde_json::from_slice(json).map_err(|_| AppError::MetadataUnavailable)?;
    let limited = playlist.entries.len() > MAX_ITEMS;
    let mut seen = std::collections::HashSet::new();
    let items: Vec<_> = playlist
        .entries
        .into_iter()
        .take(MAX_ITEMS)
        .flatten()
        .filter_map(|entry| {
            let input = entry.url?;
            let input = if entry.ie_key.as_deref() == Some("Youtube")
                && input.len() == 11
                && input
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
            {
                format!("https://www.youtube.com/watch?v={input}")
            } else {
                input
            };
            let media = media::single_media(&input).ok()?;
            if !seen.insert(media.url.clone()) {
                return None;
            }
            Some(PlaylistItem {
                title: entry.title.unwrap_or_else(|| media.host.clone()),
                url: media.url,
            })
        })
        .collect();
    if items.is_empty() {
        return Err(AppError::MetadataUnavailable);
    }
    Ok(Playlist {
        title: playlist.title,
        items,
        limited,
    })
}

pub fn enqueue(state: &AppState, playlist: PlaylistRequest) -> AppResult<usize> {
    if playlist.items.is_empty() || playlist.items.len() > MAX_ITEMS {
        return Err(AppError::Validation("Seleção inválida.".into()));
    }
    let safe_title: String = playlist
        .title
        .chars()
        .take(45)
        .map(|c| {
            if c.is_alphanumeric() || matches!(c, ' ' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let folder = format!("Playlist - {}", safe_title.trim());
    let requests = playlist
        .items
        .into_iter()
        .map(|item| {
            (
                downloads::request(
                    item.url,
                    playlist.format,
                    playlist.quality.clone(),
                    playlist.destination.clone(),
                ),
                Some(item.title.chars().take(200).collect()),
            )
        })
        .collect();
    downloads::enqueue_many(state, requests, Some(&folder)).map(|ids| ids.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playlist_uses_media_urls_and_skips_unavailable_entries() {
        let playlist = parse_playlist(
            br#"{
            "title": "Open media",
            "entries": [null,
                {"title": "First", "ie_key": "Youtube", "url": "abcdefghijk"},
                {"title": "Duplicate", "ie_key": "Youtube", "url": "abcdefghijk"},
                {"title": "Local", "url": "http://localhost/video.mp4"},
                {"title": "Second", "url": "https://example.org/video.mp4"}]
        }"#,
        )
        .unwrap();
        assert_eq!(playlist.items.len(), 2);
        assert_eq!(
            playlist.items[0].url,
            "https://www.youtube.com/watch?v=abcdefghijk"
        );
        assert_eq!(playlist.items[1].title, "Second");
    }
}
