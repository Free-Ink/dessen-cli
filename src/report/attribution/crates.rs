//! Which crate a source file belongs to: the packages `cargo metadata` names,
//! by the folder of their Cargo.toml, and the toolchain's own library.

use std::path::{Component, Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result};

use crate::project::{Project, TARGET};
use crate::tools;

/// The crates of the toolchain's library (`/rustc/<hash>/library/core/…`)
/// whose code is charged to the frame that inlined it.
pub const TRANSPARENT: [&str; 2] = ["core", "alloc"];

/// Where a source file came from: its crate, and its path inside the crate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub krate: String,
    pub path: String,
}

impl Source {
    /// Whether this crate's code is charged to the frame that inlined it.
    pub fn is_transparent(&self) -> bool {
        TRANSPARENT.contains(&self.krate.as_str())
    }

    /// The top folder of the crate's sources this file is in (`layout/`),
    /// or the file itself when it is at the top (`geometry.rs`); `src/` is
    /// left out.
    pub fn folder(&self) -> String {
        let inside = self.path.strip_prefix("src/").unwrap_or(&self.path);
        match inside.split_once('/') {
            Some((top, _)) => format!("{top}/"),
            None => inside.to_string(),
        }
    }
}

/// The folders of the packages an app is built from, by name.
#[derive(Default)]
pub struct Crates {
    roots: Vec<(PathBuf, String)>,
}

impl Crates {
    /// The packages `cargo metadata` lists for the app.
    pub fn of_project(project: &Project) -> Result<Crates> {
        let mut cargo = Command::new("cargo");
        cargo.current_dir(&project.root).args([
            "metadata",
            "--format-version",
            "1",
            "--filter-platform",
            TARGET,
        ]);
        for variable in ["CARGO", "RUSTC", "RUSTUP_TOOLCHAIN", "CARGO_TARGET_DIR"] {
            cargo.env_remove(variable);
        }
        let output = tools::output(&mut cargo).context("cargo metadata failed")?;
        Crates::from_metadata(&output)
    }

    /// The packages in `cargo metadata`'s JSON.
    pub fn from_metadata(json: &str) -> Result<Crates> {
        let metadata: serde_json::Value =
            serde_json::from_str(json).context("cargo metadata's answer is not JSON")?;
        let packages = metadata
            .get("packages")
            .and_then(serde_json::Value::as_array)
            .context("cargo metadata lists no packages")?;
        let mut roots = Vec::new();
        for package in packages {
            let name = package.get("name").and_then(serde_json::Value::as_str);
            let manifest = package
                .get("manifest_path")
                .and_then(serde_json::Value::as_str);
            if let (Some(name), Some(manifest)) = (name, manifest)
                && let Some(folder) = Path::new(manifest).parent()
            {
                roots.push((folder.to_path_buf(), name.to_string()));
                if let Ok(real) = folder.canonicalize()
                    && real != folder
                {
                    roots.push((real, name.to_string()));
                }
            }
        }
        // The deepest folder first: a package inside another's folder wins.
        roots.sort_by_key(|(folder, _)| std::cmp::Reverse(folder.components().count()));
        Ok(Crates { roots })
    }

    /// The crate and path inside it of a source file, as DWARF names it.
    pub fn source(&self, file: &str) -> Source {
        let path = Path::new(file);
        for (root, name) in &self.roots {
            if let Ok(inside) = path.strip_prefix(root) {
                return Source {
                    krate: name.clone(),
                    path: normal(inside),
                };
            }
        }
        toolchain_source(file).unwrap_or_else(|| Source {
            krate: "(other)".to_string(),
            path: file.to_string(),
        })
    }
}

/// A file of the toolchain's library (`…/library/core/src/ptr/mod.rs`) or
/// of a crate in cargo's registry (`…/registry/src/<index>/name-1.2.3/…`).
fn toolchain_source(file: &str) -> Option<Source> {
    let (krate, path) = if let Some((_, rest)) = file.split_once("/library/") {
        rest.split_once('/')?
    } else {
        let (_, rest) = file.split_once("/registry/src/")?;
        let (_, rest) = rest.split_once('/')?;
        let (folder, path) = rest.split_once('/')?;
        let name = folder
            .rsplit_once('-')
            .filter(|(_, version)| version.starts_with(|first: char| first.is_ascii_digit()))
            .map_or(folder, |(name, _)| name);
        (name, path)
    };
    Some(Source {
        krate: krate.to_string(),
        path: path.to_string(),
    })
}

/// A path inside a crate with `.` and `..` worked out as far as they go.
fn normal(path: &Path) -> String {
    let mut parts: Vec<String> = Vec::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir if parts.last().is_some_and(|last| last != "..") => {
                parts.pop();
            }
            other => parts.push(other.as_os_str().to_string_lossy().into_owned()),
        }
    }
    parts.join("/")
}
