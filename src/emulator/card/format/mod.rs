//! Formatting a blank card's partition the way mksd.py's mkfs.vfat call does:
//! FAT32, 32 reserved sectors, hidden sectors = the partition's start, volume
//! ID 45494e4b ("EINK"), no label, and the backup `FSInfo` sector fatfs does
//! not write (the web page's FAT explorer refuses a card without it).

use std::io::{self, Read, Seek, SeekFrom, Write};

use fatfs::{FatType, FormatVolumeOptions, StdIoWrapper};

use crate::emulator::card::geometry::{Geometry, PARTITION_FIRST_SECTOR, SECTOR_BYTES};

pub const VOLUME_ID: u32 = 0x4549_4E4B;
/// What mkfs.vfat (and Windows) reserve on FAT32.
const RESERVED_SECTORS: u16 = 32;
const FSINFO_SECTOR: u64 = 1;
/// Where the copies of the boot sector and `FSInfo` start, as fatfs (and
/// mkfs.vfat) set it in the boot sector.
const BACKUP_SECTOR: u64 = 6;

/// Formats `partition`, a window holding the whole partition.
pub fn format<Partition: Read + Write + Seek>(
    partition: &mut Partition,
    geometry: Geometry,
) -> io::Result<()> {
    let options = FormatVolumeOptions::new()
        .fat_type(FatType::Fat32)
        .bytes_per_cluster(geometry.cluster_bytes)
        .total_sectors(geometry.partition_sectors())
        .hidden_sectors(PARTITION_FIRST_SECTOR)
        .reserved_sectors(RESERVED_SECTORS)
        .volume_id(VOLUME_ID);
    fatfs::format_volume(&mut StdIoWrapper::new(&mut *partition), options)?;
    let mut fsinfo = [0_u8; 512];
    partition.seek(SeekFrom::Start(FSINFO_SECTOR * SECTOR_BYTES))?;
    partition.read_exact(&mut fsinfo)?;
    partition.seek(SeekFrom::Start(
        (BACKUP_SECTOR + FSINFO_SECTOR) * SECTOR_BYTES,
    ))?;
    partition.write_all(&fsinfo)?;
    partition.flush()
}

#[cfg(test)]
mod tests;
