//! `dsn new`: an app folder made from the Dessen CLI's `templates/xpui-app`,
//! renamed for the new app. The template is a real app (Tally, with its
//! goldens); this repository's CI makes an app with `dsn new` and builds,
//! tests, checks and lints it. dsn carries its files and leaves the goldens
//! out, since a new app's pictures are its own.

pub mod author;
pub mod choices;
pub mod names;
pub mod readers;
pub mod template;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use crate::project::manifest::{Manifest, unmet};
use crate::scaffold::names::{check_name, check_title};
use crate::scaffold::readers::Reader;
use crate::scaffold::template::{ICON, TEMPLATE, render};

/// A new app's version, in its manifest and in its Cargo.toml.
pub const FIRST_VERSION: &str = "0.1.0";

/// An app to make.
pub struct NewApp {
    /// The package, the binary and the app's folder on the card.
    pub name: String,
    pub manifest: Manifest,
    /// The readers its screen tests are for: their screens are its golden
    /// sizes, and the walks on a board none of them has are left out.
    pub readers: Vec<Reader>,
    /// Where to make it.
    pub folder: PathBuf,
}

/// Writes the app's folder; returns the files made, relative to it.
pub fn create(app: &NewApp) -> Result<Vec<PathBuf>> {
    check_name(&app.name)?;
    check_title(&app.manifest.title)?;
    if app.readers.is_empty() {
        bail!("no reader to test the app on: name one at least");
    }
    if let Some(reader) = app
        .readers
        .iter()
        .find(|reader| !unmet(&app.manifest.requires, reader.board.has()).is_empty())
    {
        bail!(
            "the {} cannot run an app that requires {}",
            reader.title,
            app.manifest.requires.join(", ")
        );
    }
    if app.folder.exists() && !is_empty(&app.folder)? {
        bail!("{} already exists and is not empty", app.folder.display());
    }
    let mut files = vec![(PathBuf::from("app.json"), app.manifest.to_json())];
    files.extend(TEMPLATE.iter().map(|(path, text)| render(path, text, app)));
    for (path, text) in &files {
        write(&app.folder.join(path), text.as_bytes())?;
    }
    let mut made: Vec<PathBuf> = files.into_iter().map(|(path, _)| path).collect();
    // The template's icon, under the name the manifest gives it.
    if let Some(icon) = &app.manifest.icon {
        write(&app.folder.join(icon), ICON)?;
        made.push(PathBuf::from(icon));
    }
    Ok(made)
}

/// Nothing in the folder but what any folder may hold before an app: a git
/// repository and the desktop's own files.
pub fn is_empty(folder: &Path) -> Result<bool> {
    for entry in
        std::fs::read_dir(folder).with_context(|| format!("cannot list {}", folder.display()))?
    {
        let name = entry?.file_name();
        if !IGNORED_IN_AN_EMPTY_FOLDER.contains(&name.to_string_lossy().as_ref()) {
            return Ok(false);
        }
    }
    Ok(true)
}

const IGNORED_IN_AN_EMPTY_FOLDER: [&str; 3] = [".git", ".DS_Store", "Thumbs.db"];

fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)
            .with_context(|| format!("cannot make {}", folder.display()))?;
    }
    std::fs::write(path, bytes).with_context(|| format!("cannot write {}", path.display()))
}

#[cfg(test)]
mod tests;
