//! Minimal HTTP layer over `ureq`.
//!
//! Goals:
//! - Mirror-aware: try a primary URL, then a list of mirror rewrite rules.
//! - Progress: stream the body to a file while reporting bytes read.
//! - Self-test: a small "probe" that measures latency/availability.

use std::io::{self, Read, Write};
use std::path::Path;
use std::time::{Duration, Instant};

pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(12);

/// Outcome of probing a single URL.
#[derive(Debug, Clone)]
pub struct ProbeResult {
    pub url: String,
    pub reachable: bool,
    pub ms: u128,
    pub status: Option<u16>,
}

impl ProbeResult {
    pub fn ok_label(&self) -> &'static str {
        if self.reachable {
            "✓"
        } else {
            "✗"
        }
    }
}

/// Probe `url` with a HEAD (falling back to GET with a tiny read) to measure
/// reachability and rough latency.
pub fn probe(url: &str) -> ProbeResult {
    let start = Instant::now();
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(DEFAULT_TIMEOUT)
        .timeout_read(DEFAULT_TIMEOUT)
        .redirects(5)
        .build();
    let res = agent.head(url).call();
    match res {
        Ok(resp) => {
            let status = resp.status();
            let reachable = status < 500;
            ProbeResult {
                url: url.to_string(),
                reachable,
                ms: start.elapsed().as_millis(),
                status: Some(status),
            }
        }
        Err(_) => {
            // Some servers reject HEAD; try a tiny GET as a fallback.
            let get = agent.get(url).call();
            match get {
                Ok(resp) => {
                    let status = resp.status();
                    let reachable = status < 500;
                    ProbeResult {
                        url: url.to_string(),
                        reachable,
                        ms: start.elapsed().as_millis(),
                        status: Some(status),
                    }
                }
                Err(_) => ProbeResult {
                    url: url.to_string(),
                    reachable: false,
                    ms: start.elapsed().as_millis(),
                    status: None,
                },
            }
        }
    }
}

/// Rewrite a canonical GitHub/raw URL through a mirror rule. Returns the
/// rewritten URL, or the original if no rule applies.
pub fn through_mirror(mirror: &Mirror, url: &str) -> String {
    if let Some(transform) = &mirror.transform {
        return transform(url);
    }
    // Substitution-style mirrors use string replace over a template pair.
    if let Some((from, to)) = &mirror.subst {
        if url.contains(from.as_str()) {
            return url.replace(from, to);
        }
    }
    url.to_string()
}

/// A mirror describes how to rewrite a canonical URL. Exactly one of
/// `subst` (a (needle, replacement) pair) or `transform` (a function) is set.
#[derive(Clone)]
pub struct Mirror {
    pub name: &'static str,
    pub region: &'static str,
    pub home: &'static str,
    /// Substitution style: replace `needle` with `replacement`.
    pub subst: Option<(String, String)>,
    /// Function style: arbitrary URL transformation.
    pub transform: Option<fn(&str) -> String>,
}

impl std::fmt::Debug for Mirror {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Mirror")
            .field("name", &self.name)
            .field("region", &self.region)
            .field("home", &self.home)
            .field("has_subst", &self.subst.is_some())
            .field("has_transform", &self.transform.is_some())
            .finish()
    }
}

/// Download `urls` (tried in order) to `dest`, returning which URL succeeded.
/// `on_progress(total_bytes_read, content_length)` is called periodically.
pub fn download_first<F: FnMut(u64, Option<u64>)>(
    urls: &[String],
    dest: &Path,
    mut on_progress: F,
) -> Result<String, DownloadError> {
    let mut last_err = DownloadError::NoSources;
    for url in urls {
        match download_one(url, dest, &mut on_progress) {
            Ok(()) => return Ok(url.clone()),
            Err(e) => last_err = e,
        }
    }
    Err(last_err)
}

#[derive(Debug)]
pub enum DownloadError {
    NoSources,
    Http(String),
    Io(io::Error),
}

impl std::fmt::Display for DownloadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DownloadError::NoSources => write!(f, "no download sources available"),
            DownloadError::Http(s) => write!(f, "http: {s}"),
            DownloadError::Io(e) => write!(f, "io: {e}"),
        }
    }
}

