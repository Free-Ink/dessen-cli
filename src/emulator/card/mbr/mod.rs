//! The master boot record: the one sector before the partition that says
//! where the FAT32 volume is.

use crate::emulator::card::error::CardError;

pub const SECTOR_LENGTH: usize = 512;
const TABLE_OFFSET: usize = 446;
const ENTRY_LENGTH: usize = 16;
const SIGNATURE: [u8; 2] = [0x55, 0xAA];
/// FAT32 addressed by LBA, what mksd.py writes.
const FAT32_LBA: u8 = 0x0C;
/// FAT32 addressed by cylinder/head/sector, which some cards still carry.
const FAT32_CHS: u8 = 0x0B;
/// Every CHS field past the 8 GB limit, as mksd.py writes them.
const CHS_PAST_LIMIT: [u8; 3] = [0xFE, 0xFF, 0xFF];

/// A partition, in 512-byte sectors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Partition {
    pub first_sector: u32,
    pub sector_count: u32,
}

impl Partition {
    pub fn start_byte(self) -> u64 {
        u64::from(self.first_sector) * SECTOR_LENGTH as u64
    }

    pub fn length_bytes(self) -> u64 {
        u64::from(self.sector_count) * SECTOR_LENGTH as u64
    }
}

/// The first sector of a card with one FAT32 partition, byte for byte what
/// mksd.py writes: no boot code, not active, type 0x0C.
pub fn encode(partition: Partition) -> [u8; SECTOR_LENGTH] {
    let mut sector = [0_u8; SECTOR_LENGTH];
    let entry = &mut sector[TABLE_OFFSET..TABLE_OFFSET + ENTRY_LENGTH];
    entry[1..4].copy_from_slice(&CHS_PAST_LIMIT);
    entry[4] = FAT32_LBA;
    entry[5..8].copy_from_slice(&CHS_PAST_LIMIT);
    entry[8..12].copy_from_slice(&partition.first_sector.to_le_bytes());
    entry[12..16].copy_from_slice(&partition.sector_count.to_le_bytes());
    sector[SECTOR_LENGTH - 2..].copy_from_slice(&SIGNATURE);
    sector
}

/// The first FAT32 partition of a card's first sector.
pub fn find_fat32(sector: &[u8; SECTOR_LENGTH]) -> Result<Partition, CardError> {
    if sector[SECTOR_LENGTH - 2..] != SIGNATURE {
        return Err(CardError::NoFat32Partition);
    }
    sector[TABLE_OFFSET..SECTOR_LENGTH - 2]
        .as_chunks::<ENTRY_LENGTH>()
        .0
        .iter()
        .filter(|entry| matches!(entry[4], FAT32_LBA | FAT32_CHS))
        .map(|entry| Partition {
            first_sector: read_u32(&entry[8..12]),
            sector_count: read_u32(&entry[12..16]),
        })
        .find(|partition| partition.first_sector > 0 && partition.sector_count > 0)
        .ok_or(CardError::NoFat32Partition)
}

fn read_u32(bytes: &[u8]) -> u32 {
    u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

#[cfg(test)]
mod tests;
