//! The kept copies: each file under the cache folder at its URL path, and its
//! `ETag` beside it in `etags/`. A file is written to a temporary name and
//! renamed, so a page asking for it meanwhile gets the old copy or the new
//! one, never half of one.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

const FILES: &str = "files";
const TAGS: &str = "etags";

/// Temporary names, unique within the process.
static NEXT_TEMPORARY: AtomicU64 = AtomicU64::new(0);

pub struct Stored {
    dir: PathBuf,
}

impl Stored {
    pub fn new(dir: &Path) -> Self {
        Stored {
            dir: dir.to_path_buf(),
        }
    }

    /// Where `url_path` (plain names under `/`) is kept.
    pub fn file(&self, url_path: &str) -> PathBuf {
        self.dir.join(FILES).join(url_path.trim_start_matches('/'))
    }

    /// The `ETag` the hosted page gave for the kept copy, if any.
    pub fn tag(&self, url_path: &str) -> Option<String> {
        if !self.file(url_path).is_file() {
            return None;
        }
        fs::read_to_string(self.tag_file(url_path))
            .ok()
            .filter(|tag| !tag.is_empty())
    }

    /// Keeps `body` as `url_path`'s copy, with its `ETag` (or none).
    pub fn keep(&self, url_path: &str, body: &mut impl Read, tag: Option<&str>) -> io::Result<()> {
        let file = self.file(url_path);
        let folder = file.parent().unwrap_or(&self.dir);
        fs::create_dir_all(folder)?;
        let temporary = folder.join(format!(
            ".partial-{}-{}",
            std::process::id(),
            NEXT_TEMPORARY.fetch_add(1, Ordering::Relaxed)
        ));
        let written = io::copy(body, &mut File::create(&temporary)?)
            .and_then(|_| fs::rename(&temporary, &file));
        if written.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        written?;
        let tag_file = self.tag_file(url_path);
        match tag {
            Some(tag) => {
                fs::create_dir_all(tag_file.parent().unwrap_or(&self.dir))?;
                fs::write(tag_file, tag)
            }
            None => match fs::remove_file(tag_file) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
                _ => Ok(()),
            },
        }
    }

    fn tag_file(&self, url_path: &str) -> PathBuf {
        self.dir
            .join(TAGS)
            .join(format!("{}.etag", url_path.trim_start_matches('/')))
    }
}
