use std::path::{Path, PathBuf};
use std::{fs, io};

use serde::{Deserialize, Serialize};

use crate::domain::download::MediaFormat;
use crate::domain::settings::SettingKey;
use crate::errors::{AppError, AppResult};
use crate::infrastructure::{database::Database, engines::Engine, process};
use crate::repositories::downloads;
use crate::state::AppState;

use super::{media, settings};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadRequest {
    url: String,
    format: MediaFormat,
    quality: String,
    destination: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(tag = "stage", rename_all = "snake_case")]
pub enum DownloadProgress {
    Downloading { percent: f64 },
    Processing,
    Finished,
}

fn parse_progress(line: &str) -> Option<DownloadProgress> {
    if line.trim_end() == "kliqo:processing" {
        return Some(DownloadProgress::Processing);
    }
    let percent = line
        .strip_prefix("kliqo:progress:")?
        .trim()
        .trim_start_matches('~')
        .strip_suffix('%')?
        .trim()
        .parse::<f64>()
        .ok()?;
    (0.0..=100.0)
        .contains(&percent)
        .then_some(DownloadProgress::Downloading { percent })
}

pub fn start(
    state: &AppState,
    request: DownloadRequest,
    refresh: impl Fn(),
    report: impl Fn(&str, DownloadProgress),
) -> AppResult<String> {
    let media = media::single_media(&request.url)?;
    let quality_key = match request.format {
        MediaFormat::Mp4 => SettingKey::DefaultVideoQuality,
        MediaFormat::Mp3 => SettingKey::DefaultAudioQuality,
        _ => return Err(AppError::Validation("Formato inválido.".into())),
    };
    quality_key
        .validate(&request.quality)
        .map_err(AppError::Validation)?;
    let options = settings::get_all(&state.db, state.default_download_dir.as_deref())?;
    let destination = if options["downloadDestination"] == "ask" {
        request
            .destination
            .as_deref()
            .ok_or(AppError::DownloadDestination)?
    } else {
        Path::new(&options["downloadDir"])
    };
    if !destination.is_absolute() || !destination.is_dir() {
        return Err(AppError::DownloadDestination);
    }

    let mut cmd = media::yt_dlp_command(&state.engines)?;
    let (ffmpeg, _) = state
        .engines
        .locate(Engine::Ffmpeg)
        .ok_or(AppError::DownloadEngines)?;
    let staging = tempfile::Builder::new()
        .prefix(".kliqo-")
        .tempdir_in(destination)
        .map_err(|_| AppError::DownloadDestination)?;
    cmd.current_dir(staging.path())
        .args([
            "--color",
            "never",
            "--newline",
            "--progress-delta",
            "0.25",
            "--progress-template",
            "download:kliqo:progress:%(progress._percent_str)s",
            "--progress-template",
            "postprocess:kliqo:processing",
            "--no-overwrites",
            "--windows-filenames",
            "--output",
            "%(title).100B [%(id).32B].%(ext)s",
        ])
        .arg("--ffmpeg-location")
        .arg(ffmpeg);
    if request.format == MediaFormat::Mp3 {
        let quality = if request.quality == "vbr" {
            "0".into()
        } else {
            format!("{}K", request.quality)
        };
        cmd.args([
            "-f",
            "ba/b",
            "-x",
            "--audio-format",
            "mp3",
            "--audio-quality",
            &quality,
        ]);
    } else {
        let selector = if request.quality == "best" {
            "bv*+ba/b".into()
        } else {
            let height = &request.quality;
            format!("bv*[height<=?{height}]+ba/b[height<=?{height}]")
        };
        cmd.args([
            "-f",
            &selector,
            "--merge-output-format",
            "mp4",
            "--recode-video",
            "mp4",
            "--embed-thumbnail",
        ]);
    }

    let keep = options["keepHistory"] == "true";
    let id = downloads::begin(
        &mut *state.db.conn()?,
        &media.url,
        &media.host,
        request.format.as_str(),
        &request.quality,
        options["maxConcurrentDownloads"].parse().unwrap_or(2),
    )?;
    refresh();
    let result = (|| {
        let mut last = None;
        let status = process::run_with_lines(cmd.arg("--").arg(&media.url), |line| {
            if let Some(progress) = parse_progress(line).filter(|progress| Some(*progress) != last)
            {
                last = Some(progress);
                report(&id, progress);
            }
        })?;
        if !status.success() {
            return Err(AppError::DownloadFailed);
        }
        let source = fs::read_dir(staging.path())?
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .find(|entry| {
                entry
                    .path()
                    .extension()
                    .is_some_and(|ext| ext == request.format.as_str())
            })
            .ok_or(AppError::DownloadFailed)?;
        if !source.file_type()?.is_file() {
            return Err(AppError::DownloadFailed);
        }
        let path = save_file(&source.path(), destination, &id)?;
        let name = path
            .file_name()
            .ok_or(AppError::DownloadFailed)?
            .to_string_lossy();
        let size =
            i64::try_from(fs::metadata(&path)?.len()).map_err(|_| AppError::DownloadFailed)?;
        let title = source.path();
        let title = title
            .file_stem()
            .ok_or(AppError::DownloadFailed)?
            .to_string_lossy();
        downloads::complete(
            &*state.db.conn()?,
            &id,
            &title,
            &path.to_string_lossy(),
            size,
            keep,
        )?;
        Ok(name.into_owned())
    })();
    let result = if result.is_err() {
        state
            .db
            .conn()
            .and_then(|conn| downloads::fail(&conn, &id, keep))
            .and(result)
    } else {
        result
    };
    report(&id, DownloadProgress::Finished);
    refresh();
    result
}

