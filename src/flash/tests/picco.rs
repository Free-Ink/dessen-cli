//! The Picco: its stock layout or nothing, the app slot alone, above the
//! floor; and the backups and rehearsals that guard it.

use super::{crosspoint_table, entry, firmware, image};
use crate::emulator::Board;
use crate::flash::backup::{About, about_path, hex, load};
use crate::flash::checks::{Inspection, ReaderInfo, Security, checks};
use crate::flash::image::AppDescription;
use crate::flash::partitions::Table;
use crate::flash::plan;
use crate::flash::profiles::{PICCO_LAYOUT, Profile, guess, matches_layout};
use crate::flash::rehearsal::{failure, patched};
use crate::flash::{Segment, boot_first_slot};

fn table_bytes(change: impl Fn(&mut Vec<Vec<u8>>)) -> Vec<u8> {
    let mut entries: Vec<Vec<u8>> = PICCO_LAYOUT
        .iter()
        .map(|partition| {
            entry(
                partition.name,
                partition.kind,
                partition.subtype,
                partition.offset,
                partition.size,
            )
        })
        .collect();
    change(&mut entries);
    let mut bytes = entries.concat();
    bytes.extend([0xEB, 0xEB]);
    bytes.resize(0xC00, 0xFF);
    bytes
}

fn stock() -> Table {
    Table::parse(&table_bytes(|_| {})).unwrap()
}

fn picco() -> Profile {
    Profile::of(Board::Picco)
}

fn reader(booted: &str) -> Inspection {
    Inspection {
        port: "/dev/cu.usbmodem1".to_string(),
        info: ReaderInfo {
            chip: "ESP32-S3".to_string(),
            revision: Some((0, 2)),
            features: Vec::new(),
            crystal: "40 MHz".to_string(),
            flash_bytes: 16 << 20,
            mac: Some("aa:bb:cc:dd:ee:ff".to_string()),
            security: Some(Security {
                secure_boot: false,
                crypt_count: 0,
                secure_download: false,
            }),
        },
        table: Some(stock()),
        table_problem: None,
        booted: Some((booted.to_string(), None::<AppDescription>)),
        bootloader_header: Some([0xE9, 3, 2, 0x40]),
        stored: Vec::new(),
    }
}

fn failed(inspection: &Inspection, table: &Table) -> Vec<String> {
    checks(
        &picco(),
        &firmware(9, false),
        table,
        Some(inspection),
        false,
    )
    .into_iter()
    .filter(|check| !check.passed)
    .map(|check| check.text)
    .collect()
}

#[test]
fn writes_the_app_slot_alone() {
    let segments = plan(&picco(), &firmware(9, false), &stock(), false).unwrap();
    let places: Vec<(u32, &str)> = segments
        .iter()
        .map(|segment| (segment.address, segment.what))
        .collect();
    assert_eq!(places, [(0xE_0000, "firmware")]);
    assert!(segments[0].bytes.len().is_multiple_of(4));
}

#[test]
fn refuses_anything_but_the_stock_layout_and_the_app_slot() {
    let full = plan(&picco(), &firmware(9, true), &stock(), true).unwrap_err();
    assert!(
        full.to_string()
            .starts_with("--full is refused on the picco")
    );
    let crosspoint = Table::parse(&crosspoint_table()).unwrap();
    let low = plan(&picco(), &firmware(9, false), &crosspoint, false).unwrap_err();
    assert_eq!(
        low.to_string(),
        "the app slot starts at 0x10000, below 0xe0000"
    );
    let resized = Table::parse(&table_bytes(|entries| {
        entries[3] = entry("app", 0, 0x10, 0xE_0000, 0xE6_0000);
    }))
    .unwrap();
    let other = plan(&picco(), &firmware(9, false), &resized, false).unwrap_err();
    assert_eq!(
        other.to_string(),
        "the partition table is not the picco's stock layout"
    );
    let mut too_big = firmware(9, false);
    too_big.app = image(9, 0xE7_0001);
    assert!(plan(&picco(), &too_big, &stock(), false).is_err());
    assert!(plan(&picco(), &firmware(5, false), &stock(), false).is_err());
}

#[test]
fn every_picco_check_says_what_it_found() {
    let found: Vec<String> = checks(
        &picco(),
        &firmware(9, false),
        &stock(),
        Some(&reader("app")),
        false,
    )
    .into_iter()
    .map(|check| {
        format!(
            "{} {}",
            if check.passed { "ok" } else { "FAIL" },
            check.text
        )
    })
    .collect();
    assert_eq!(
        found,
        [
            "ok the reader is an ESP32-S3; --board picco is an ESP32-S3",
            "ok secure boot is off",
            "ok flash encryption is off (SPI_BOOT_CRYPT_CNT 0b0)",
            "ok the loader is in its normal download mode",
            "ok the partition table ends at 15.8 MB, within the reader's 16 MB of flash",
            "ok the partition table is the picco's stock layout, entry for entry",
            "ok the reader boots app, the slot the firmware goes to",
            "ok the firmware is built for the ESP32-S3",
            "ok the firmware fits app: 1,001 of 15,138,816 bytes (0%)",
            "ok only app at 0xe0000 is written: nothing below 0xe0000, not the boot data",
            "ok the firmware says QIO, 1 MB, the bootloader DIO, 16 MB: the bootloader's are used",
        ]
    );
    assert_eq!(failed(&reader("app"), &stock()), Vec::<String>::new());
    assert_eq!(
        failed(&reader("safeboot"), &stock()),
        ["the reader boots safeboot, the slot the firmware goes to"]
    );
    let crosspoint = Table::parse(&crosspoint_table()).unwrap();
    let wrong = failed(&reader("app0"), &crosspoint);
    assert!(
        wrong.contains(
            &"the partition table is the picco's stock layout, entry for entry".to_string()
        )
    );
    assert!(wrong.contains(&"the app slot starts at 0x10000, below 0xe0000".to_string()));
}

