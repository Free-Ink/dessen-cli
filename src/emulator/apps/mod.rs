//! What `dsn run` puts on the card: the app it built from the Cargo package,
//! or apps already built, by `make sd`, a Zig or C build, or a `dsn build`
//! elsewhere: an app's folder (`app.bin`, `manifest.json` and any files
//! beside them), its `app.bin`, or a folder of such folders.

use std::path::{Path, PathBuf};

use anyhow::{Result, bail};

use crate::install::built_apps;
use crate::project::Project;
use crate::settings::files::cache_folder;

/// The apps on the run's card, and where the run keeps what it makes.
pub struct Apps {
    /// Each app's card folder, with its name on the card: `/plugins/<name>/`.
    pub plugins: Vec<(PathBuf, String)>,
    /// The folder each run's own folder goes in: `build/emulator/` in a
    /// project; for apps already built, `emulator/` in dsn's cache folder,
    /// so nothing is written beside them.
    pub runs: PathBuf,
    /// The folder messages give paths from: the app's root, in a project.
    pub root: Option<PathBuf>,
}

impl Apps {
    /// The project's app, its card folder staged at `plugin`.
    pub fn of_project(project: &Project, plugin: PathBuf) -> Apps {
        Apps {
            plugins: vec![(plugin, project.binary.clone())],
            runs: project.build_dir().join("emulator"),
            root: Some(project.root.clone()),
        }
    }

    /// Apps already built, as [`built_at`] found them.
    pub fn built(plugins: Vec<(PathBuf, String)>) -> Result<Apps> {
        Ok(Apps {
            plugins,
            runs: cache_folder()?.join("emulator"),
            root: None,
        })
    }

    /// The app's name on the card when the card holds only one: the one
    /// that can be the Home screen.
    pub fn only(&self) -> Option<&str> {
        match self.plugins.as_slice() {
            [(_, name)] => Some(name),
            _ => None,
        }
    }

    /// `path` for messages: from the app's root, in a project.
    pub fn show(&self, path: &Path) -> String {
        self.root
            .as_deref()
            .and_then(|root| path.strip_prefix(root).ok())
            .unwrap_or(path)
            .display()
            .to_string()
    }
}

/// The apps already built at `path`, when it names some: an `app.bin`, a
/// folder with one, or a folder of such folders (`make sd`'s
/// `build/sd/plugins/`) that is not itself a Cargo package. `None` when it
/// names none: `path` is in an app's project, to build.
pub fn built_at(path: &Path) -> Result<Option<Vec<(PathBuf, String)>>> {
    let path = std::path::absolute(path)?;
    if path.is_file() {
        let Some(folder) = path.parent().filter(|_| path.ends_with("app.bin")) else {
            bail!(
                "{} is not an app dsn can run: name a built app's folder (its app.bin and \
                 manifest.json, as make sd and dsn build leave it), or its app.bin",
                path.display()
            );
        };
        return built_apps(folder).map(Some);
    }
    if path.join("app.bin").is_file() {
        return built_apps(&path).map(Some);
    }
    if !path.is_dir() || path.join("Cargo.toml").is_file() {
        return Ok(None);
    }
    let holds_apps = std::fs::read_dir(&path)?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .any(|folder| folder.join("app.bin").is_file());
    if holds_apps {
        built_apps(&path).map(Some)
    } else {
        Ok(None)
    }
}

#[cfg(test)]
mod tests;
