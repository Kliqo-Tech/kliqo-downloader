use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering};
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

pub const RUNNING: u8 = 0;
pub const CANCELLED: u8 = 1;
pub const PAUSING: u8 = 3;
const PUBLISHING: u8 = 2;

pub fn enqueue(state: &AppState, request: DownloadRequest) -> AppResult<String> {
    enqueue_many(state, vec![(request, None)], None).map(|mut ids| ids.remove(0))
}

pub fn enqueue_many(
    state: &AppState,
    requests: Vec<(DownloadRequest, Option<String>)>,
    folder: Option<&str>,
) -> AppResult<Vec<String>> {
    let options = settings::get_all(&state.db, state.default_download_dir.as_deref())?;
    let mut jobs = Vec::with_capacity(requests.len());
    for (request, title) in requests {
        let media = media::single_media(&request.url)?;
        let quality_key = match request.format {
            MediaFormat::Mp4 => SettingKey::DefaultVideoQuality,
            MediaFormat::Mp3 => SettingKey::DefaultAudioQuality,
            _ => return Err(AppError::Validation("Formato inválido.".into())),
        };
        quality_key
            .validate(&request.quality)
            .map_err(AppError::Validation)?;
        let destination = if options["downloadDestination"] == "ask" {
            request.destination.ok_or(AppError::DownloadDestination)?
        } else {
            PathBuf::from(&options["downloadDir"])
        };
        if !destination.is_absolute() || !destination.is_dir() {
            return Err(AppError::DownloadDestination);
        }
        let destination = match folder {
            Some(folder) => {
                let path = destination.join(folder);
                match fs::create_dir(&path) {
                    Ok(()) => {}
                    Err(e)
                        if e.kind() == io::ErrorKind::AlreadyExists
                            && path.symlink_metadata().is_ok_and(|info| info.is_dir()) => {}
                    Err(_) => return Err(AppError::DownloadDestination),
                }
                path
            }
            None => destination,
        };
        jobs.push((
            request.format,
            request.quality,
            media.url,
            title.unwrap_or(media.host),
            destination,
        ));
    }
    media::yt_dlp_command(&state.engines)?;
    state
        .engines
        .locate(Engine::Ffmpeg)
        .ok_or(AppError::DownloadEngines)?;
    let mut conn = state.db.conn()?;
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let mut ids = Vec::new();
    for (format, quality, url, title, destination) in &jobs {
        match downloads::enqueue(
            &tx,
            downloads::NewDownload {
                url,
                title,
                format: format.as_str(),
                quality,
                destination: destination.to_str().ok_or(AppError::DownloadDestination)?,
                keep_history: options["keepHistory"] == "true",
            },
        ) {
            Ok(id) => ids.push(id),
            Err(AppError::DuplicateDownload) if jobs.len() > 1 => {}
            Err(error) => return Err(error),
        }
    }
    if ids.is_empty() {
        return Err(AppError::DuplicateDownload);
    }
    tx.commit()?;
    drop(conn);
    for id in &ids {
        audit(state, id, "queued");
    }
    Ok(ids)
}

pub fn request(
    url: String,
    format: MediaFormat,
    quality: String,
    destination: Option<PathBuf>,
) -> DownloadRequest {
    DownloadRequest {
        url,
        format,
        quality,
        destination,
    }
}

pub fn cancel(state: &AppState, id: &str) -> AppResult<()> {
    let running = state
        .running_downloads
        .lock()
        .map_err(|_| AppError::Internal("fila indisponível".into()))?;
    if let Some(signal) = running.get(id) {
        return match signal.compare_exchange(
            RUNNING,
            CANCELLED,
            Ordering::AcqRel,
            Ordering::Acquire,
        ) {
            Ok(_) | Err(CANCELLED) => Ok(()),
            Err(_) => Err(AppError::NotFound("download cancelável".into())),
        };
    }
    let destination = downloads::cancel_pending(&*state.db.conn()?, id)?
        .ok_or_else(|| AppError::NotFound("download cancelável".into()))?;
    cleanup_staging(Path::new(&destination), id);
    audit(state, id, "cancelled");
    Ok(())
}

