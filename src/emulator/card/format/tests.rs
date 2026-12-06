use std::io::Cursor;

use fatfs::{FatType, FileSystem, FsOptions};

use crate::emulator::card::format::{VOLUME_ID, format};
use crate::emulator::card::geometry::Geometry;

fn formatted(size_mib: u32) -> Vec<u8> {
    let geometry = Geometry::for_size(size_mib).expect("a FAT32 size");
    let length = usize::try_from(u64::from(geometry.partition_sectors()) * 512).expect("fits");
    let mut partition = Cursor::new(vec![0_u8; length]);
    format(&mut partition, geometry).expect("formats");
    partition.into_inner()
}

#[test]
fn makes_the_web_page_blank_volume() {
    let volume = FileSystem::new(Cursor::new(formatted(64)), FsOptions::new()).expect("mounts");
    assert_eq!(volume.fat_type(), FatType::Fat32);
    assert_eq!(volume.volume_id(), VOLUME_ID);
    assert_eq!(volume.cluster_size(), 512);
    assert_eq!(volume.root_dir().iter().count(), 0);
}

#[test]
fn writes_the_boot_sector_mkfs_writes() {
    let bytes = formatted(64);
    for sector in [0, 6] {
        let boot = &bytes[sector * 512..(sector + 1) * 512];
        // Reserved sectors, then hidden sectors: the partition's first sector.
        assert_eq!(boot[14..16], 32_u16.to_le_bytes());
        assert_eq!(boot[28..32], 2048_u32.to_le_bytes());
        assert_eq!(&boot[71..82], b"NO NAME    ");
        assert_eq!(boot[510..], [0x55, 0xAA]);
    }
}

#[test]
fn writes_both_fsinfo_sectors() {
    let bytes = formatted(64);
    for sector in [1, 7] {
        let fsinfo = &bytes[sector * 512..(sector + 1) * 512];
        assert_eq!(&fsinfo[0..4], b"RRaA");
        assert_eq!(&fsinfo[484..488], b"rrAa");
        assert_eq!(fsinfo[508..], [0, 0, 0x55, 0xAA]);
    }
}

#[test]
fn formats_the_same_bytes_every_time() {
    assert_eq!(formatted(40), formatted(40));
}
