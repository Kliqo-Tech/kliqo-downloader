//! Validação de URLs de mídia (RF009, RNF006).
//!
//! Aceita apenas http/https com host público. A URL validada é sempre passada
//! ao yt-dlp como argumento isolado, nunca concatenada em uma linha de shell.

use serde::Serialize;
use url::{Host, Url};

const MAX_URL_LEN: usize = 2048;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum UrlKind {
    Video,
    Playlist,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidatedUrl {
    pub url: String,
    pub host: String,
    pub kind: UrlKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UrlError {
    Empty,
    TooLong,
    Malformed,
    UnsupportedScheme,
    LocalHost,
    Credentials,
}

impl UrlError {
    pub fn message(&self) -> &'static str {
        match self {
            UrlError::Empty => "Informe um link.",
            UrlError::TooLong => "O link é longo demais.",
            UrlError::Malformed => "O link não é válido.",
            UrlError::UnsupportedScheme => "Use um link http ou https.",
            UrlError::LocalHost => "Endereços locais ou de rede interna não são aceitos.",
            UrlError::Credentials => "Links com usuário e senha embutidos não são aceitos.",
        }
    }
}

pub fn validate(input: &str) -> Result<ValidatedUrl, UrlError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(UrlError::Empty);
    }
    if trimmed.len() > MAX_URL_LEN {
        return Err(UrlError::TooLong);
    }
    if trimmed.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err(UrlError::Malformed);
    }

    let url = Url::parse(trimmed).map_err(|_| UrlError::Malformed)?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(UrlError::UnsupportedScheme);
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(UrlError::Credentials);
    }

    let host = match url.host() {
        Some(Host::Domain(d)) => {
            let d = d.to_ascii_lowercase();
            if d == "localhost"
                || d.ends_with(".localhost")
                || d.ends_with(".local")
                || !d.contains('.')
            {
                return Err(UrlError::LocalHost);
            }
            d
        }
        Some(Host::Ipv4(ip)) => {
            if ip.is_private() || ip.is_loopback() || ip.is_link_local() || ip.is_unspecified() {
                return Err(UrlError::LocalHost);
            }
            ip.to_string()
        }
        Some(Host::Ipv6(ip)) => {
            if ip.is_loopback() || ip.is_unspecified() || (ip.segments()[0] & 0xfe00) == 0xfc00 {
                return Err(UrlError::LocalHost);
            }
            ip.to_string()
        }
        None => return Err(UrlError::Malformed),
    };

    let kind = classify(&url);
    Ok(ValidatedUrl {
        url: url.to_string(),
        host,
        kind,
    })
}

/// Heurística inicial de playlist; a confirmação final vem dos metadados do yt-dlp.
fn classify(url: &Url) -> UrlKind {
    let path = url.path().to_ascii_lowercase();
    let has_list = url.query_pairs().any(|(k, _)| k == "list");
    let is_watch = path.starts_with("/watch") || path.starts_with("/shorts/");
    if path.starts_with("/playlist") || path.contains("/sets/") || (has_list && !is_watch) {
        UrlKind::Playlist
    } else {
        UrlKind::Video
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_video_url() {
        let v = validate("  https://www.youtube.com/watch?v=dQw4w9WgXcQ ").unwrap();
        assert_eq!(v.kind, UrlKind::Video);
        assert_eq!(v.host, "www.youtube.com");
    }

    #[test]
    fn detects_playlist() {
        let v = validate("https://www.youtube.com/playlist?list=PL123").unwrap();
        assert_eq!(v.kind, UrlKind::Playlist);
    }

    #[test]
    fn video_inside_playlist_is_video() {
        let v = validate("https://www.youtube.com/watch?v=abc&list=PL123").unwrap();
        assert_eq!(v.kind, UrlKind::Video);
    }

    #[test]
    fn rejects_bad_input() {
        assert_eq!(validate(""), Err(UrlError::Empty));
        assert_eq!(
            validate("file:///etc/passwd"),
            Err(UrlError::UnsupportedScheme)
        );
        assert_eq!(
            validate("javascript:alert(1)"),
            Err(UrlError::UnsupportedScheme)
        );
        assert_eq!(
            validate("http://localhost:8080/x"),
            Err(UrlError::LocalHost)
        );
        assert_eq!(validate("http://192.168.0.1/x"), Err(UrlError::LocalHost));
        assert_eq!(validate("http://[::1]/x"), Err(UrlError::LocalHost));
        assert_eq!(
            validate("https://u:p@example.com/x"),
            Err(UrlError::Credentials)
        );
        assert_eq!(
            validate("https://example.com/a b"),
            Err(UrlError::Malformed)
        );
        assert_eq!(
            validate("https://example.com/;rm -rf\n"),
            Err(UrlError::Malformed)
        );
        assert_eq!(
            validate(&format!("https://e.com/{}", "a".repeat(3000))),
            Err(UrlError::TooLong)
        );
    }
}