fn save_file(source: &Path, destination: &Path, id: &str) -> io::Result<PathBuf> {
    let name = source.file_name().ok_or(io::ErrorKind::InvalidInput)?;
    let path = destination.join(name);
    let staged = tempfile::TempPath::try_from_path(source)?;
    match staged.persist_noclobber(&path) {
        Ok(()) => Ok(path),
        Err(error) if error.error.kind() == io::ErrorKind::AlreadyExists => {
            let stem = source.file_stem().ok_or(io::ErrorKind::InvalidInput)?;
            let ext = source.extension().ok_or(io::ErrorKind::InvalidInput)?;
            let alternate = destination.join(format!(
                "{} ({id}).{}",
                stem.to_string_lossy(),
                ext.to_string_lossy()
            ));
            error.path.persist_noclobber(&alternate)?;
            Ok(alternate)
        }
        Err(error) => Err(error.into()),
    }
}

pub fn delete_file(db: &Database, id: &str) -> AppResult<()> {
    let mut conn = db.conn()?;
    let missing = || AppError::NotFound("arquivo do download".into());
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let output = downloads::completed_output(&tx, id)?.ok_or_else(missing)?;
    let path = Path::new(&output);
    if !path.is_absolute() {
        return Err(missing());
    }
    match path.symlink_metadata() {
        Ok(info) if info.is_file() => remove_download_file(path)?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Ok(_) => {
            return Err(AppError::Validation(
                "O destino não é um arquivo regular.".into(),
            ))
        }
        Err(error) => return Err(error.into()),
    }
    downloads::clear_output(&tx, id)?;
    tx.commit()?;
    Ok(())
}

