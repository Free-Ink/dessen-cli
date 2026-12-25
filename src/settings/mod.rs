//! dsn's settings, kept between runs: where the emulator, each board's
//! firmware and the card to start from are, the sizes the screen tests
//! keep goldens at, and the user's own devices for `dsn new`. An app's own file (`dsn.toml` or
//! `.dsn.toml`) comes before the global `~/.config/dsn/config.toml`, key by
//! key: `files` says where they are and how they add up.

pub mod files;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Result, bail};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};

use crate::devices::Device;
use crate::emulator::Board;
use crate::testing::engine::options::GOLDEN_SIZE;
use crate::testing::spec::lines::parse_size;

#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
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
    #[serde(default, skip_serializing_if = "InstallSettings::is_empty")]
    pub install: InstallSettings,
    #[serde(default, skip_serializing_if = "TestSettings::is_empty")]
    pub test: TestSettings,
    /// Devices of the user's own, which `dsn new` offers beside the ones
    /// dsn knows: in the global settings alone.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub devices: Vec<Device>,
}

/// The `[test]` table: what `dsn test` keeps of the screens it draws.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct TestSettings {
    /// The screen sizes with goldens (`["480x800", "552x768"]`); 480x800
    /// alone when unset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub goldens: Option<Vec<String>>,
}

impl TestSettings {
    fn is_empty(&self) -> bool {
        self.goldens.is_none()
    }

    /// The sizes with goldens, after checking each is a size and none comes
    /// twice: 480x800 alone when unset.
    pub fn golden_sizes(&self) -> Result<Vec<String>> {
        match &self.goldens {
            Some(sizes) => golden_sizes(sizes.iter().map(String::as_str)),
            None => Ok(vec![GOLDEN_SIZE.to_string()]),
        }
    }
}

#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct InstallSettings {
    /// The card's folder as mounted, for `dsn install` (its `--to`). It need
    /// not be mounted when it is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<PathBuf>,
    /// Make the app the reader's Home screen (`--home` / `--no-home`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub home: Option<bool>,
    /// Eject the card after (on when unset; `--eject` / `--no-eject`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eject: Option<bool>,
}

impl InstallSettings {
    fn is_empty(&self) -> bool {
        self.to.is_none() && self.home.is_none() && self.eject.is_none()
    }
}

#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct RunSettings {
    /// The board `dsn run` starts when none is named.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub board: Option<String>,
    /// The SD card image `dsn run` starts from (a copy of it; the image is
    /// never changed). Without one, a blank card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card: Option<PathBuf>,
    /// Wi-Fi in the emulator, with its network saved on the card (on when
    /// unset); `dsn run --wifi` / `--no-wifi` decide for one run.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wifi: Option<bool>,
}

impl RunSettings {
    fn is_empty(&self) -> bool {
        self.board.is_none() && self.card.is_none() && self.wifi.is_none()
    }
}

/// One key of dsn's settings: what `dsn config show` says of it when it is
/// not set, and what the JSON Schema says of it (`schemas/dsn.schema.json`,
/// whose descriptions are `what`, then `Unset: unset.`).
pub struct Key {
    /// As `dsn config set` names it.
    pub name: &'static str,
    /// What it is, in one line.
    pub what: &'static str,
    /// What dsn does when it is not set.
    pub unset: &'static str,
}

/// Every key, in the order `dsn config show` lists them.
pub const EVERY_KEY: [Key; 10] = [
    Key {
        name: "emulator",
        what: "The eink-qemu command-line tool dsn run starts",
        unset: "eink-qemu on the PATH, else the macOS app's",
    },
    Key {
        name: "firmware.<board>",
        what: "A board's CrossPoint build with dessen apps: a build folder or a firmware .bin",
        unset: "dsn run and dsn flash need --firmware",
    },
    Key {
        name: "run.board",
        what: "The board dsn run and dsn flash use when none is named",
        unset: "the only board with a firmware",
    },
    Key {
        name: "run.card",
        what: "The SD card image dsn run starts from (a copy of it)",
        unset: "a blank card",
    },
    Key {
        name: "run.wifi",
        what: "Wi-Fi in the emulator, with its network saved on the card",
        unset: "true",
    },
    Key {
        name: "install.to",
        what: "The card's folder as mounted, for dsn install",
        unset: "the one CrossPoint card mounted",
    },
    Key {
        name: "install.home",
        what: "Whether dsn install makes the app the reader's Home screen",
        unset: "false",
    },
    Key {
        name: "install.eject",
        what: "Whether dsn install ejects the card after",
        unset: "true",
    },
    Key {
        name: "test.goldens",
        what: "The screen sizes dsn test keeps goldens at",
        unset: "480x800 alone",
    },
    Key {
        name: "devices",
        what: "Devices of your own that dsn new offers to test an app on, beside the ones dsn knows (global settings alone)",
        unset: "the devices dsn knows alone",
    },
];