fn cleanup_staging(destination: &Path, id: &str) {
    let _ = fs::remove_dir_all(destination.join(format!(".kliqo-{id}")));
}

pub fn execute(
    state: &AppState,
    job: downloads::QueuedDownload,
    signal: &AtomicU8,
    report: impl Fn(&str, DownloadProgress),
) -> AppResult<String> {
    let id = &job.id;
    let destination = Path::new(&job.destination);
    let result = transfer(state, &job, signal, &report);
    let outcome = signal.swap(PUBLISHING, Ordering::AcqRel);
    if outcome == PAUSING {
        downloads::requeue(&*state.db.conn()?, id)?;
        audit(state, id, "paused");
        return Err(AppError::DownloadCancelled);
    }
    cleanup_staging(destination, id);
    let result = if result.is_err() {
        let cancelled = outcome == CANCELLED;
        state
            .db
            .conn()
            .and_then(|conn| downloads::fail(&conn, id, job.keep_history, cancelled))?;
        if cancelled {
            Err(AppError::DownloadCancelled)
        } else {
            result
        }
    } else {
        result
    };
    audit(
        state,
        id,
        match &result {
            Ok(_) => "completed",
            Err(AppError::DownloadCancelled) => "cancelled",
            Err(error) => error.code(),
        },
    );
    report(id, DownloadProgress::Finished);
    result
}

fn audit(state: &AppState, id: &str, event: &str) {
    use std::io::Write;
    let Ok(conn) = state.db.conn() else { return };
    let Ok((date, timestamp)) = conn.query_row(
        "SELECT date('now', 'localtime'), datetime('now', 'localtime')",
        [],
        |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
    ) else {
        return;
    };
    drop(conn);
    let dir = state.data_dir.join("logs");
    if fs::create_dir_all(&dir).is_ok() {
        if let Ok(mut file) = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join(format!("{date}.log")))
        {
            let _ = writeln!(file, "{timestamp} {id} {event}");
        }
    }
}