fn remove_download_file(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::engines::EngineLocator;
    use std::cell::RefCell;

    #[test]
    fn parses_engine_progress_and_ignores_other_messages() {
        assert_eq!(
            parse_progress("kliqo:progress:  56.5%"),
            Some(DownloadProgress::Downloading { percent: 56.5 })
        );
        assert_eq!(
            parse_progress("kliqo:progress: ~ 56.5%"),
            Some(DownloadProgress::Downloading { percent: 56.5 })
        );
        assert_eq!(
            parse_progress("kliqo:processing\r"),
            Some(DownloadProgress::Processing)
        );
        assert_eq!(parse_progress("kliqo:progress: Unknown"), None);
        assert_eq!(parse_progress("kliqo:progress: 101%"), None);
        assert_eq!(parse_progress("[download] Destination: video.mp4"), None);
    }

    #[test]
    fn deletion_removes_only_the_registered_file_and_keeps_history() {
        let db = Database::in_memory().unwrap();
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("video.mp4");
        let neighbor = folder.path().join("neighbor.mp4");
        fs::write(&file, b"video").unwrap();
        fs::write(&neighbor, b"neighbor").unwrap();
        let id = downloads::begin(
            &mut db.conn().unwrap(),
            "https://example.com/",
            "video",
            "mp4",
            "1080",
            1,
        )
        .unwrap();
        assert!(delete_file(&db, &id).is_err());
        downloads::complete(
            &db.conn().unwrap(),
            &id,
            "video",
            file.to_str().unwrap(),
            5,
            true,
        )
        .unwrap();
        assert_eq!(downloads::available(&db.conn().unwrap()).unwrap().len(), 1);

        delete_file(&db, &id).unwrap();

        assert!(!file.exists());
        assert!(neighbor.exists());
        let conn = db.conn().unwrap();
        assert!(downloads::available(&conn).unwrap().is_empty());
        let history = downloads::recent(&conn, 10).unwrap();
        assert_eq!(history.len(), 1);
        assert!(history[0].output_path.is_none());
        drop(conn);
        fs::write(&file, b"replacement").unwrap();
        assert!(delete_file(&db, &id).is_err());
        assert_eq!(fs::read(file).unwrap(), b"replacement");
    }

    #[test]
    fn repeated_download_preserves_existing_file() {
        let dir = tempfile::tempdir().unwrap();
        let staging = tempfile::tempdir_in(dir.path()).unwrap();
        let source = staging.path().join("video.mp4");
        let existing = dir.path().join("video.mp4");
        fs::write(&existing, b"existing").unwrap();
        fs::write(&source, b"new").unwrap();

        let saved = save_file(&source, dir.path(), "job").unwrap();

        assert_ne!(saved, existing);
        assert_eq!(fs::read(existing).unwrap(), b"existing");
        assert_eq!(fs::read(saved).unwrap(), b"new");
    }

    #[test]
    #[ignore = "requires internet and KLIQO_TEST_ENGINES pointing to installed engines"]
    fn downloads_real_media_to_both_destinations() {
        let default = tempfile::tempdir().unwrap();
        let chosen = tempfile::tempdir().unwrap();
        let state = AppState {
            db: Database::in_memory().unwrap(),
            engines: EngineLocator::new(std::env::var_os("KLIQO_TEST_ENGINES").unwrap().into()),
            data_dir: default.path().to_path_buf(),
            default_download_dir: Some(default.path().to_path_buf()),
            installing: Default::default(),
        };

        let progress = RefCell::new(Vec::new());
        let record = |_: &str, event| progress.borrow_mut().push(event);
        let video = start(
            &state,
            DownloadRequest {
                url: "https://interactive-examples.mdn.mozilla.net/media/cc0-videos/flower.mp4"
                    .into(),
                format: MediaFormat::Mp4,
                quality: "1080".into(),
                destination: None,
            },
            || {},
            record,
        )
        .unwrap();
        assert!(video.ends_with(".mp4"));
        assert!(progress
            .borrow()
            .iter()
            .any(|event| matches!(event, DownloadProgress::Downloading { .. })));
        assert_eq!(progress.borrow().last(), Some(&DownloadProgress::Finished));
        assert!(fs::metadata(default.path().join(video)).unwrap().len() > 0);

        settings::set(&state.db, "downloadDestination", "ask").unwrap();
        let audio = start(
            &state,
            DownloadRequest {
                url: "https://interactive-examples.mdn.mozilla.net/media/cc0-audio/t-rex-roar.mp3"
                    .into(),
                format: MediaFormat::Mp3,
                quality: "192".into(),
                destination: Some(chosen.path().to_path_buf()),
            },
            || {},
            record,
        )
        .unwrap();
        assert!(audio.ends_with(".mp3"));
        assert!(fs::metadata(chosen.path().join(audio)).unwrap().len() > 0);
        assert_eq!(
            downloads::stats(&state.db.conn().unwrap())
                .unwrap()
                .completed,
            2
        );
    }
}
