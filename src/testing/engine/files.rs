//! Files the engine writes, and the scratch folder it writes pictures to.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

/// A temporary folder, removed with this value.
pub(super) struct TempDir(PathBuf);

impl TempDir {
    pub(super) fn new() -> std::io::Result<TempDir> {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("screen-test-{}-{number}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path)?;
        Ok(TempDir(path))
    }

    pub(super) fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub(super) fn join(root: &str, relative: &str) -> String {
    format!("{root}/{relative}")
}

pub(super) fn write_file(path: &str, data: &[u8]) {
    if let Some(folder) = Path::new(path).parent() {
        let _ = std::fs::create_dir_all(folder);
    }
    let _ = std::fs::write(path, data);
}
