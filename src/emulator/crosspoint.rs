//! CrossPoint's settings on the card: plugins on, the app as the Home
//! screen, and eink-qemu's network saved so the app can join it.

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result};
use serde_json::{Map, Value};

use crate::emulator::Launch;
use crate::project::Project;

/// Where CrossPoint keeps the networks it has joined.
pub const WIFI_PATH: &str = "/.crosspoint/wifi.json";

/// eink-qemu's network (open, no password), as CrossPoint saves a network it
/// has joined, and the one it joined last: `wifi_connect` joins it with
/// nothing to set up. It replaces the card's own list on the run's copy: a
/// reader's saved passwords are tied to that reader and its networks are not
/// in the emulator.
#[must_use]
pub fn emulated_wifi() -> String {
    let network = "PICSimLabWifi";
    serde_json::json!({
        "lastConnectedSsid": network,
        "credentials": [{ "ssid": network, "password_obf": "", "password_len": 0 }],
    })
    .to_string()
}

/// `/.crosspoint/settings.json` with the app as the Home screen and plugins
/// on: the card's own settings, if it has some, with those two changed.
pub(super) fn stage_settings(
    project: &Project,
    launch: &Launch,
    program: &Path,
    staged: &Path,
) -> Result<()> {
    let settings_folder = staged.join(".crosspoint");
    std::fs::create_dir_all(&settings_folder)
        .with_context(|| format!("cannot make {}", settings_folder.display()))?;
    let path = settings_folder.join("settings.json");
    let _ = std::fs::remove_file(&path);
    let mut settings = match &launch.card {
        Some(card) => card_settings(program, card, &path),
        None => Map::new(),
    };
    settings.insert(
        "customHomeApp".to_string(),
        Value::String(format!("/plugins/{}/app.bin", project.binary)),
    );
    settings.insert("pluginsEnabled".to_string(), Value::from(1));
    let text = serde_json::to_string_pretty(&Value::Object(settings))?;
    std::fs::write(&path, text).with_context(|| format!("cannot write {}", path.display()))
}

/// The settings on a card, read with `eink-qemu sd get`; none if it has none.
pub(super) fn card_settings(emulator: &Path, card: &Path, into: &Path) -> Map<String, Value> {
    let fetched = Command::new(emulator)
        .args(["sd", "get"])
        .arg(card)
        .arg("/.crosspoint/settings.json")
        .arg(into)
        .output()
        .is_ok_and(|output| output.status.success());
    if !fetched {
        return Map::new();
    }
    std::fs::read_to_string(into)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|value| match value {
            Value::Object(entries) => Some(entries),
            _ => None,
        })
        .unwrap_or_default()
}
