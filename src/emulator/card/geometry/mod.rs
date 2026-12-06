//! The shape of a blank card, as eink-qemu's mksd.py makes it: one FAT32
//! partition from sector 2048 (1 MiB) to the end, and the largest cluster
//! (up to the stock X3 card's 32 KiB) that still leaves FAT32 its 65525
//! clusters.

pub const SECTOR_BYTES: u64 = 512;
pub const PARTITION_FIRST_SECTOR: u32 = 2048;
pub const DEFAULT_SIZE_MIB: u32 = 64;
const SECTORS_PER_MIB: u32 = 2048;
const LARGEST_SECTORS_PER_CLUSTER: u32 = 64;

/// The layout of a blank card of `size_mib`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Geometry {
    pub total_sectors: u32,
    pub cluster_bytes: u32,
}

impl Geometry {
    /// `None` when FAT32 cannot fill a card of this size: below 34 MiB (too
    /// few clusters) or at 2 TiB and above (more sectors than MBR counts).
    pub fn for_size(size_mib: u32) -> Option<Self> {
        let total_sectors = size_mib.checked_mul(SECTORS_PER_MIB)?;
        // mksd.py: 32 MiB of 512-byte sectors per sector of a cluster, plus
        // the MBR gap and the FATs.
        let mut sectors_per_cluster = LARGEST_SECTORS_PER_CLUSTER;
        while sectors_per_cluster >= 1 {
            if 32 * sectors_per_cluster + 2 <= size_mib {
                return Some(Self {
                    total_sectors,
                    cluster_bytes: sectors_per_cluster * 512,
                });
            }
            sectors_per_cluster /= 2;
        }
        None
    }

    pub fn partition_sectors(self) -> u32 {
        self.total_sectors - PARTITION_FIRST_SECTOR
    }

    pub fn total_bytes(self) -> u64 {
        u64::from(self.total_sectors) * SECTOR_BYTES
    }
}

#[cfg(test)]
mod tests;
