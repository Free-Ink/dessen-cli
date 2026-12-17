//! The app `dsn` works on: the Cargo package around the current folder, and
//! where its manifest, tests and builds live.

pub mod check;
pub mod manifest;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

/// The targets a dessen app is built for: RV32IM, which every VM runs
/// (a device's default, dessen's `DVM_RVC=0`), and RV32IMC, whose compressed
/// instructions make the code about a quarter smaller but which only a VM
/// built with `DVM_RVC=1` runs.
pub const TARGETS: [&str; 2] = ["riscv32im-unknown-none-elf", "riscv32imc-unknown-none-elf"];

/// The target an app is built for unless its `.cargo/config.toml` names one.
pub const TARGET: &str = TARGETS[0];

pub struct Project {
    /// The folder with the app's Cargo.toml.
    pub root: PathBuf,
    pub package: String,
    /// The binary the image is cut from, and the app's folder name on the card.
    pub binary: String,
    /// The app's Cargo.toml, parsed.
    pub cargo: toml::Table,
    /// The menu entry (`app.json`, unless `[package.metadata.dessen] manifest`
    /// names another file).
    pub manifest: PathBuf,
    /// The folder of the screen tests: `tests/`, unless
    /// `[package.metadata.dessen] tests` names another. Each scenario file's
    /// goldens are beside it, in `golden/<app>/`.
    pub tests: PathBuf,
    /// What the app is built for: `[build] target` in the nearest
    /// `.cargo/config.toml`, else [`TARGET`].
    pub target: String,
}

impl Project {
    /// The app whose Cargo.toml is in `start` or the nearest folder above it.
    pub fn find(start: &Path) -> Result<Project> {
        let start = std::path::absolute(start)?;
        for folder in start.ancestors() {
            let path = folder.join("Cargo.toml");
            if !path.is_file() {
                continue;
            }
            let text = std::fs::read_to_string(&path)
                .with_context(|| format!("cannot read {}", path.display()))?;
            let cargo: toml::Table = toml::from_str(&text)
                .with_context(|| format!("{} is not valid TOML", path.display()))?;
            if cargo.contains_key("package") {
                return Project::from_cargo(folder.to_path_buf(), cargo);
            }
        }
        bail!(
            "no app here: {} has no Cargo.toml with a [package] in it or above it \
             (dsn new NAME makes one)",
            start.display()
        )
    }

    fn from_cargo(root: PathBuf, cargo: toml::Table) -> Result<Project> {
        let package = cargo
            .get("package")
            .and_then(|package| package.get("name"))
            .and_then(toml::Value::as_str)
            .context("Cargo.toml's [package] has no name")?
            .to_string();
        let binaries: Vec<&str> = cargo
            .get("bin")
            .and_then(toml::Value::as_array)
            .map_or_else(Vec::new, |entries| {
                entries
                    .iter()
                    .filter_map(|entry| entry.get("name").and_then(toml::Value::as_str))
                    .collect()
            });
        let binary = match binaries.as_slice() {
            [] => package.clone(),
            [only] => (*only).to_string(),
            several if several.contains(&package.as_str()) => package.clone(),
            several => bail!(
                "Cargo.toml has {} binaries and none is named {package}: which is the app?",
                several.len()
            ),
        };
        let setting = |key: &str, default: &str| {
            let value = cargo
                .get("package")
                .and_then(|package| package.get("metadata"))
                .and_then(|metadata| metadata.get("dessen"))
                .and_then(|dessen| dessen.get(key))
                .and_then(toml::Value::as_str)
                .unwrap_or(default);
            root.join(value)
        };
        Ok(Project {
            manifest: setting("manifest", "app.json"),
            tests: setting("tests", "tests"),
            target: configured_target(&root).unwrap_or_else(|| TARGET.to_string()),
            root,
            package,
            binary,
            cargo,
        })
    }

    pub fn has_feature(&self, feature: &str) -> bool {
        self.cargo
            .get("features")
            .and_then(toml::Value::as_table)
            .is_some_and(|features| features.contains_key(feature))
    }

    /// Where `dsn` builds: `build/` beside Cargo.toml.
    pub fn build_dir(&self) -> PathBuf {
        self.root.join("build")
    }

    /// The image for the device.
    pub fn release_image(&self) -> PathBuf {
        self.build_dir().join(format!("{}.bin", self.binary))
    }

    /// The image the screen tests run: the `inspect` feature on, and room for it.
    pub fn test_image(&self) -> PathBuf {
        self.build_dir().join(format!("{}.test.bin", self.binary))
    }

    pub fn release_elf(&self) -> PathBuf {
        self.elf("release")
    }

    pub fn test_elf(&self) -> PathBuf {
        self.elf("test")
    }

    /// The release build with debug information, for `dsn report --by`.
    pub fn attribution_elf(&self) -> PathBuf {
        self.elf("attribution")
    }

    fn elf(&self, build: &str) -> PathBuf {
        self.build_dir()
            .join(build)
            .join(&self.target)
            .join("release")
            .join(&self.binary)
    }

    /// The folder to copy into `/plugins/` on the card.
    pub fn plugin_dir(&self) -> PathBuf {
        self.build_dir().join("plugin").join(&self.binary)
    }

    /// The app's scenario files, `tests/*.scenarios`, in name order.
    pub fn scenario_files(&self) -> Result<Vec<PathBuf>> {
        let folder = &self.tests;
        if !folder.is_dir() {
            return Ok(Vec::new());
        }
        let mut files: Vec<PathBuf> = std::fs::read_dir(folder)
            .with_context(|| format!("cannot list {}", folder.display()))?
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| {
                path.extension()
                    .is_some_and(|extension| extension == "scenarios")
            })
            .collect();
        files.sort();
        Ok(files)
    }

    /// `path` relative to the app's folder, for messages.
    pub fn show(&self, path: &Path) -> String {
        path.strip_prefix(&self.root)
            .unwrap_or(path)
            .display()
            .to_string()
    }
}

/// `[build] target` in the `.cargo/config.toml` nearest `root`, as cargo
/// reads it: the first folder up that has the file and sets it.
fn configured_target(root: &Path) -> Option<String> {
    root.ancestors()
        .map(|folder| folder.join(".cargo/config.toml"))
        .filter_map(|path| std::fs::read_to_string(path).ok())
        .find_map(|text| {
            let config: toml::Table = toml::from_str(&text).ok()?;
            let target = config.get("build")?.get("target")?.as_str()?;
            Some(target.to_string())
        })
}

#[cfg(test)]
mod tests;
