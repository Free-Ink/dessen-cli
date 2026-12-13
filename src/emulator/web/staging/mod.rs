//! What the page is handed: the firmware's app image, and a card with the app
//! on it (and eink-qemu's network, with Wi-Fi on).

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use crate::emulator::Launch;
use crate::emulator::card::Card;
use crate::emulator::card::geometry::DEFAULT_SIZE_MIB;
use crate::emulator::crosspoint::{WIFI_PATH, emulated_wifi};
use crate::project::Project;

/// The largest card the page takes: it keeps the whole image in memory.
const PAGE_CARD_LIMIT: u64 = 2 << 30;

/// The page builds its own flash from an app image, as a CrossPoint release
/// `.bin` is: a `PlatformIO` build folder gives its `firmware.bin`.
pub fn firmware_file(firmware: &Path) -> Result<PathBuf> {
    let file = if firmware.is_dir() {
        firmware.join("firmware.bin")
    } else {
        firmware.to_path_buf()
    };
    if !file.is_file() {
        bail!(
            "no firmware at {}: give a CrossPoint build folder or its firmware.bin",
            file.display()
        );
    }
    Ok(file)
}

/// Writes `destination`: the launch's card (a copy) or a blank one, with the
/// card folder in `/plugins/<app>/` and, unless told not to, the app as the
/// Home screen.
pub fn write_card(
    project: &Project,
    plugin: &Path,
    launch: &Launch,
    destination: &Path,
) -> Result<()> {
    let mut card = match &launch.card {
        Some(source) => {
            let length = std::fs::metadata(source)
                .with_context(|| format!("cannot read {}", source.display()))?
                .len();
            if length > PAGE_CARD_LIMIT {
                println!(
                    "note: {} is {} MiB; the page takes cards up to 2 GiB",
                    source.display(),
                    length >> 20
                );
            }
            Card::from_image(source)
                .with_context(|| format!("{} is not a card dsn can use", source.display()))?
        }
        None => Card::blank(DEFAULT_SIZE_MIB)?,
    };
    let folder = format!("/plugins/{}", project.binary);
    for (file, name) in files_in(plugin)? {
        card.put(&file, &format!("{folder}/{name}"))
            .with_context(|| format!("cannot put {} on the card", file.display()))?;
    }
    if launch.open_app {
        card.set_home_app(&format!("{folder}/app.bin"))?;
    }
    if launch.wifi {
        card.put_bytes(emulated_wifi().into_bytes(), WIFI_PATH)?;
    }
    card.write_to(destination)
        .with_context(|| format!("cannot write {}", destination.display()))
}

/// The files of a card folder, with their paths under it (`/`-separated), in
/// name order.
pub(super) fn files_in(folder: &Path) -> Result<Vec<(PathBuf, String)>> {
    let mut found = Vec::new();
    let mut pending = vec![(folder.to_path_buf(), String::new())];
    while let Some((current, prefix)) = pending.pop() {
        let entries = std::fs::read_dir(&current)
            .with_context(|| format!("cannot list {}", current.display()))?;
        for entry in entries {
            let entry = entry?;
            let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
            if entry.file_type()?.is_dir() {
                pending.push((entry.path(), format!("{name}/")));
            } else {
                found.push((entry.path(), name));
            }
        }
    }
    found.sort_by(|first, second| first.1.cmp(&second.1));
    Ok(found)
}

#[cfg(test)]
mod tests;
