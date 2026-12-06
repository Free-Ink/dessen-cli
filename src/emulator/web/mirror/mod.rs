//! eink-qemu's web page, kept on this machine and served from it with the
//! firmware and the card, so the page, the firmware and the card share one
//! origin. Chrome lets a public page (serialx.github.io) read from this
//! machine only after the visitor allows Local network access, and a page
//! run by a service worker cannot even ask: from 127.0.0.1 itself, nothing
//! has to be allowed.
//!
//! Each file is fetched from the hosted page the first time the page asks for
//! it and kept in dsn's cache. Later runs ask the hosted page once per run
//! whether a kept file changed (its `ETag`), but not for `/assets/`, whose
//! names change with their contents; with no network, the kept copy is
//! served.

pub mod stored;

use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use crate::emulator::web::mirror::stored::Stored;

/// The hosted page, without its trailing slash.
pub const UPSTREAM: &str = "https://serialx.github.io/eink-qemu";

/// The page's files whose names change with their contents (Vite's build).
const IMMUTABLE: &str = "/assets/";

/// A file the page asks for that the hosted page has not got, or could not
/// give.
#[derive(Debug)]
pub enum MirrorError {
    NotFound,
    Unavailable(String),
}

/// The hosted page at `upstream`, kept in `dir`.
pub struct Mirror {
    upstream: String,
    stored: Stored,
    agent: ureq::Agent,
    /// Paths asked about upstream during this run.
    checked: Mutex<HashSet<String>>,
}

impl Mirror {
    pub fn new(upstream: &str, dir: &Path) -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(300)))
            .http_status_as_error(false)
            .build()
            .into();
        Mirror {
            upstream: upstream.trim_end_matches('/').to_owned(),
            stored: Stored::new(dir),
            agent,
            checked: Mutex::new(HashSet::new()),
        }
    }

    /// The kept copy of `url_path` (a servable path such as
    /// `/qemu-system-xtensa.wasm`), fetched or refreshed first when needed.
    pub fn file(&self, url_path: &str) -> Result<PathBuf, MirrorError> {
        let kept = self.stored.file(url_path);
        let first_ask = self
            .checked
            .lock()
            .map_or(true, |mut checked| checked.insert(url_path.to_owned()));
        let settled = !first_ask || url_path.starts_with(IMMUTABLE);
        if settled && kept.is_file() {
            return Ok(kept);
        }
        match self.fetch(url_path) {
            Ok(()) => Ok(kept),
            Err(MirrorError::Unavailable(_)) if kept.is_file() => Ok(kept),
            Err(error) => Err(error),
        }
    }

    /// Asks the hosted page for `url_path`, with the kept copy's `ETag`, and
    /// keeps what it answers.
    fn fetch(&self, url_path: &str) -> Result<(), MirrorError> {
        let url = format!("{}{url_path}", self.upstream);
        let mut request = self.agent.get(&url);
        let tag = self.stored.tag(url_path);
        if let Some(tag) = &tag {
            request = request.header("If-None-Match", tag);
        }
        let unavailable =
            |error: &dyn std::fmt::Display| MirrorError::Unavailable(format!("{url}: {error}"));
        let mut response = request.call().map_err(|error| unavailable(&error))?;
        match response.status().as_u16() {
            200 => {
                let tag = response
                    .headers()
                    .get("etag")
                    .and_then(|value| value.to_str().ok())
                    .map(str::to_owned);
                let mut body = response.body_mut().as_reader();
                self.stored
                    .keep(url_path, &mut body, tag.as_deref())
                    .map_err(|error| unavailable(&error))
            }
            304 if tag.is_some() => Ok(()),
            404 => Err(MirrorError::NotFound),
            status => Err(unavailable(&format!("HTTP {status}"))),
        }
    }
}

/// Where dsn keeps the page: `$DSN_CACHE`, else the system's cache folder
/// (`$XDG_CACHE_HOME`, `~/Library/Caches` on macOS, `~/.cache`), in
/// `dsn/eink-qemu`.
pub fn cache_dir() -> io::Result<PathBuf> {
    if let Some(dir) = std::env::var_os("DSN_CACHE") {
        return Ok(PathBuf::from(dir).join("eink-qemu"));
    }
    let base = if let Some(dir) = std::env::var_os("XDG_CACHE_HOME") {
        PathBuf::from(dir)
    } else {
        let home = std::env::var_os("HOME").ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "no home folder to keep eink-qemu's page in (set DSN_CACHE)",
            )
        })?;
        let home = PathBuf::from(home);
        if cfg!(target_os = "macos") {
            home.join("Library/Caches")
        } else {
            home.join(".cache")
        }
    };
    Ok(base.join("dsn").join("eink-qemu"))
}

#[cfg(test)]
mod tests;
