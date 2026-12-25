//! Where dsn's settings are kept, and how the two files add up.
//!
//! - **The app's own**: `dsn.toml` or `.dsn.toml` in the app's root (the
//!   folder with its Cargo.toml), whichever the developer prefers; both at
//!   once is refused. Its paths are relative to that folder, so the file can
//!   be committed and each app keeps its own firmware and card to test on.
//! - **The global one**: `$DSN_CONFIG`, else `$XDG_CONFIG_HOME/dsn/config.toml`,
//!   else `~/.config/dsn/config.toml`, with absolute paths.
//!
//! A key the app's file sets wins; anything it leaves out comes from the
//! global file, key by key (each board's firmware on its own).

use std::path::{Component, Path, PathBuf};

use anyhow::{Context, Result, bail};

use crate::project::Project;
use crate::settings::{KEYS, SCHEMA, Settings};

/// How a TOML file names its JSON Schema for an editor (taplo, Even Better
/// TOML): its first line, `#:schema URL`.
pub const SCHEMA_DIRECTIVE: &str = "#:schema ";

/// The names an app's settings file may have, the first one made when
/// neither is there yet.
pub const PROJECT_NAMES: [&str; 2] = ["dsn.toml", ".dsn.toml"];

/// The global file: `$DSN_CONFIG`, else `$XDG_CONFIG_HOME/dsn/config.toml`,
/// else `~/.config/dsn/config.toml`.
pub fn global_path() -> Result<PathBuf> {
    if let Some(path) = std::env::var_os("DSN_CONFIG") {
        return Ok(PathBuf::from(path));
    }
    let base = match std::env::var_os("XDG_CONFIG_HOME") {
        Some(folder) if !folder.is_empty() => PathBuf::from(folder),
        _ => std::env::home_dir()
            .context("no home folder to keep dsn's settings in (set DSN_CONFIG)")?
            .join(".config"),
    };
    Ok(base.join("dsn").join("config.toml"))
}

/// Where dsn keeps what it makes outside an app: `$DSN_CACHE`, else `dsn/`
/// in the system's cache folder (`$XDG_CACHE_HOME`, `~/Library/Caches` on
/// macOS, `~/.cache`).
pub fn cache_folder() -> Result<PathBuf> {
    if let Some(folder) = std::env::var_os("DSN_CACHE") {
        return Ok(PathBuf::from(folder));
    }
    let base = match std::env::var_os("XDG_CACHE_HOME") {
        Some(folder) if !folder.is_empty() => PathBuf::from(folder),
        _ => {
            let home = std::env::home_dir()
                .context("no home folder to keep dsn's files in (set DSN_CACHE)")?;
            if cfg!(target_os = "macos") {
                home.join("Library/Caches")
            } else {
                home.join(".cache")
            }
        }
    };
    Ok(base.join("dsn"))
}

/// The app's settings file in `root`: the one there, else where one would
/// be made. Both names at once is a mistake to fix, not to guess about.
pub fn project_path(root: &Path) -> Result<PathBuf> {
    let present: Vec<PathBuf> = PROJECT_NAMES
        .iter()
        .map(|name| root.join(name))
        .filter(|path| path.is_file())
        .collect();
    match present.as_slice() {
        [] => Ok(root.join(PROJECT_NAMES[0])),
        [one] => Ok(one.clone()),
        _ => bail!(
            "{} has both {} and {}: keep one",
            root.display(),
            PROJECT_NAMES[0],
            PROJECT_NAMES[1]
        ),
    }
}

/// One settings file: where it is, what it says, and, for an app's file,
/// the folder its paths are relative to.
pub struct Layer {
    pub file: PathBuf,
    pub root: Option<PathBuf>,
    pub settings: Settings,
    /// The file's `#:schema` line, for an editor: kept when it is written
    /// (one naming [`SCHEMA`] is added to a file that has none).
    schema_line: Option<String>,
}

impl Layer {
    fn load(file: PathBuf, root: Option<PathBuf>) -> Result<Layer> {
        let text = if file.is_file() {
            std::fs::read_to_string(&file)
                .with_context(|| format!("cannot read {}", file.display()))?
        } else {
            String::new()
        };
        let mut settings: Settings = toml::from_str(&text).with_context(|| {
            format!(
                "{} is not dsn's settings (the keys are {KEYS})",
                file.display()
            )
        })?;
        if root.is_some() && !settings.devices.is_empty() {
            bail!(
                "{}: [[devices]] belong in the global settings (dsn config path --global)",
                file.display()
            );
        }
        crate::devices::check_own(&settings.devices)
            .with_context(|| format!("{}: [[devices]]", file.display()))?;
        if let Some(root) = &root {
            settings.map_paths(|path| {
                if path.is_relative() {
                    lexical(&root.join(path))
                } else {
                    path.to_path_buf()
                }
            });
        }
        let schema_line = text
            .lines()
            .next()
            .filter(|line| line.starts_with(SCHEMA_DIRECTIVE))
            .map(str::to_string);
        Ok(Layer {
            file,
            root,
            settings,
            schema_line,
        })
    }

