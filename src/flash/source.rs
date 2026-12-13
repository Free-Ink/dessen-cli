//! The firmware to write, from what the developer has: a CrossPoint build
//! folder (bootloader.bin, partitions.bin, firmware.bin), a whole-flash
//! image (firmware.factory.bin, written at 0x0), or an app image alone
//! (firmware.bin, as a release hands it out).

use std::path::Path;

use anyhow::{Context, Result, bail};

use crate::flash::image::MAGIC;
use crate::flash::partitions::{TABLE_OFFSET, TABLE_SIZE, Table};

/// An app image, and the bootloader and partition table it was built with
/// when the source has them.
pub struct Firmware {
    pub app: Vec<u8>,
    pub boot: Option<Boot>,
}

pub struct Boot {
    pub bootloader: Vec<u8>,
    pub table_bytes: Vec<u8>,
    pub table: Table,
}

/// Reads the firmware at `path`: a build folder or a `.bin`.
pub fn read(path: &Path) -> Result<Firmware> {
    if path.is_dir() {
        return from_folder(path);
    }
    let bytes = std::fs::read(path).with_context(|| format!("cannot read {}", path.display()))?;
    from_file(bytes).with_context(|| format!("{} is not a firmware dsn can write", path.display()))
}

fn from_folder(folder: &Path) -> Result<Firmware> {
    let read = |name: &str| {
        let file = folder.join(name);
        std::fs::read(&file).with_context(|| format!("cannot read {}", file.display()))
    };
    let app = read("firmware.bin").with_context(|| {
        format!(
            "{} is not a CrossPoint build folder (no firmware.bin)",
            folder.display()
        )
    })?;
    let has = |name: &str| folder.join(name).is_file();
    let boot = match (has("bootloader.bin"), has("partitions.bin")) {
        (true, true) => {
            let table_bytes = read("partitions.bin")?;
            let table = Table::parse(&table_bytes).context("partitions.bin")?;
            Some(Boot {
                bootloader: read("bootloader.bin")?,
                table_bytes,
                table,
            })
        }
        (false, false) => None,
        _ => bail!(
            "{} has one of bootloader.bin and partitions.bin without the other",
            folder.display()
        ),
    };
    Ok(Firmware { app, boot })
}

/// A `.bin`: a whole-flash image when it holds a bootloader at 0x0 and a
/// partition table at 0x8000, else an app image.
pub fn from_file(bytes: Vec<u8>) -> Result<Firmware> {
    let table_at = TABLE_OFFSET as usize;
    let whole = bytes.len() > table_at + TABLE_SIZE
        && bytes[0] == MAGIC
        && bytes[table_at..table_at + 2] == [0xAA, 0x50];
    if whole {
        let table_bytes = bytes[table_at..table_at + TABLE_SIZE].to_vec();
        let table = Table::parse(&table_bytes)?;
        let slot = table.app_slot()?.offset as usize;
        if bytes.len() <= slot {
            bail!("the image ends before its app slot at {slot:#x}");
        }
        let mut bootloader = bytes[..table_at].to_vec();
        while bootloader.last() == Some(&0xFF) {
            bootloader.pop();
        }
        return Ok(Firmware {
            app: bytes[slot..].to_vec(),
            boot: Some(Boot {
                bootloader,
                table_bytes,
                table,
            }),
        });
    }
    if bytes.first() == Some(&0xFF) {
        bail!(
            "it starts with blank flash: a whole-flash image without a bootloader at 0x0 \
             (a build for a reader that keeps its maker's boot area, such as the Picco)"
        );
    }
    Ok(Firmware {
        app: bytes,
        boot: None,
    })
}
