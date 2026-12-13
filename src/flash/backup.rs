//! Backups of a reader's whole flash, as esptool's `read_flash 0 ALL`
//! makes: the image, and beside it what it is (`<image>.toml`): the
//! reader's MAC, chip and flash size, the image's MD5, when it was taken.
//! `dsn device restore` writes one back onto the reader it came from.
//!
//! They are kept per reader, by MAC, in `$DSN_BACKUPS`, else
//! `$XDG_DATA_HOME/dsn/backups`, else `~/.local/share/dsn/backups`.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use md5::{Digest, Md5};
use serde::{Deserialize, Serialize};

use crate::clock;
use crate::flash::checks::{Inspection, megabytes};
use crate::flash::device::Reader;

/// What a backup is, kept beside its image.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct About {
    pub mac: String,
    pub chip: String,
    pub flash_bytes: u64,
    /// The image's MD5, as the reader computed it of its flash.
    pub md5: String,
    /// When, in UTC (`20261213-021500`).
    pub taken: String,
    /// What dsn took the reader for.
    pub reader: String,
}

#[derive(Debug, Clone)]
pub struct Backup {
    pub image: PathBuf,
    pub about: About,
}

/// Where backups are kept.
pub fn folder() -> Result<PathBuf> {
    if let Some(path) = std::env::var_os("DSN_BACKUPS") {
        return Ok(PathBuf::from(path));
    }
    let base = match std::env::var_os("XDG_DATA_HOME") {
        Some(folder) if !folder.is_empty() => PathBuf::from(folder),
        _ => std::env::home_dir()
            .context("no home folder to keep backups in (set DSN_BACKUPS)")?
            .join(".local")
            .join("share"),
    };
    Ok(base.join("dsn").join("backups"))
}

/// A reader's own folder of backups.
pub fn reader_folder(mac: &str) -> Result<PathBuf> {
    Ok(folder()?.join(mac.replace(':', "-").to_ascii_lowercase()))
}

/// The file that says what `image` is.
pub fn about_path(image: &Path) -> PathBuf {
    let mut name = image.as_os_str().to_owned();
    name.push(".toml");
    PathBuf::from(name)
}

/// The newest backup of the reader with `mac`, if dsn has one.
pub fn latest(mac: &str) -> Result<Option<Backup>> {
    let folder = reader_folder(mac)?;
    let Ok(entries) = std::fs::read_dir(&folder) else {
        return Ok(None);
    };
    let mut images: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|extension| extension == "bin"))
        .filter(|path| about_path(path).is_file())
        .collect();
    // Their names are the time they were taken.
    images.sort();
    match images.pop() {
        Some(image) => Ok(Some(Backup {
            about: read_about(&image)?,
            image,
        })),
        None => Ok(None),
    }
}

/// Reads the reader's whole flash into `to`, or into its folder under the
/// time, and checks the copy against the MD5 the reader computes itself.
pub fn take(reader: &mut Reader, inspection: &Inspection, to: Option<&Path>) -> Result<Backup> {
    let info = &inspection.info;
    let Some(mac) = &info.mac else {
        bail!("the reader gave no MAC, which a backup is kept under");
    };
    let size = u32::try_from(info.flash_bytes).context("the reader's flash is over 4 GB")?;
    let taken = clock::stamp();
    let image = match to {
        Some(path) => path.to_path_buf(),
        None => reader_folder(mac)?.join(format!("{taken}.bin")),
    };
    println!(
        "backup     the whole flash ({}) into {}",
        megabytes(info.flash_bytes),
        image.display()
    );
    let bytes = reader.read_all(0, size)?;
    let theirs = reader.md5(0, size)?;
    let ours: [u8; 16] = Md5::digest(&bytes).into();
    if ours != theirs {
        bail!("the copy is not what the reader holds (MD5 differs): nothing kept");
    }
    let about = About {
        mac: mac.clone(),
        chip: info.chip.clone(),
        flash_bytes: info.flash_bytes,
        md5: hex(&ours),
        taken,
        reader: crate::flash::profiles::guess(info, inspection.table.as_ref()),
    };
    if let Some(parent) = image.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("cannot make {}", parent.display()))?;
    }
    std::fs::write(&image, &bytes).with_context(|| format!("cannot write {}", image.display()))?;
    std::fs::write(about_path(&image), toml::to_string(&about)?)
        .with_context(|| format!("cannot write {}", about_path(&image).display()))?;
    println!("  checked    MD5 {} (the reader's own)", about.md5);
    Ok(Backup { image, about })
}

/// A backup's image, checked against the MD5 it was taken with.
pub fn load(image: &Path) -> Result<(Backup, Vec<u8>)> {
    let about = read_about(image)?;
    let bytes = std::fs::read(image).with_context(|| format!("cannot read {}", image.display()))?;
    if bytes.len() as u64 != about.flash_bytes {
        bail!(
            "{} is {} bytes, not the {} its backup says",
            image.display(),
            bytes.len(),
            about.flash_bytes
        );
    }
    if hex(&Md5::digest(&bytes).into()) != about.md5 {
        bail!(
            "{} is not the image it was (MD5 differs): it changed since the backup",
            image.display()
        );
    }
    Ok((
        Backup {
            image: image.to_path_buf(),
            about,
        },
        bytes,
    ))
}

fn read_about(image: &Path) -> Result<About> {
    let path = about_path(image);
    let text = std::fs::read_to_string(&path).with_context(|| {
        format!(
            "cannot read {}, which says what the backup is",
            path.display()
        )
    })?;
    toml::from_str(&text)
        .with_context(|| format!("{} is not a backup's description", path.display()))
}

/// `bytes` as lowercase hex.
pub fn hex(bytes: &[u8; 16]) -> String {
    let mut text = String::with_capacity(32);
    for byte in bytes {
        let _ = write!(text, "{byte:02x}");
    }
    text
}