fn transfer(
    state: &AppState,
    job: &downloads::QueuedDownload,
    signal: &AtomicU8,
    report: impl Fn(&str, DownloadProgress),
) -> AppResult<String> {
    let id = &job.id;
    let destination = Path::new(&job.destination);
    let format = job
        .format
        .parse::<MediaFormat>()
        .map_err(AppError::Validation)?;
    let quality = &job.quality;
    if signal.load(Ordering::Acquire) != RUNNING {
        return Err(AppError::DownloadCancelled);
    }
    let mut cmd = media::yt_dlp_command(&state.engines)?;
    let (ffmpeg, _) = state
        .engines
        .locate(Engine::Ffmpeg)
        .ok_or(AppError::DownloadEngines)?;
    let staging = destination.join(format!(".kliqo-{id}"));
    match fs::create_dir(&staging) {
        Ok(()) => {}
        Err(e)
            if e.kind() == io::ErrorKind::AlreadyExists
                && staging.symlink_metadata().is_ok_and(|info| info.is_dir()) => {}
        Err(_) => return Err(AppError::DownloadDestination),
    }
    cmd.current_dir(&staging)
        .args([
            "--no-playlist",
            "--playlist-items",
            "1",
            "--color",
            "never",
            "--newline",
            "--progress-delta",
            "0.25",
            "--progress-template",
            "download:kliqo:progress:%(progress._percent_str)s",
            "--progress-template",
            "postprocess:kliqo:processing",
            "--print",
            "after_move:kliqo:output:%(filepath)j",
            "--progress",
            "--no-overwrites",
            "--continue",
            "--windows-filenames",
            "--output",
            "%(title).100B [%(id).32B].%(ext)s",
        ])
        .arg("--ffmpeg-location")
        .arg(ffmpeg);
    if format == MediaFormat::Mp3 {
        let quality = if *quality == "vbr" {
            "0".into()
        } else {
            format!("{}K", *quality)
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
        let selector = if *quality == "best" {
            "bv*+ba/b".into()
        } else {
            let height = quality;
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

    let mut last = None;
    let mut output = None;
    cmd.arg("--").arg(&job.url);
    let status = process::run_with_lines(
        cmd,
        || signal.load(Ordering::Acquire) != RUNNING,
        |line| {
            if let Some(value) = line.strip_prefix("kliqo:output:") {
                output = serde_json::from_str::<String>(value).ok();
                return;
            }
            if let Some(progress) = parse_progress(line).filter(|progress| Some(*progress) != last)
            {
                last = Some(progress);
                report(id, progress);
            }
        },
    )?;
    if !status.success() {
        return Err(AppError::DownloadFailed);
    }
    if signal
        .compare_exchange(RUNNING, PUBLISHING, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return Err(AppError::DownloadCancelled);
    }
    let filename = output
        .as_deref()
        .and_then(|path| Path::new(path).file_name())
        .ok_or(AppError::DownloadFailed)?;
    let original = staging.join(filename);
    let metadata = original.symlink_metadata()?;
    if !metadata.is_file()
        || !original
            .extension()
            .is_some_and(|ext| ext == format.as_str())
    {
        return Err(AppError::DownloadFailed);
    }
    let size = i64::try_from(metadata.len()).map_err(|_| AppError::DownloadFailed)?;
    let title = original
        .file_stem()
        .ok_or(AppError::DownloadFailed)?
        .to_string_lossy();
    let path = save_file(&original, destination, id)?;
    let name = path
        .file_name()
        .ok_or(AppError::DownloadFailed)?
        .to_string_lossy();
    downloads::complete(
        &*state.db.conn()?,
        id,
        &title,
        &path.to_string_lossy(),
        size,
        job.keep_history,
    )?;
    Ok(name.into_owned())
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
        let id = downloads::enqueue(
            &db.conn().unwrap(),
            downloads::NewDownload {
                url: "https://example.com/",
                title: "video",
                format: "mp4",
                quality: "1080",
                destination: folder.path().to_str().unwrap(),
                keep_history: true,
            },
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
        assert_eq!(
            downloads::library(&db.conn().unwrap(), false)
                .unwrap()
                .len(),
            1
        );

        delete_file(&db, &id).unwrap();

        assert!(!file.exists());
        assert!(neighbor.exists());
        let conn = db.conn().unwrap();
        assert!(downloads::library(&conn, false).unwrap().is_empty());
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
            _instance: None,
            shutting_down: Default::default(),
            engines: EngineLocator::new(std::env::var_os("KLIQO_TEST_ENGINES").unwrap().into()),
            data_dir: default.path().to_path_buf(),
            default_download_dir: Some(default.path().to_path_buf()),
            running_downloads: Default::default(),
            installing: Default::default(),
        };

        let progress = RefCell::new(Vec::new());
        let record = |_: &str, event| progress.borrow_mut().push(event);
        let run = |state: &AppState, request| {
            enqueue(state, request)?;
            let job = downloads::claim(&mut *state.db.conn()?, 1)?.unwrap();
            execute(state, job, &AtomicU8::new(RUNNING), record)
        };
        let video = run(
            &state,
            DownloadRequest {
                url: "https://interactive-examples.mdn.mozilla.net/media/cc0-videos/flower.mp4"
                    .into(),
                format: MediaFormat::Mp4,
                quality: "1080".into(),
                destination: None,
            },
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
        let audio = run(
            &state,
            DownloadRequest {
                url: "https://interactive-examples.mdn.mozilla.net/media/cc0-audio/t-rex-roar.mp3"
                    .into(),
                format: MediaFormat::Mp3,
                quality: "192".into(),
                destination: Some(chosen.path().to_path_buf()),
            },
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
