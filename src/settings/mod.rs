//! dsn's settings, kept between runs in `~/.config/dsn/config.toml`: where the
//! emulator and each board's firmware are.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};

use crate::emulator::Board;

#[derive(Serialize, Deserialize, Default, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    /// The eink-qemu command-line tool.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emulator: Option<PathBuf>,
    /// Each board's firmware: a build folder or a firmware `.bin`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub firmware: BTreeMap<String, PathBuf>,
    #[serde(default, skip_serializing_if = "RunSettings::is_empty")]
    pub run: RunSettings,
}

#[derive(Serialize, Deserialize, Default, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct RunSettings {
    /// The board `dsn run` starts when none is named.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub board: Option<String>,
    /// The SD card image `dsn run` starts from (a copy of it; the image is
    /// never changed). Without one, a blank card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card: Option<PathBuf>,
}

impl RunSettings {
    fn is_empty(&self) -> bool {
        self.board.is_none() && self.card.is_none()
    }
}

/// The keys `dsn config set` takes.
pub const KEYS: &str = "emulator, firmware.<board>, run.board, run.card \
                        (boards: x3, x4, x4pro, picco)";

/// Where the settings are: `$DSN_CONFIG`, else `$XDG_CONFIG_HOME/dsn/config.toml`,
/// else `~/.config/dsn/config.toml`.
pub fn path() -> Result<PathBuf> {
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

impl Settings {
    /// The saved settings, or none if there is no file yet.
    pub fn load() -> Result<Settings> {
        let file = path()?;
        if !file.exists() {
            return Ok(Settings::default());
        }
        let text = std::fs::read_to_string(&file)
            .with_context(|| format!("cannot read {}", file.display()))?;
        toml::from_str(&text).with_context(|| {
            format!(
                "{} is not dsn's settings (the keys are {KEYS})",
                file.display()
            )
        })
    }

    pub fn save(&self) -> Result<PathBuf> {
        let file = path()?;
        if let Some(folder) = file.parent() {
            std::fs::create_dir_all(folder)
                .with_context(|| format!("cannot make {}", folder.display()))?;
        }
        let text = format!(
            "# dsn's settings: `dsn config` shows them, `dsn config set KEY VALUE` changes them.\n{}",
            toml::to_string(self)?
        );
        std::fs::write(&file, text).with_context(|| format!("cannot write {}", file.display()))?;
        Ok(file)
    }

    /// Every key that has a value, as `dsn config set` names them.
    pub fn entries(&self) -> Vec<(String, String)> {
        let show = |path: &Path| path.display().to_string();
        let mut entries = Vec::new();
        if let Some(emulator) = &self.emulator {
            entries.push(("emulator".to_string(), show(emulator)));
        }
        for (board, firmware) in &self.firmware {
            entries.push((format!("firmware.{board}"), show(firmware)));
        }
        if let Some(board) = &self.run.board {
            entries.push(("run.board".to_string(), board.clone()));
        }
        if let Some(card) = &self.run.card {
            entries.push(("run.card".to_string(), show(card)));
        }
        entries
    }

    /// Sets a key; a path is kept absolute, so it means the same from any folder.
    pub fn set(&mut self, key: &str, value: &str) -> Result<()> {
        let as_path = || -> Result<PathBuf> {
            let path = std::path::absolute(value)?;
            if !path.exists() {
                bail!("{} does not exist", path.display());
            }
            Ok(path)
        };
        match key {
            "emulator" => self.emulator = Some(as_path()?),
            "run.card" => self.run.card = Some(as_path()?),
            "run.board" => self.run.board = Some(board_name(value)?),
            _ => match key.strip_prefix("firmware.") {
                Some(board) => {
                    let board = board_name(board)?;
                    self.firmware.insert(board, as_path()?);
                }
                None => bail!("dsn has no setting {key}: the keys are {KEYS}"),
            },
        }
        Ok(())
    }

    pub fn unset(&mut self, key: &str) -> Result<()> {
        let had = match key {
            "emulator" => self.emulator.take().is_some(),
            "run.card" => self.run.card.take().is_some(),
            "run.board" => self.run.board.take().is_some(),
            _ => match key.strip_prefix("firmware.") {
                Some(board) => self.firmware.remove(board).is_some(),
                None => bail!("dsn has no setting {key}: the keys are {KEYS}"),
            },
        };
        if !had {
            bail!("{key} is not set");
        }
        Ok(())
    }
}

/// A board's name as the settings keep it, after checking it is one.
fn board_name(name: &str) -> Result<String> {
    let board = Board::from_str(name, true)
        .map_err(|_| anyhow::anyhow!("{name} is not a board: {KEYS}"))?;
    Ok(board.name().to_string())
}

#[cfg(test)]
mod tests;
