//! What `dsn new`'s answers about the app's board decide: the manifest's
//! `requires`, the devices its screen tests are for, their golden sizes and
//! which of the template's walks stay.

use anyhow::{Result, bail};

use crate::devices::Device;
use crate::project::manifest::unmet;
use crate::testing::engine::options::GOLDEN_SIZE;
use crate::testing::spec::lines::parse_size;

/// The screen the template's walks with keys alone run at: the Xteink X3's
/// 792x528 panel, in portrait.
pub const KEYS_WALKS_SCREEN: &str = "528x792";

/// How a person drives the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Driven {
    KeysAndTouch,
    TouchOnly,
    KeysOnly,
}

impl Driven {
    /// In the order `dsn new` offers them, the default first.
    pub const ALL: [Driven; 3] = [Driven::KeysAndTouch, Driven::TouchOnly, Driven::KeysOnly];

    pub fn words(self) -> &'static str {
        match self {
            Driven::KeysAndTouch => "Keys and touch",
            Driven::TouchOnly => "Touch only",
            Driven::KeysOnly => "Keys only",
        }
    }

    /// What the manifest's `requires` names for it.
    fn requirement(self) -> Option<&'static str> {
        match self {
            Driven::KeysAndTouch => None,
            Driven::TouchOnly => Some("touch"),
            Driven::KeysOnly => Some("buttons"),
        }
    }

    /// How an app that requires these is driven.
    pub fn of(requires: &[String]) -> Driven {
        let names = |word: &str| requires.iter().any(|need| need == word);
        match (names("touch"), names("buttons")) {
            (true, false) => Driven::TouchOnly,
            (false, true) => Driven::KeysOnly,
            _ => Driven::KeysAndTouch,
        }
    }
}

/// The manifest's `requires` for these answers.
pub fn requires(driven: Driven, psram: bool) -> Vec<String> {
    driven
        .requirement()
        .into_iter()
        .chain(psram.then_some("psram"))
        .map(str::to_string)
        .collect()
}

/// The devices, of these, that can run an app that requires these.
pub fn devices_for(requires: &[String], devices: &[Device]) -> Vec<Device> {
    devices
        .iter()
        .filter(|device| can_run(requires, device))
        .cloned()
        .collect()
}

/// The devices `--devices` names, by id (`Device::key`), among `known`:
/// each one known and able to run an app that requires these.
pub fn named_devices(ids: &[String], requires: &[String], known: &[Device]) -> Result<Vec<Device>> {
    let mut named: Vec<Device> = Vec::new();
    for id in ids.iter().map(|id| id.trim()) {
        let Some(device) = known.iter().find(|device| device.key() == id) else {
            let keys: Vec<String> = known.iter().map(Device::key).collect();
            bail!("{id:?} is not a device dsn knows: {}", keys.join(", "));
        };
        if !can_run(requires, device) {
            let able: Vec<String> = devices_for(requires, known)
                .iter()
                .map(Device::key)
                .collect();
            bail!(
                "the {} ({id}) cannot run an app that requires {}: {}",
                device.title(),
                requires.join(", "),
                if able.is_empty() {
                    "no device dsn knows can".to_string()
                } else {
                    format!("these can: {}", able.join(", "))
                }
            );
        }
        if !named.contains(device) {
            named.push(device.clone());
        }
    }
    Ok(named)
}

/// Whether the device has what the app requires.
pub fn can_run(requires: &[String], device: &Device) -> bool {
    unmet(requires, device.has()).is_empty()
}

/// The sizes `dsn.toml` keeps goldens at for these devices: 480x800 first
/// when one of them has it, then each other screen once, the smaller first.
pub fn golden_sizes(devices: &[Device]) -> Vec<String> {
    let mut others: Vec<&str> = Vec::new();
    for device in devices {
        let screen = device.screen.as_str();
        if screen != GOLDEN_SIZE && !others.contains(&screen) {
            others.push(screen);
        }
    }
    others.sort_by_key(|screen| parse_size(screen));
    let first = devices
        .iter()
        .any(|device| device.screen == GOLDEN_SIZE)
        .then_some(GOLDEN_SIZE);
    first
        .into_iter()
        .chain(others)
        .map(str::to_string)
        .collect()
}

/// Whether the template's walks with keys alone (at [`KEYS_WALKS_SCREEN`])
/// stay: a device with keys and no touch at that screen, the Xteink X3's,
/// is among the devices and can run the app.
pub fn keeps_keys_walks(requires: &[String], devices: &[Device]) -> bool {
    devices.iter().any(|device| {
        device.buttons
            && !device.touch
            && device.screen == KEYS_WALKS_SCREEN
            && can_run(requires, device)
    })
}

/// Whether the template's walks on a board with touch alone stay: the app
/// does not require keys, and a device with touch is among the devices.
pub fn keeps_touch_walks(requires: &[String], devices: &[Device]) -> bool {
    !requires.iter().any(|need| need == "buttons") && devices.iter().any(|device| device.touch)
}
