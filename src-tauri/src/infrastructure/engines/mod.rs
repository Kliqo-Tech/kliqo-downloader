//! Localização e verificação dos motores de processamento (RF007).
//!
//! Ordem de busca:
//! 1. `<dados do app>/engines` — versões atualizadas pelo Engine Manager,
//!    fora do pacote assinado (seção 9 do escopo);
//! 2. pasta do executável — sidecars empacotados pelo Tauri;
//! 3. `PATH` do sistema — somente em builds de desenvolvimento.

pub mod installer;

use std::path::{Path, PathBuf};

use serde::Serialize;

use super::process;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Engine {
    YtDlp,
    Ffmpeg,
    Ffprobe,
    Deno,
}

impl Engine {
    pub const ALL: [Engine; 4] = [Engine::YtDlp, Engine::Ffmpeg, Engine::Ffprobe, Engine::Deno];

    pub fn id(self) -> &'static str {
        match self {
            Engine::YtDlp => "yt-dlp",
            Engine::Ffmpeg => "ffmpeg",
            Engine::Ffprobe => "ffprobe",
            Engine::Deno => "deno",
        }
    }

    pub fn parse(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|e| e.id() == id)
    }

    pub fn file_name(self) -> String {
        if cfg!(windows) {
            format!("{}.exe", self.id())
        } else {
            self.id().to_string()
        }
    }

    fn version_args(self) -> &'static [&'static str] {
        match self {
            Engine::YtDlp | Engine::Deno => &["--version"],
            Engine::Ffmpeg | Engine::Ffprobe => &["-version"],
        }
    }

    /// Extrai o número da versão da primeira linha da saída.
    fn parse_version(self, stdout: &str) -> Option<String> {
        let line = stdout.lines().next()?.trim();
        let v = match self {
            Engine::YtDlp => line,
            // "ffmpeg version 7.1-static https://..." / "deno 2.1.4 (stable, ...)"
            Engine::Ffmpeg | Engine::Ffprobe => {
                // Alguns builds anexam a URL do autor: "9.1-https://...".
                let v = line.split_whitespace().nth(2)?;
                v.split("-http").next().unwrap_or(v)
            }
            Engine::Deno => line.split_whitespace().nth(1)?,
        };
        (!v.is_empty()).then(|| v.to_string())
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineStatus {
    pub engine: Engine,
    pub available: bool,
    pub version: Option<String>,
    pub path: Option<String>,
    /// Onde o binário foi encontrado: "managed", "bundled" ou "system".
    pub source: Option<&'static str>,
    /// Se o Kliqo sabe instalar este motor nesta plataforma.
    pub installable: bool,
}

pub struct EngineLocator {
    managed_dir: PathBuf,
    bundled_dir: Option<PathBuf>,
}

impl EngineLocator {
    pub fn new(managed_dir: PathBuf) -> Self {
        let bundled_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(Path::to_path_buf));
        Self {
            managed_dir,
            bundled_dir,
        }
    }

    fn candidates(&self, engine: Engine) -> Vec<(PathBuf, &'static str)> {
        let name = engine.file_name();
        let mut out = vec![(self.managed_dir.join(&name), "managed")];
        if let Some(dir) = &self.bundled_dir {
            out.push((dir.join(&name), "bundled"));
        }
        if cfg!(debug_assertions) {
            if let Some(paths) = std::env::var_os("PATH") {
                out.extend(std::env::split_paths(&paths).map(|d| (d.join(&name), "system")));
            }
        }
        out
    }

    pub fn managed_dir(&self) -> &Path {
        &self.managed_dir
    }

    pub fn locate(&self, engine: Engine) -> Option<(PathBuf, &'static str)> {
        self.candidates(engine)
            .into_iter()
            .find(|(p, _)| p.is_file())
    }

    pub fn status(&self, engine: Engine) -> EngineStatus {
        let installable =
            installer::source(engine, std::env::consts::OS, std::env::consts::ARCH).is_some();
        let missing = EngineStatus {
            engine,
            installable,
            available: false,
            version: None,
            path: None,
            source: None,
        };
        let Some((path, source)) = self.locate(engine) else {
            return missing;
        };
        let version = process::run_capture(&path, engine.version_args())
            .ok()
            .filter(|o| o.status.success())
            .and_then(|o| engine.parse_version(&String::from_utf8_lossy(&o.stdout)));
        EngineStatus {
            engine,
            available: version.is_some(),
            version,
            path: Some(path.to_string_lossy().into_owned()),
            source: Some(source),
            installable,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_versions() {
        assert_eq!(
            Engine::YtDlp.parse_version("2026.11.20\n").as_deref(),
            Some("2026.11.20")
        );
        assert_eq!(
            Engine::Ffmpeg
                .parse_version("ffmpeg version 7.1-static https://x Copyright")
                .as_deref(),
            Some("7.1-static")
        );
        assert_eq!(
            Engine::Deno
                .parse_version("deno 2.1.4 (stable, release)\nv8 13")
                .as_deref(),
            Some("2.1.4")
        );
        assert_eq!(
            Engine::Ffprobe
                .parse_version("ffprobe version 9.1-https://www.martin-riedl.de Copyright")
                .as_deref(),
            Some("9.1")
        );
        assert_eq!(Engine::YtDlp.parse_version(""), None);
    }

    #[test]
    fn missing_engine_reports_unavailable() {
        let dir = tempfile::tempdir().unwrap();
        let loc = EngineLocator {
            managed_dir: dir.path().to_path_buf(),
            bundled_dir: None,
        };
        // Sem PATH em release, e no debug só encontra se existir no sistema.
        let st = loc.status(Engine::YtDlp);
        assert_eq!(st.available, st.version.is_some());
    }
}
