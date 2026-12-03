//! Instalação dos motores a partir das fontes publicadas (RNF010).
//!
//! Fluxo: baixa para um arquivo temporário em `<dados>/engines`, calcula o
//! SHA-256 durante o download, compara com o checksum publicado pela fonte,
//! extrai (se for .zip) e só então substitui o binário de forma atômica.
//! Nada é gravado dentro do pacote assinado do aplicativo.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;

use super::Engine;
use crate::errors::{AppError, AppResult};

/// Limite de segurança para o tamanho de um download de motor.
const MAX_DOWNLOAD_BYTES: u64 = 512 * 1024 * 1024;
const PROGRESS_INTERVAL: Duration = Duration::from_millis(150);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Checksum {
    /// Arquivo com várias linhas `hash  nome` (ex.: SHA2-256SUMS).
    List { url: String, entry: String },
    /// Arquivo com o hash, publicado na URL final do download + sufixo.
    ResolvedSuffix(&'static str),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Archive {
    /// O download já é o executável.
    Raw,
    /// Zip contendo os executáveis (procurados pelo nome do arquivo).
    Zip,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallSource {
    pub url: String,
    pub checksum: Checksum,
    pub archive: Archive,
    /// Motores entregues por este pacote (o zip do FFmpeg no Windows traz os dois).
    pub provides: Vec<Engine>,
}

/// Fonte de instalação de cada motor por plataforma. Função pura, testável.
pub fn source(engine: Engine, os: &str, arch: &str) -> Option<InstallSource> {
    match engine {
        Engine::YtDlp => {
            let asset = match (os, arch) {
                ("macos", _) => "yt-dlp_macos",
                ("windows", "x86_64") => "yt-dlp.exe",
                ("windows", "aarch64") => "yt-dlp_arm64.exe",
                ("linux", "x86_64") => "yt-dlp_linux",
                ("linux", "aarch64") => "yt-dlp_linux_aarch64",
                _ => return None,
            };
            let base = "https://github.com/yt-dlp/yt-dlp/releases/latest/download";
            Some(InstallSource {
                url: format!("{base}/{asset}"),
                checksum: Checksum::List {
                    url: format!("{base}/SHA2-256SUMS"),
                    entry: asset.into(),
                },
                archive: Archive::Raw,
                provides: vec![Engine::YtDlp],
            })
        }
        Engine::Deno => {
            let target = match (os, arch) {
                ("macos", "x86_64") => "x86_64-apple-darwin",
                ("macos", "aarch64") => "aarch64-apple-darwin",
                ("windows", "x86_64") => "x86_64-pc-windows-msvc",
                ("linux", "x86_64") => "x86_64-unknown-linux-gnu",
                ("linux", "aarch64") => "aarch64-unknown-linux-gnu",
                _ => return None,
            };
            let base = "https://github.com/denoland/deno/releases/latest/download";
            let file = format!("deno-{target}.zip");
            Some(InstallSource {
                url: format!("{base}/{file}"),
                checksum: Checksum::List {
                    url: format!("{base}/{file}.sha256sum"),
                    entry: file,
                },
                archive: Archive::Zip,
                provides: vec![Engine::Deno],
            })
        }
        Engine::Ffmpeg | Engine::Ffprobe => {
            match os {
                // Builds estáticos de BtbN/FFmpeg-Builds (ffmpeg + ffprobe no mesmo zip).
                "windows" => {
                    let flavor = match arch {
                        "x86_64" => "win64",
                        "aarch64" => "winarm64",
                        _ => return None,
                    };
                    let base = "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest";
                    let file = format!("ffmpeg-master-latest-{flavor}-gpl.zip");
                    Some(InstallSource {
                        url: format!("{base}/{file}"),
                        checksum: Checksum::List {
                            url: format!("{base}/checksums.sha256"),
                            entry: file,
                        },
                        archive: Archive::Zip,
                        provides: vec![Engine::Ffmpeg, Engine::Ffprobe],
                    })
                }
                // Builds estáticos de Martin Riedl (um zip por executável).
                "macos" | "linux" => {
                    let a = match arch {
                        "x86_64" => "amd64",
                        "aarch64" => "arm64",
                        _ => return None,
                    };
                    Some(InstallSource {
                    url: format!("https://ffmpeg.martin-riedl.de/redirect/latest/{os}/{a}/release/{}.zip", engine.id()),
                    checksum: Checksum::ResolvedSuffix(".sha256"),
                    archive: Archive::Zip,
                    provides: vec![engine],
                })
                }
                _ => None,
            }
        }
    }
}

/// Extrai o hash SHA-256 de um arquivo de checksums.
/// Com `entry`, procura a linha cujo nome de arquivo coincide exatamente.
pub fn parse_checksum(text: &str, entry: Option<&str>) -> Option<String> {
    let is_hash = |t: &str| t.len() == 64 && t.bytes().all(|b| b.is_ascii_hexdigit());
    text.lines().find_map(|line| {
        let mut parts = line.split_whitespace();
        let hash = parts.next().filter(|h| is_hash(h))?;
        match entry {
            Some(name) => {
                let file = parts.next()?.trim_start_matches('*');
                (file == name).then(|| hash.to_ascii_lowercase())
            }
            None => Some(hash.to_ascii_lowercase()),
        }
    })
}

#[derive(Debug, Clone, Copy)]
pub enum Stage {
    Downloading,
    Verifying,
    Extracting,
}

pub struct Progress {
    pub stage: Stage,
    pub downloaded: u64,
    pub total: Option<u64>,
}

fn network_err(e: reqwest::Error) -> AppError {
    AppError::Network(if e.is_timeout() {
        "Tempo de conexão esgotado.".into()
    } else if e.is_connect() {
        "Sem conexão com a internet.".into()
    } else {
        e.without_url().to_string()
    })
}

fn client() -> AppResult<reqwest::Client> {
    reqwest::Client::builder()
        .user_agent(concat!("Kliqo-Downloader/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(15))
        .read_timeout(Duration::from_secs(60))
        .https_only(true)
        .build()
        .map_err(network_err)
}

/// Baixa, verifica e instala os executáveis de `src` em `dest_dir`.
pub async fn install(
    src: &InstallSource,
    dest_dir: &Path,
    mut on_progress: impl FnMut(Progress),
) -> AppResult<Vec<Engine>> {
    std::fs::create_dir_all(dest_dir)?;
    let http = client()?;

    let resp = http
        .get(&src.url)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(network_err)?;
    let total = resp.content_length();
    if total.is_some_and(|t| t > MAX_DOWNLOAD_BYTES) {
        return Err(AppError::Validation(
            "Arquivo do motor maior que o permitido.".into(),
        ));
    }

    // O checksum é obtido antes de consumir o corpo, para falhar cedo.
    let (sum_url, entry) = match &src.checksum {
        Checksum::List { url, entry } => (url.clone(), Some(entry.as_str())),
        Checksum::ResolvedSuffix(sfx) => (format!("{}{sfx}", resp.url()), None),
    };
    let sums = http
        .get(&sum_url)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(network_err)?
        .text()
        .await
        .map_err(network_err)?;
    let expected = parse_checksum(&sums, entry)
        .ok_or_else(|| AppError::Validation("Checksum do motor não encontrado na fonte.".into()))?;

    let tmp = dest_dir.join(".download.part");
    let result = download_verified(resp, &tmp, total, &expected, &mut on_progress).await;
    if let Err(e) = result {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }

    on_progress(Progress {
        stage: Stage::Extracting,
        downloaded: total.unwrap_or(0),
        total,
    });
    let src_owned = src.clone();
    let dest = dest_dir.to_path_buf();
    let tmp_c = tmp.clone();
    let installed = tauri::async_runtime::spawn_blocking(move || place(&src_owned, &tmp_c, &dest))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let _ = std::fs::remove_file(&tmp);
    installed
}

async fn download_verified(
    mut resp: reqwest::Response,
    tmp: &Path,
    total: Option<u64>,
    expected: &str,
    on_progress: &mut impl FnMut(Progress),
) -> AppResult<()> {
    let mut file = tokio::fs::File::create(tmp).await?;
    let mut hasher = Sha256::new();
    let mut downloaded = 0u64;
    let mut last = Instant::now();

    on_progress(Progress {
        stage: Stage::Downloading,
        downloaded,
        total,
    });
    while let Some(chunk) = resp.chunk().await.map_err(network_err)? {
        downloaded += chunk.len() as u64;
        if downloaded > MAX_DOWNLOAD_BYTES {
            return Err(AppError::Validation(
                "Arquivo do motor maior que o permitido.".into(),
            ));
        }
        hasher.update(&chunk);
        file.write_all(&chunk).await?;
        if last.elapsed() >= PROGRESS_INTERVAL {
            last = Instant::now();
            on_progress(Progress {
                stage: Stage::Downloading,
                downloaded,
                total,
            });
        }
    }
    file.flush().await?;
    drop(file);

    on_progress(Progress {
        stage: Stage::Verifying,
        downloaded,
        total,
    });
    let actual = format!("{:x}", hasher.finalize());
    if actual != expected {
        return Err(AppError::Validation(
            "A verificação de integridade falhou (SHA-256 diferente). O arquivo foi descartado."
                .into(),
        ));
    }
    Ok(())
}

/// Coloca os executáveis no destino: escreve em `.new` e renomeia por cima.
fn place(src: &InstallSource, tmp: &Path, dest_dir: &Path) -> AppResult<Vec<Engine>> {
    match src.archive {
        Archive::Raw => {
            let engine = src.provides[0];
            let staged = dest_dir.join(format!(".{}.new", engine.file_name()));
            std::fs::copy(tmp, &staged)?;
            finalize(&staged, &dest_dir.join(engine.file_name()))?;
        }
        Archive::Zip => {
            let mut zip = zip::ZipArchive::new(std::fs::File::open(tmp)?)
                .map_err(|e| AppError::Internal(format!("zip inválido: {e}")))?;
            for engine in &src.provides {
                let wanted = engine.file_name();
                let index = (0..zip.len())
                    .find(|&i| {
                        zip.by_index(i).ok().is_some_and(|f| {
                            f.is_file()
                                && Path::new(f.name())
                                    .file_name()
                                    .is_some_and(|n| n == wanted.as_str())
                        })
                    })
                    .ok_or_else(|| {
                        AppError::Internal(format!("{wanted} não encontrado no pacote"))
                    })?;
                let mut entry = zip
                    .by_index(index)
                    .map_err(|e| AppError::Internal(e.to_string()))?;
                if entry.size() > MAX_DOWNLOAD_BYTES {
                    return Err(AppError::Validation(
                        "Executável maior que o permitido.".into(),
                    ));
                }
                let staged = dest_dir.join(format!(".{wanted}.new"));
                let mut out = std::fs::File::create(&staged)?;
                let mut buf = vec![0u8; 64 * 1024];
                loop {
                    let n = entry.read(&mut buf)?;
                    if n == 0 {
                        break;
                    }
                    out.write_all(&buf[..n])?;
                }
                out.sync_all()?;
                drop(out);
                finalize(&staged, &dest_dir.join(&wanted))?;
            }
        }
    }
    Ok(src.provides.clone())
}

fn finalize(staged: &PathBuf, target: &Path) -> AppResult<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(staged, std::fs::Permissions::from_mode(0o755))?;
    }
    // No Windows, rename não substitui um arquivo existente.
    #[cfg(windows)]
    if target.exists() {
        std::fs::remove_file(target)?;
    }
    std::fs::rename(staged, target)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_checksum_lists() {
        let sums = "622ed48023cac1daa52a3bf3a6ac38f03514de214b5f0fa069389fd0f6d17e5c  yt-dlp.exe\n\
                    57654854886d0398a798895aadf5173e2749fbb5e249b9f3728022ab376e11fb  yt-dlp_macos\n";
        assert_eq!(
            parse_checksum(sums, Some("yt-dlp_macos")).as_deref(),
            Some("57654854886d0398a798895aadf5173e2749fbb5e249b9f3728022ab376e11fb")
        );
        // Nome parecido não pode casar.
        assert_eq!(parse_checksum(sums, Some("yt-dlp")), None);
        let single =
            "35B3D82CCCC2C1D644D49D15F5E57EB913A08EF68F798042C90EECEC62C51F1E  ffmpeg.zip\n";
        assert_eq!(
            parse_checksum(single, None).as_deref(),
            Some("35b3d82cccc2c1d644d49d15f5e57eb913a08ef68f798042c90eecec62c51f1e")
        );
        assert_eq!(parse_checksum("<html>not found</html>", None), None);
    }

    #[test]
    fn every_engine_installable_on_supported_targets() {
        for (os, arch) in [
            ("macos", "x86_64"),
            ("macos", "aarch64"),
            ("windows", "x86_64"),
            ("linux", "x86_64"),
        ] {
            for e in Engine::ALL {
                let s = source(e, os, arch).unwrap_or_else(|| panic!("{} {os} {arch}", e.id()));
                assert!(s.url.starts_with("https://"));
                assert!(s.provides.contains(&e));
            }
        }
        assert!(source(Engine::YtDlp, "freebsd", "x86_64").is_none());
    }

    #[test]
    fn places_raw_and_zip_payloads() {
        let dir = tempfile::tempdir().unwrap();
        let tmp = dir.path().join(".download.part");

        std::fs::write(&tmp, b"bin").unwrap();
        let raw = source(Engine::YtDlp, std::env::consts::OS, std::env::consts::ARCH).unwrap();
        place(&raw, &tmp, dir.path()).unwrap();
        assert_eq!(
            std::fs::read(dir.path().join(Engine::YtDlp.file_name())).unwrap(),
            b"bin"
        );

        let mut w = zip::ZipWriter::new(std::fs::File::create(&tmp).unwrap());
        w.start_file(
            format!("pkg/bin/{}", Engine::Deno.file_name()),
            zip::write::SimpleFileOptions::default(),
        )
        .unwrap();
        w.write_all(b"deno").unwrap();
        w.finish().unwrap();
        let z = InstallSource {
            url: String::new(),
            checksum: Checksum::ResolvedSuffix(""),
            archive: Archive::Zip,
            provides: vec![Engine::Deno],
        };
        place(&z, &tmp, dir.path()).unwrap();
        assert_eq!(
            std::fs::read(dir.path().join(Engine::Deno.file_name())).unwrap(),
            b"deno"
        );
    }

    /// Teste de rede real: `cargo test -- --ignored installs_from_network`.
    #[test]
    #[ignore]
    fn installs_from_network() {
        let dir = tempfile::tempdir().unwrap();
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        for engine in [Engine::YtDlp, Engine::Deno, Engine::Ffprobe] {
            let src = source(engine, std::env::consts::OS, std::env::consts::ARCH).unwrap();
            let mut last_stage = String::new();
            rt.block_on(install(&src, dir.path(), |p| {
                last_stage = format!("{:?}", p.stage)
            }))
            .unwrap();
            assert_eq!(last_stage, "Extracting");
            let loc = super::super::EngineLocator::new(dir.path().to_path_buf());
            let st = loc.status(engine);
            assert!(st.available, "{} não executou", engine.id());
            assert_eq!(st.source, Some("managed"));
            println!("{} {}", engine.id(), st.version.unwrap());
        }
    }
}
