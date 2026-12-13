//! `dsn flash`: a firmware onto a reader over USB, through espflash's
//! library, so nothing else needs installing; and `dsn device`, what a
//! reader is, its backups and their restore.
//!
//! What may be written depends on the reader ([`profiles`]). On most, only
//! the app by default, into the slot the reader's own partition table
//! names, with the boot data set to start it; `--full` writes the build's
//! bootloader and partition table too, as `pio run -t upload` does. On a
//! reader that keeps its maker's boot area (the BOOX Picco) only the app
//! slot is ever written, above a hard floor. The plan is made and checked
//! before the reader is touched, and checked again here on its way out.

pub mod backup;
pub mod checks;
pub mod device;
pub mod image;
pub mod partitions;
pub mod profiles;
pub mod rehearsal;
pub mod source;

use anyhow::{Result, bail};

use crate::flash::checks::slot;
use crate::flash::partitions::{TABLE_OFFSET, Table};
use crate::flash::profiles::{Profile, Writes, matches_layout};
use crate::flash::source::Firmware;

/// Where the bootloader goes on the C3 and the S3.
pub const BOOTLOADER_OFFSET: u32 = 0x0;

/// One region to write.
#[derive(Debug, PartialEq, Eq)]
pub struct Segment {
    pub address: u32,
    pub bytes: Vec<u8>,
    pub what: &'static str,
}

/// What to write, and where: the app into `table`'s slot (the reader's own
/// table, or the build's with `full`), the boot data that starts it, and
/// with `full` the build's bootloader and table. On a reader that keeps its
/// maker's boot area, the app alone, and nothing below the floor.
pub fn plan(
    profile: &Profile,
    firmware: &Firmware,
    table: &Table,
    full: bool,
) -> Result<Vec<Segment>> {
    let chip = profile.chip;
    image::check(&firmware.app, "the firmware", chip)?;
    let slot = match slot(profile, table) {
        Ok(slot) => slot,
        Err(problem) => bail!("{problem}"),
    };
    if firmware.app.len() > slot.size as usize {
        bail!(
            "the firmware is {} bytes, more than its slot ({}, {} bytes)",
            firmware.app.len(),
            slot.name,
            slot.size
        );
    }
    if let Writes::AppOnly { floor } = profile.writes {
        if full {
            bail!(
                "--full is refused on the {}: its bootloader and partition table are its maker's",
                profile.board.name()
            );
        }
        if !profile
            .layout
            .is_some_and(|layout| matches_layout(table, layout))
        {
            bail!(
                "the partition table is not the {}'s stock layout",
                profile.board.name()
            );
        }
        let segments = vec![Segment {
            address: slot.offset,
            bytes: padded(&firmware.app),
            what: "firmware",
        }];
        let end = u64::from(slot.offset) + u64::from(slot.size);
        for segment in &segments {
            let segment_end = u64::from(segment.address) + segment.bytes.len() as u64;
            if segment.address < floor || segment_end > end {
                bail!(
                    "dsn would write {:#x}..{segment_end:#x}, outside {} ({floor:#x}..{end:#x})",
                    segment.address,
                    slot.name
                );
            }
        }
        return Ok(segments);
    }
    let mut segments = Vec::new();
    if full {
        let Some(boot) = &firmware.boot else {
            bail!(
                "--full writes the bootloader and the partition table too: give the build \
                 folder (bootloader.bin, partitions.bin, firmware.bin) or its \
                 firmware.factory.bin"
            );
        };
        image::check(&boot.bootloader, "the bootloader", chip)?;
        if boot.bootloader.len() > (TABLE_OFFSET - BOOTLOADER_OFFSET) as usize {
            bail!("the bootloader runs into the partition table at {TABLE_OFFSET:#x}");
        }
        segments.push(Segment {
            address: BOOTLOADER_OFFSET,
            bytes: boot.bootloader.clone(),
            what: "bootloader",
        });
        segments.push(Segment {
            address: TABLE_OFFSET,
            bytes: boot.table_bytes.clone(),
            what: "partition table",
        });
    }
    // The firmware before the boot data: a write cut short leaves the boot
    // data as it was.
    segments.push(Segment {
        address: slot.offset,
        bytes: padded(&firmware.app),
        what: "firmware",
    });
    if let Some(otadata) = table.otadata() {
        let boot_data = boot_first_slot();
        if otadata.size as usize != boot_data.len() {
            bail!(
                "the boot data partition is {} bytes, not the {} dsn writes",
                otadata.size,
                boot_data.len()
            );
        }
        segments.push(Segment {
            address: otadata.offset,
            bytes: boot_data,
            what: "boot data (start ota_0)",
        });
    }
    Ok(segments)
}

/// The boot data Arduino's `boot_app0.bin` holds: two 4 KiB sectors, the
/// first selecting OTA slot 0 (sequence 1, with its CRC), the second empty.
pub fn boot_first_slot() -> Vec<u8> {
    let mut data = vec![0xFF; 0x2000];
    data[..4].copy_from_slice(&1_u32.to_le_bytes());
    data[0x1C..0x20].copy_from_slice(&partitions::entry_crc(1).to_le_bytes());
    data[0x1000..0x1004].copy_from_slice(&0_u32.to_le_bytes());
    data
}

/// `bytes` padded with blank flash to a multiple of 4, as the ROM writes.
fn padded(bytes: &[u8]) -> Vec<u8> {
    let mut padded = bytes.to_vec();
    while !padded.len().is_multiple_of(4) {
        padded.push(0xFF);
    }
    padded
}

#[cfg(test)]
mod tests;
