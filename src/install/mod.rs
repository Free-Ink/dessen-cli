//! `dsn install`: the app onto the reader's card while it is mounted on
//! this computer: the reader's USB Drive (boards with USB mass storage: the
//! X4 Pro, X4C, EEGO A4, Paper Mono, Metalio), or the card itself in a card
//! reader, for any board. A CrossPoint card is told by its `.crosspoint`
//! folder.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};

/// The CrossPoint cards mounted on this computer.
pub fn mounted_cards() -> Vec<PathBuf> {
    mount_points()
        .into_iter()
        .filter(|volume| is_card(volume))
        .collect()
}

/// Whether `folder` is the top of a CrossPoint card.
pub fn is_card(folder: &Path) -> bool {
    folder.join(".crosspoint").is_dir()
}

/// Where removable volumes appear: every folder in each place this system
/// mounts them.
fn mount_points() -> Vec<PathBuf> {
    let mut places: Vec<PathBuf> = Vec::new();
    if cfg!(target_os = "macos") {
        places.push(PathBuf::from("/Volumes"));
    } else if cfg!(windows) {
        return (b'D'..=b'Z')
            .map(|letter| PathBuf::from(format!("{}:\\", char::from(letter))))
            .filter(|drive| drive.is_dir())
            .collect();
    } else {
        if let Some(user) = std::env::var_os("USER") {
            places.push(Path::new("/media").join(&user));
            places.push(Path::new("/run/media").join(&user));
        }
        places.push(PathBuf::from("/media"));
        places.push(PathBuf::from("/mnt"));
    }
    let mut found = Vec::new();
    for place in places {
        let Ok(entries) = std::fs::read_dir(&place) else {
            continue;
        };
        let mut volumes: Vec<PathBuf> = entries
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| path.is_dir())
            .collect();
        volumes.sort();
        found.extend(volumes);
    }
    found
}

/// The card to install on: `named`, else the one CrossPoint card mounted.
pub fn pick_card(named: Option<&Path>) -> Result<PathBuf> {
    if let Some(card) = named {
        if !card.is_dir() {
            bail!("{} is not a mounted card (no such folder)", card.display());
        }
        if !is_card(card) {
            println!(
                "note: {} has no .crosspoint folder: a card CrossPoint has not used yet",
                card.display()
            );
        }
        return Ok(card.to_path_buf());
    }
    match mounted_cards().as_slice() {
        [] => bail!(
            "no CrossPoint card is mounted: on the reader pick USB Drive (X4 Pro, X4C, EEGO A4, \
             Paper Mono, Metalio), or put its card in this computer; or name it with --to PATH"
        ),
        [one] => Ok(one.clone()),
        several => bail!(
            "{} CrossPoint cards are mounted: name one with --to ({})",
            several.len(),
            several
                .iter()
                .map(|card| card.display().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// The built apps in `folder`, each as its folder and its name on the card
/// (the folder's): `folder` itself when it holds an `app.bin`, else each of
/// its folders that does (a card's `plugins/`, or a folder of apps sent).
pub fn built_apps(folder: &Path) -> Result<Vec<(PathBuf, String)>> {
    let app = |folder: &Path| -> Option<(PathBuf, String)> {
        let name = folder.file_name()?.to_str()?.to_string();
        folder
            .join("app.bin")
            .is_file()
            .then(|| (folder.to_path_buf(), name))
    };
    let folder =
        std::fs::canonicalize(folder).with_context(|| format!("no folder {}", folder.display()))?;
    if let Some(one) = app(&folder) {
        return Ok(vec![one]);
    }
    let mut apps: Vec<_> = std::fs::read_dir(&folder)
        .with_context(|| format!("cannot list {}", folder.display()))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter_map(|path| app(&path))
        .collect();
    apps.sort();
    if apps.is_empty() {
        bail!(
            "{} holds no built app: an app.bin and its manifest.json, or folders of them",
            folder.display()
        );
    }
    Ok(apps)
}

/// Copies the app's card folder into `plugins/<binary>/`, over the files
/// an earlier install left: nothing there is deleted, as the app may keep
/// its saved settings and caches beside its image.
pub fn install(plugin: &Path, card: &Path, binary: &str) -> Result<PathBuf> {
    let destination = card.join("plugins").join(binary);
    copy_folder(plugin, &destination)?;
    Ok(destination)
}

fn copy_folder(from: &Path, to: &Path) -> Result<()> {
    std::fs::create_dir_all(to).with_context(|| format!("cannot make {}", to.display()))?;
    let mut entries: Vec<_> = std::fs::read_dir(from)
        .with_context(|| format!("cannot list {}", from.display()))?
        .collect::<Result<_, _>>()?;
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for entry in entries {
        let source = entry.path();
        let target = to.join(entry.file_name());
        if source.is_dir() {
            copy_folder(&source, &target)?;
        } else {
            let bytes = std::fs::read(&source)
                .with_context(|| format!("cannot read {}", source.display()))?;
            let file = std::fs::File::create(&target)
                .with_context(|| format!("cannot write {}", target.display()))?;
            std::io::Write::write_all(&mut &file, &bytes)
                .and_then(|()| file.sync_all())
                .with_context(|| format!("cannot write {}", target.display()))?;
        }
    }
    Ok(())
}

/// Ejects the card, so it can be unplugged: `diskutil eject` on macOS;
/// on Linux `udisksctl unmount` and `power-off` (as the file manager does),
/// else `umount`. Only a folder that is a mount point is ejected, never the
/// disk a folder merely sits on.
pub fn eject(card: &Path) -> Result<()> {
    if cfg!(target_os = "macos") {
        return run_eject(Command::new("diskutil").arg("eject").arg(card), card);
    }
    if cfg!(target_os = "linux") {
        return eject_linux(card);
    }
    println!("eject {} before unplugging it", card.display());
    Ok(())
}

fn eject_linux(card: &Path) -> Result<()> {
    let found = |column: &str| {
        Command::new("findmnt")
            .args(["--noheadings", "--output", column, "--target"])
            .arg(card)
            .output()
            .ok()
            .filter(|output| output.status.success())
            .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
    };
    let Some(target) = found("TARGET") else {
        println!(
            "eject {} before unplugging it (findmnt cannot say where it is mounted)",
            card.display()
        );
        return Ok(());
    };
    if !is_mount_point(card, Path::new(&target)) {
        bail!(
            "{} is not a mounted card (it is a folder on {target}): nothing to eject",
            card.display()
        );
    }
    let device = found("SOURCE").unwrap_or_default();
    if device.starts_with("/dev/") && crate::tools::on_path("udisksctl").is_some() {
        run_eject(
            Command::new("udisksctl").args(["unmount", "--block-device", &device]),
            card,
        )?;
        // Powering the drive off is the file manager's "safely remove"; a card
        // reader that cannot be is still unmounted, which is what matters.
        let _ = Command::new("udisksctl")
            .args(["power-off", "--block-device", &device])
            .output();
        return Ok(());
    }
    run_eject(Command::new("umount").arg(card), card)
}

/// Whether `card` is the mount point `target` itself.
pub fn is_mount_point(card: &Path, target: &Path) -> bool {
    let canonical =
        |path: &Path| std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    canonical(card) == canonical(target)
}

fn run_eject(command: &mut Command, card: &Path) -> Result<()> {
    let program = command.get_program().to_string_lossy().to_string();
    let output = command
        .output()
        .with_context(|| format!("cannot run {program}"))?;
    if !output.status.success() {
        bail!(
            "cannot eject {}: {} (eject it in the file manager)",
            card.display(),
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests;