    /// Writes the file; an app's file keeps its paths relative to the app.
    pub fn save(&self) -> Result<()> {
        let mut settings = self.settings.clone();
        let header = match &self.root {
            Some(root) => {
                settings.map_paths(|path| relative(path, root));
                "# dsn's settings for this app, before the global ones: paths are relative to\n\
                 # this folder. `dsn config` shows them, `dsn config set KEY VALUE` changes them.\n"
            }
            None => {
                "# dsn's settings: `dsn config` shows them, `dsn config set KEY VALUE` changes them.\n"
            }
        };
        if let Some(folder) = self.file.parent() {
            std::fs::create_dir_all(folder)
                .with_context(|| format!("cannot make {}", folder.display()))?;
        }
        // The file's own schema line, else this dsn's: an editor completes
        // and checks the keys.
        let schema = self
            .schema_line
            .clone()
            .unwrap_or_else(|| format!("{SCHEMA_DIRECTIVE}{SCHEMA}"));
        let schema = format!("{schema}\n");
        let text = format!("{schema}{header}{}", toml::to_string(&settings)?);
        std::fs::write(&self.file, text)
            .with_context(|| format!("cannot write {}", self.file.display()))
    }
}

/// The app's settings over the global ones.
pub struct Layers {
    pub project: Option<Layer>,
    pub global: Layer,
}

impl Layers {
    /// The settings for the app in or above `folder`; outside an app, the
    /// global ones alone.
    pub fn load(folder: &Path) -> Result<Layers> {
        let root = Project::find(folder).ok().map(|project| project.root);
        Layers::load_at(root.as_deref(), global_path()?)
    }

    /// The settings with the app's root and the global file named.
    pub fn load_at(root: Option<&Path>, global: PathBuf) -> Result<Layers> {
        let project = match root {
            Some(root) => {
                let root = lexical(&std::path::absolute(root)?);
                Some(Layer::load(project_path(&root)?, Some(root))?)
            }
            None => None,
        };
        Ok(Layers {
            project,
            global: Layer::load(global, None)?,
        })
    }

    /// Every key: the app's value where it has one, else the global one.
    pub fn merged(&self) -> Settings {
        let mut merged = self.global.settings.clone();
        if let Some(project) = &self.project {
            merged.overlay(&project.settings);
        }
        merged
    }

    /// The file `key`'s value comes from.
    pub fn source(&self, key: &str) -> &Path {
        match &self.project {
            Some(project) if project.settings.has(key) => &project.file,
            _ => &self.global.file,
        }
    }

    /// The file a change goes to: the app's, unless `global` or outside an app.
    pub fn target(&mut self, global: bool) -> &mut Layer {
        match &mut self.project {
            Some(project) if !global => project,
            _ => &mut self.global,
        }
    }
}

/// `path` with `.` dropped and each `..` taking back the part before it, as
/// written: no link is followed, so it means what the reader typed.
pub fn lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() && !out.has_root() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// `path` as seen from `base` (both absolute). A path that shares nothing
/// with `base` but the root, such as an app in /Applications, stays
/// absolute: `../../../..` up to the root says less than the path itself.
pub fn relative(path: &Path, base: &Path) -> PathBuf {
    let path_parts: Vec<Component> = path.components().collect();
    let base_parts: Vec<Component> = base.components().collect();
    let shared = path_parts
        .iter()
        .zip(&base_parts)
        .take_while(|(mine, theirs)| mine == theirs)
        .count();
    let shares_a_folder = path_parts[..shared]
        .iter()
        .any(|part| matches!(part, Component::Normal(_)));
    if !shares_a_folder {
        return path.to_path_buf();
    }
    let mut out = PathBuf::new();
    for _ in shared..base_parts.len() {
        out.push("..");
    }
    for part in &path_parts[shared..] {
        out.push(part.as_os_str());
    }
    if out.as_os_str().is_empty() {
        out.push(".");
    }
    out
}