/// The settings' JSON Schema, `schemas/dsn.schema.json` in this repository:
/// an app's `dsn.toml` names it on its first line, as `#:schema URL`.
pub const SCHEMA: &str =
    "https://raw.githubusercontent.com/Free-Ink/dessen-cli/main/schemas/dsn.schema.json";

/// The keys `dsn config set` takes.
pub const KEYS: &str = "emulator, firmware.<board>, run.board, run.card, run.wifi, \
                        install.to, install.home, install.eject, test.goldens \
                        (boards: x3, x4, x4pro, picco, eego_a4, sticky)";

impl Settings {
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
        if let Some(wifi) = self.run.wifi {
            entries.push(("run.wifi".to_string(), wifi.to_string()));
        }
        if let Some(to) = &self.install.to {
            entries.push(("install.to".to_string(), show(to)));
        }
        if let Some(home) = self.install.home {
            entries.push(("install.home".to_string(), home.to_string()));
        }
        if let Some(eject) = self.install.eject {
            entries.push(("install.eject".to_string(), eject.to_string()));
        }
        if let Some(goldens) = &self.test.goldens {
            entries.push(("test.goldens".to_string(), goldens.join(",")));
        }
        for device in &self.devices {
            entries.push(("devices".to_string(), described(device)));
        }
        entries
    }

    /// One comment line for each key these leave unset: its name, what it
    /// is and what dsn does without it. Each board's firmware is one line, for
    /// the boards with none.
    pub fn unset_lines(&self) -> Vec<String> {
        let width = EVERY_KEY
            .iter()
            .map(|key| key.name.len())
            .max()
            .unwrap_or(0);
        let mut lines = Vec::new();
        for key in &EVERY_KEY {
            let mut what = key.what.to_string();
            if key.name == "firmware.<board>" {
                let without: Vec<&str> = Board::value_variants()
                    .iter()
                    .map(|board| board.name())
                    .filter(|board| !self.firmware.contains_key(*board))
                    .collect();
                if without.is_empty() {
                    continue;
                }
                if !self.firmware.is_empty() {
                    what = format!("{what} (none for {})", without.join(", "));
                }
            } else if self.has(key.name) {
                continue;
            }
            lines.push(format!(
                "# {:<width$}  {what}; unset: {}",
                key.name, key.unset
            ));
        }
        lines
    }

    /// Whether `key` (as `dsn config set` names it) has a value here.
    pub fn has(&self, key: &str) -> bool {
        self.entries().iter().any(|(set, _)| set == key)
    }

    /// Every key `over` sets replaces this one's; each board's firmware is a
    /// key of its own.
    pub fn overlay(&mut self, over: &Settings) {
        if over.emulator.is_some() {
            self.emulator.clone_from(&over.emulator);
        }
        for (board, firmware) in &over.firmware {
            self.firmware.insert(board.clone(), firmware.clone());
        }
        if over.run.board.is_some() {
            self.run.board.clone_from(&over.run.board);
        }
        if over.run.card.is_some() {
            self.run.card.clone_from(&over.run.card);
        }
        if over.run.wifi.is_some() {
            self.run.wifi = over.run.wifi;
        }
        if over.install.to.is_some() {
            self.install.to.clone_from(&over.install.to);
        }
        if over.install.home.is_some() {
            self.install.home = over.install.home;
        }
        if over.install.eject.is_some() {
            self.install.eject = over.install.eject;
        }
        if over.test.goldens.is_some() {
            self.test.goldens.clone_from(&over.test.goldens);
        }
        if !over.devices.is_empty() {
            self.devices.clone_from(&over.devices);
        }
    }

    /// Every path, changed by `change`: how a file's relative paths are
    /// read and written.
    pub fn map_paths(&mut self, change: impl Fn(&Path) -> PathBuf) {
        if let Some(emulator) = &mut self.emulator {
            *emulator = change(emulator);
        }
        for firmware in self.firmware.values_mut() {
            *firmware = change(firmware);
        }
        if let Some(card) = &mut self.run.card {
            *card = change(card);
        }
        if let Some(to) = &mut self.install.to {
            *to = change(to);
        }
    }

    /// Sets a key. A path is taken from the current folder and held
    /// absolute; an app's file writes it relative to the app.
    pub fn set(&mut self, key: &str, value: &str) -> Result<()> {
        let as_path = || existing(Path::new(value));
        match key {
            "emulator" => self.emulator = Some(as_path()?),
            "run.card" => self.run.card = Some(as_path()?),
            "run.board" => self.run.board = Some(board_name(value)?),
            "run.wifi" => self.run.wifi = Some(switch(value)?),
            "install.to" => {
                self.install.to = Some(files::lexical(&std::path::absolute(value)?));
            }
            "install.home" => self.install.home = Some(switch(value)?),
            "install.eject" => self.install.eject = Some(switch(value)?),
            "test.goldens" => self.test.goldens = Some(golden_sizes(value.split(','))?),
            "devices" => bail!("{DEVICES_BY_HAND}"),
            _ => match key.strip_prefix("firmware.") {
                Some(board) => self.set_firmware(board, Path::new(value))?,
                None => bail!("dsn has no setting {key}: the keys are {KEYS}"),
            },
        }
        Ok(())
    }

    /// A board's firmware, held like every path here: what
    /// `dsn config set firmware.<board>` and `dsn run --save` write.
    pub fn set_firmware(&mut self, board: &str, firmware: &Path) -> Result<()> {
        let board = board_name(board)?;
        self.firmware.insert(board, existing(firmware)?);
        Ok(())
    }

    pub fn unset(&mut self, key: &str) -> Result<()> {
        let had = match key {
            "emulator" => self.emulator.take().is_some(),
            "run.card" => self.run.card.take().is_some(),
            "run.board" => self.run.board.take().is_some(),
            "run.wifi" => self.run.wifi.take().is_some(),
            "install.to" => self.install.to.take().is_some(),
            "install.home" => self.install.home.take().is_some(),
            "install.eject" => self.install.eject.take().is_some(),
            "test.goldens" => self.test.goldens.take().is_some(),
            "devices" => bail!("{DEVICES_BY_HAND}"),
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

/// Why `dsn config` changes no device.
const DEVICES_BY_HAND: &str = "dsn config does not change devices: dsn new adds one (its \
                               \"Not listed\"), and the global file is where to change or \
                               remove one (dsn config path --global)";

/// A device of the user's own, as `dsn config show` lists it:
/// `acme_reader_6: Acme Reader 6, 600x960, touch, PSRAM`.
fn described(device: &Device) -> String {
    let has = [
        (device.buttons, "buttons"),
        (device.touch, "touch"),
        (device.psram, "PSRAM"),
    ];
    let mut words = vec![device.title(), device.screen.clone()];
    words.extend(
        has.iter()
            .filter(|(present, _)| *present)
            .map(|(_, word)| (*word).to_string()),
    );
    format!("{}: {}", device.key(), words.join(", "))
}

/// `path` from the current folder, absolute, after checking it is there.
fn existing(path: &Path) -> Result<PathBuf> {
    let path = files::lexical(&std::path::absolute(path)?);
    if !path.exists() {
        bail!("{} does not exist", path.display());
    }
    Ok(path)
}

/// An on/off value: true or false, on or off, yes or no.
fn switch(value: &str) -> Result<bool> {
    match value.to_ascii_lowercase().as_str() {
        "true" | "on" | "yes" => Ok(true),
        "false" | "off" | "no" => Ok(false),
        _ => bail!("{value} is not on or off: true or false"),
    }
}

/// Screen sizes with goldens, as `WIDTHxHEIGHT`: at least one, each a size,
/// none twice.
fn golden_sizes<'a>(sizes: impl Iterator<Item = &'a str>) -> Result<Vec<String>> {
    let mut kept: Vec<String> = Vec::new();
    for size in sizes.map(str::trim) {
        if parse_size(size).is_none() {
            bail!("{size:?} is not a screen size: WIDTHxHEIGHT, such as 480x800");
        }
        if kept.iter().any(|seen| seen == size) {
            bail!("{size} is named twice among the golden sizes");
        }
        kept.push(size.to_string());
    }
    if kept.is_empty() {
        bail!("no golden sizes: name one at least, such as 480x800");
    }
    Ok(kept)
}

/// A board's name as the settings keep it, after checking it is one.
fn board_name(name: &str) -> Result<String> {
    let board = Board::from_str(name, true)
        .map_err(|_| anyhow::anyhow!("{name} is not a board: {KEYS}"))?;
    Ok(board.name().to_string())
}

#[cfg(test)]
mod tests;
