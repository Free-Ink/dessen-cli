//! The devices dsn knows, from `devices.toml` at the top of this repository
//! (carried in dsn), and the user's own, from the global settings'
//! `[[devices]]`. `dsn new` offers them to test an app on; `dsn report`
//! groups the ones dsn knows by the memory each gives an app.

use std::sync::LazyLock;

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};

use crate::testing::spec::lines::parse_size;

/// The file, as dsn carries it.
pub const FILE: &str = include_str!("../../devices.toml");

/// One device: what it is, its screen and what it gives an app.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Device {
    /// The name CrossPoint's build gives it (`x4pro`); a device of the
    /// user's own has none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    /// Who makes it: `Xteink`.
    pub brand: String,
    /// As its maker names it, without the brand: `X4 Pro`.
    pub name: String,
    /// `WIDTHxHEIGHT`, in portrait.
    pub screen: String,
    /// As Espressif writes it, `ESP32-S3`; a device of the user's own has
    /// none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub chip: String,
    pub buttons: bool,
    pub touch: bool,
    pub psram: bool,
}

impl Device {
    /// Its brand and name: `Xteink X4 Pro`.
    pub fn title(&self) -> String {
        format!("{} {}", self.brand, self.name)
    }

    /// As a list of devices shows it: `Xteink X3 (528x792)`, and `your own`
    /// for one of the user's.
    pub fn label(&self) -> String {
        if self.is_own() {
            format!("{} ({}, your own)", self.title(), self.screen)
        } else {
            format!("{} ({})", self.title(), self.screen)
        }
    }

    /// One of the user's own, from the global settings.
    pub fn is_own(&self) -> bool {
        self.id.is_empty()
    }

    /// How `dsn new --devices` names it: its id, or for one of the user's
    /// own its brand and name in lower case, joined by `_`: `acme_reader_6`.
    pub fn key(&self) -> String {
        if !self.is_own() {
            return self.id.clone();
        }
        let mut key = String::new();
        for character in self.title().chars() {
            if character.is_alphanumeric() {
                key.extend(character.to_lowercase());
            } else if !key.is_empty() && !key.ends_with('_') {
                key.push('_');
            }
        }
        key.trim_end_matches('_').to_string()
    }

    /// What it gives an app, for the manifest's `requires`.
    pub fn has(&self) -> crate::runtime::options::Board {
        crate::runtime::options::Board {
            touch: self.touch,
            buttons: self.buttons,
            psram: self.psram,
        }
    }
}

/// The devices dsn knows, in the file's order.
pub fn listed() -> &'static [Device] {
    static LISTED: LazyLock<Vec<Device>> =
        LazyLock::new(|| parse(FILE).unwrap_or_else(|problem| panic!("devices.toml: {problem:#}")));
    &LISTED
}

/// The device dsn knows by this id.
pub fn listed_by_id(id: &str) -> Option<&'static Device> {
    listed().iter().find(|device| device.id == id)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct List {
    devices: Vec<Device>,
}

/// A file of devices, as `devices.toml` is written, after checking each.
pub fn parse(text: &str) -> Result<Vec<Device>> {
    let list: List = toml::from_str(text).context("not a list of [[devices]]")?;
    check_listed(&list.devices)?;
    Ok(list.devices)
}

/// The devices dsn knows: each with an id and a chip, no id or title twice,
/// in order of brand, then name.
pub fn check_listed(devices: &[Device]) -> Result<()> {
    for (index, device) in devices.iter().enumerate() {
        check(device)?;
        let title = device.title();
        ensure!(
            is_id(&device.id),
            "{title}: its id is {:?}, not lower-case letters, digits and _",
            device.id
        );
        ensure!(!device.chip.is_empty(), "{title} has no chip");
        let earlier = &devices[..index];
        if earlier.iter().any(|other| other.id == device.id) {
            bail!("{title}: the id {} is taken", device.id);
        }
        if earlier.iter().any(|other| same_title(other, device)) {
            bail!("{title} is listed twice");
        }
        if let Some(before) = earlier.last()
            && order(before) > order(device)
        {
            bail!(
                "{title} comes before {}: in order of brand, then name",
                before.title()
            );
        }
    }
    Ok(())
}

/// The user's own devices: none with an id or a chip (those are for the
/// devices dsn knows), none named as another is.
pub fn check_own(devices: &[Device]) -> Result<()> {
    for (index, device) in devices.iter().enumerate() {
        check(device)?;
        let title = device.title();
        ensure!(
            device.id.is_empty() && device.chip.is_empty(),
            "{title}: a device of your own has no id or chip"
        );
        let key = device.key();
        if listed()
            .iter()
            .any(|other| same_title(other, device) || other.id == key)
        {
            bail!("{title} is one dsn knows: leave it out of your own");
        }
        if devices[..index]
            .iter()
            .any(|other| same_title(other, device) || other.key() == key)
        {
            bail!("{title} is among your own devices twice");
        }
    }
    Ok(())
}

/// What every device needs: a brand, a name, a screen in portrait, and keys
/// or touch to be used by.
fn check(device: &Device) -> Result<()> {
    ensure!(
        !device.brand.trim().is_empty() && !device.name.trim().is_empty(),
        "a device with no brand or no name: {:?}",
        device.title()
    );
    check_screen(&device.screen).with_context(|| device.title())?;
    ensure!(
        device.buttons || device.touch,
        "{}: neither buttons nor touch, nothing to use it by",
        device.title()
    );
    Ok(())
}

/// A screen as a device's is written: `WIDTHxHEIGHT`, in portrait.
pub fn check_screen(screen: &str) -> Result<()> {
    let Some((width, height)) =
        parse_size(screen).filter(|(width, height)| format!("{width}x{height}") == screen)
    else {
        bail!("{screen:?} is not a screen size: WIDTHxHEIGHT, such as 480x800");
    };
    ensure!(
        width <= height,
        "{screen} is in landscape: the width first, in portrait ({height}x{width})"
    );
    Ok(())
}

/// Whether two devices have the same brand and name, case aside.
pub fn same_title(one: &Device, other: &Device) -> bool {
    one.title().to_lowercase() == other.title().to_lowercase()
}

fn order(device: &Device) -> (String, String) {
    (device.brand.to_lowercase(), device.name.to_lowercase())
}

fn is_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
}

#[cfg(test)]
mod tests;
