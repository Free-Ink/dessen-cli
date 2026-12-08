//! The storage and network a walk gives an app: folders in the app's own
//! tests, named relative to its scenario file. dsn knows no app's data.
//!
//! - `fs=<folder>[,<folder>...]`: the storage root, a copy of the folders
//!   (each one's files over the ones before), so a run never writes to the
//!   tests. What the firmware would give the app, the shelf, the runtime
//!   reads from it too: `.dessen/shelf.tsv` (dessen's `docs/writing-apps.md`,
//!   "Test data"). `fs=empty`: an empty storage root.
//! - `net=<folder>`: the network fixtures, `<host>/<path>` files, read where
//!   they are (the runtime only reads them).

use std::path::{Path, PathBuf};
use std::{fs, io};

/// Copies the files and folders under `from` into `to`, replacing files of
/// the same name; anything else (a link) is refused, as the runtime would.
fn copy_folder(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let target = to.join(entry.file_name());
        if kind.is_dir() {
            copy_folder(&entry.path(), &target)?;
        } else if kind.is_file() {
            fs::copy(entry.path(), &target)?;
        } else {
            return Err(io::Error::other(format!(
                "{}: not a file or a folder",
                entry.path().display()
            )));
        }
    }
    Ok(())
}

/// The storage and network roots a walk's `fs=` and `net=` give an app: the
/// folders under `base` (the scenario file's folder), the storage copied into
/// `scratch/fs`. `None` for an option not given.
pub fn storage(
    fs_folders: &str,
    net_folder: &str,
    base: &Path,
    scratch: &Path,
) -> Result<(Option<PathBuf>, Option<PathBuf>), String> {
    let folder = |option: &str, name: &str| {
        let path = base.join(name);
        if path.is_dir() {
            Ok(path)
        } else {
            Err(format!("{option}={name}: no folder {}", path.display()))
        }
    };
    let net = if net_folder.is_empty() {
        None
    } else {
        Some(folder("net", net_folder)?)
    };
    if fs_folders.is_empty() {
        return Ok((None, net));
    }
    let root = scratch.join("fs");
    fs::create_dir_all(&root).map_err(|error| format!("fs={fs_folders}: {error}"))?;
    if fs_folders != "empty" {
        for name in fs_folders.split(',') {
            copy_folder(&folder("fs", name)?, &root)
                .map_err(|error| format!("fs={name}: {error}"))?;
        }
    }
    Ok((Some(root), net))
}

#[cfg(test)]
mod tests;
