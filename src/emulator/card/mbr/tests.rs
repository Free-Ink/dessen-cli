use crate::emulator::card::error::CardError;
use crate::emulator::card::mbr::{Partition, encode, find_fat32};

const WEB_BLANK_CARD: Partition = Partition {
    first_sector: 2048,
    sector_count: 63 * 2048,
};

#[test]
fn writes_what_mksd_writes() {
    let sector = encode(WEB_BLANK_CARD);
    // struct.pack('<B3sB3sII', 0, b'\xfe\xff\xff', 0x0C, b'\xfe\xff\xff', 2048, 129024)
    assert_eq!(
        sector[446..462],
        [
            0x00, 0xFE, 0xFF, 0xFF, 0x0C, 0xFE, 0xFF, 0xFF, 0x00, 0x08, 0x00, 0x00, 0x00, 0xF8,
            0x01, 0x00
        ]
    );
    assert_eq!(sector[510..], [0x55, 0xAA]);
    assert!(sector[..446].iter().all(|byte| *byte == 0));
    assert!(sector[462..510].iter().all(|byte| *byte == 0));
}

#[test]
fn reads_back_what_it_writes() {
    assert_eq!(
        find_fat32(&encode(WEB_BLANK_CARD)).ok(),
        Some(WEB_BLANK_CARD)
    );
}

#[test]
fn finds_fat32_after_another_partition() {
    let mut sector = encode(WEB_BLANK_CARD);
    let second = sector[446..462].to_vec();
    sector[462..478].copy_from_slice(&second);
    // The first entry becomes a Linux partition.
    sector[446 + 4] = 0x83;
    sector[446 + 8..446 + 12].copy_from_slice(&64_u32.to_le_bytes());
    assert_eq!(find_fat32(&sector).ok(), Some(WEB_BLANK_CARD));
}

#[test]
fn refuses_a_sector_without_signature() {
    let mut sector = encode(WEB_BLANK_CARD);
    sector[511] = 0;
    assert!(matches!(
        find_fat32(&sector),
        Err(CardError::NoFat32Partition)
    ));
}

#[test]
fn refuses_exfat() {
    let mut sector = encode(WEB_BLANK_CARD);
    sector[446 + 4] = 0x07;
    assert!(matches!(
        find_fat32(&sector),
        Err(CardError::NoFat32Partition)
    ));
}