impl std::error::Error for DownloadError {}

fn download_one<F: FnMut(u64, Option<u64>)>(
    url: &str,
    dest: &Path,
    on_progress: &mut F,
) -> Result<(), DownloadError> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(DEFAULT_TIMEOUT)
        .timeout_read(Duration::from_secs(60))
        .redirects(10)
        .build();

    let resp = agent
        .get(url)
        .set("User-Agent", "lazyterminal/0.1 (+https://github.com/)") // no canonical repo yet
        .call()
        .map_err(|e| DownloadError::Http(e.to_string()))?;
    let status = resp.status();
    if !(200..300).contains(&status) {
        return Err(DownloadError::Http(format!("HTTP {status} for {url}")));
    }
    let content_length = resp
        .header("Content-Length")
        .and_then(|v| v.parse::<u64>().ok());

    let mut reader = resp.into_reader();
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(DownloadError::Io)?;
    }
    let mut file = std::fs::File::create(dest).map_err(DownloadError::Io)?;
    let mut buf = [0u8; 64 * 1024];
    let mut read_total: u64 = 0;
    loop {
        let n = reader.read(&mut buf).map_err(|e| {
            // Map unexpected-eof during body read to io error.
            DownloadError::Io(e)
        })?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n]).map_err(DownloadError::Io)?;
        read_total += n as u64;
        on_progress(read_total, content_length);
    }
    file.sync_all().map_err(DownloadError::Io)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mirror_subst() {
        let mirror = Mirror {
            name: "gh-mirror",
            region: "cn",
            home: "https://mirror.example.com",
            subst: Some(("github.com".to_string(), "mirror.example.com".to_string())),
            transform: None,
        };
        let url = "https://github.com/user/repo/releases/download/v1.0/file.zip";
        let result = through_mirror(&mirror, url);
        assert_eq!(result, "https://mirror.example.com/user/repo/releases/download/v1.0/file.zip");
        assert!(result.contains("mirror.example.com"));
        assert!(!result.contains("github.com"));
    }

    #[test]
    fn test_mirror_transform() {
        let mirror = Mirror {
            name: "transform-mirror",
            region: "global",
            home: "https://transform.example.com",
            subst: None,
            transform: Some(|url: &str| {
                url.replace("github.com", "transform.example.com")
                    .replace("raw.githubusercontent.com", "transform.example.com/raw")
            }),
        };
        let url = "https://raw.githubusercontent.com/user/repo/main/file.txt";
        let result = through_mirror(&mirror, url);
        assert_eq!(result, "https://transform.example.com/raw/user/repo/main/file.txt");
    }

    #[test]
    fn test_mirror_no_match() {
        let mirror = Mirror {
            name: "gh-mirror",
            region: "cn",
            home: "https://mirror.example.com",
            subst: Some(("github.com".to_string(), "mirror.example.com".to_string())),
            transform: None,
        };
        let url = "https://gitlab.com/user/repo";
        let result = through_mirror(&mirror, url);
        assert_eq!(result, url);
    }

    #[test]
    fn test_probe_result_labels() {
        let reachable = ProbeResult {
            url: "https://example.com".into(),
            reachable: true,
            ms: 42,
            status: Some(200),
        };
        assert_eq!(reachable.ok_label(), "✓");

        let unreachable = ProbeResult {
            url: "https://example.com".into(),
            reachable: false,
            ms: 5000,
            status: None,
        };
        assert_eq!(unreachable.ok_label(), "✗");
    }

    #[test]
    fn test_download_error_display() {
        let no_sources = DownloadError::NoSources;
        assert_eq!(no_sources.to_string(), "no download sources available");

        let http_err = DownloadError::Http("404 Not Found".into());
        assert_eq!(http_err.to_string(), "http: 404 Not Found");

        let io_err = DownloadError::Io(io::Error::new(io::ErrorKind::NotFound, "file not found"));
        let msg = io_err.to_string();
        assert!(msg.starts_with("io: "));
        assert!(msg.contains("file not found"));
    }
}