#[test]
fn tells_the_picco_from_the_others() {
    assert!(matches_layout(&stock(), &PICCO_LAYOUT));
    let info = reader("app").info;
    assert_eq!(guess(&info, Some(&stock())), "a BOOX Picco: --board picco");
    let crosspoint = Table::parse(&crosspoint_table()).unwrap();
    assert!(!matches_layout(&crosspoint, &PICCO_LAYOUT));
    assert!(guess(&info, Some(&crosspoint)).starts_with("an ESP32-S3 reader"));
}

#[test]
fn rehearses_on_the_backup_with_the_plan_applied() {
    let base = vec![0xFF_u8; 0x10_0000];
    let segments = [Segment {
        address: 0xE_0000,
        bytes: vec![1, 2, 3, 4],
        what: "firmware",
    }];
    let image = patched(&base, &segments).unwrap();
    assert_eq!(image[0xE_0000..0xE_0004], [1, 2, 3, 4]);
    assert_eq!(image.iter().filter(|byte| **byte != 0xFF).count(), 4);
    let past = [Segment {
        address: 0xF_FFFE,
        bytes: vec![0; 4],
        what: "firmware",
    }];
    assert!(patched(&base, &past).is_err());
    let stdout = concat!(
        r#"{"step":"ready","ok":false,"type":"step"}"#,
        "\n",
        r#"{"error":"the ROM cannot boot the image: invalid magic byte","ok":false,"type":"end"}"#,
    );
    assert_eq!(
        failure(stdout).as_deref(),
        Some("the ROM cannot boot the image: invalid magic byte")
    );
    assert_eq!(failure(r#"{"error":null,"ok":true,"type":"end"}"#), None);
}

#[test]
fn a_backup_is_checked_before_it_is_used() {
    let folder = std::env::temp_dir().join(format!("dsn-backup-test-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let image = folder.join("20261213-021500.bin");
    let mut bytes = boot_first_slot();
    bytes.resize(0x4000, 0xFF);
    let md5: [u8; 16] = md5::Md5::digest(&bytes).into();
    let about = About {
        mac: "aa:bb:cc:dd:ee:ff".to_string(),
        chip: "ESP32-S3".to_string(),
        flash_bytes: 0x4000,
        md5: hex(&md5),
        taken: "20261213-021500".to_string(),
        reader: "a BOOX Picco".to_string(),
    };
    std::fs::write(&image, &bytes).unwrap();
    std::fs::write(about_path(&image), toml::to_string(&about).unwrap()).unwrap();
    assert_eq!(
        about_path(&image).file_name().unwrap(),
        "20261213-021500.bin.toml"
    );
    let (loaded, read) = load(&image).unwrap();
    assert_eq!((loaded.about, read), (about, bytes.clone()));
    bytes[0x10] ^= 1;
    std::fs::write(&image, &bytes).unwrap();
    assert!(
        load(&image)
            .unwrap_err()
            .to_string()
            .contains("MD5 differs")
    );
    std::fs::remove_dir_all(&folder).unwrap();
}

use md5::Digest;

/// A rehearsal for real, in eink-qemu: `DSN_REHEARSE_IMAGE`, a whole flash
/// (such as a backup), booted as `DSN_REHEARSE_BOARD` (default picco).
#[test]
#[ignore = "boots eink-qemu: DSN_REHEARSE_IMAGE=flash.bin cargo test -- --ignored rehearses"]
fn rehearses_in_eink_qemu() {
    let image = std::fs::read(std::env::var("DSN_REHEARSE_IMAGE").unwrap()).unwrap();
    let board = match std::env::var("DSN_REHEARSE_BOARD").as_deref() {
        Ok("x4pro") => Board::X4Pro,
        _ => Board::Picco,
    };
    let emulator = crate::tools::emulator(None, &crate::settings::Settings::default()).unwrap();
    crate::flash::rehearsal::rehearse(&emulator.path, &image, board).unwrap();
}

#[test]
fn knows_how_much_of_a_slot_the_firmware_uses() {
    use crate::flash::image::stored_length;
    let slice = |bytes: &[u8]| {
        let bytes = bytes.to_vec();
        move |offset: u32, length: u32| {
            bytes
                .get(offset as usize..(offset + length) as usize)
                .map(<[u8]>::to_vec)
        }
    };
    // A header, two segments of 5 and 16 bytes, a hash.
    let mut built = vec![0_u8; 24];
    built[0] = 0xE9;
    built[1] = 2;
    built[23] = 1;
    for length in [5_u32, 16] {
        built.extend(0x4000_0000_u32.to_le_bytes());
        built.extend(length.to_le_bytes());
        built.extend(vec![0; length as usize]);
    }
    // 24 + 13 + 24 = 61, then the checksum's block: 64, then 32 of hash.
    assert_eq!(stored_length(slice(&built), 0x1000), Some(96));
    assert_eq!(stored_length(slice(&built), 90), None);
    assert_eq!(stored_length(slice(&[0xFF; 64]), 0x1000), None);
}
