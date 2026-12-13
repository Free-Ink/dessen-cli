use crate::emulator::Board;
use crate::flash::partitions::Table;
use crate::flash::profiles::Profile;
use crate::flash::source::{Boot, Firmware, from_file};
use crate::flash::{Segment, boot_first_slot, plan};

mod picco;

/// An image header for `chip_id` (5 the C3, 9 the S3), `length` bytes long.
fn image(chip_id: u16, length: usize) -> Vec<u8> {
    let mut bytes = vec![0; length];
    bytes[0] = 0xE9;
    bytes[12..14].copy_from_slice(&chip_id.to_le_bytes());
    bytes
}

fn entry(name: &str, kind: u8, subtype: u8, offset: u32, size: u32) -> Vec<u8> {
    let mut bytes = vec![0xAA, 0x50, kind, subtype];
    bytes.extend(offset.to_le_bytes());
    bytes.extend(size.to_le_bytes());
    let mut label = name.as_bytes().to_vec();
    label.resize(16, 0);
    bytes.extend(label);
    bytes.extend([0; 4]);
    bytes
}

/// CrossPoint's table: nvs, otadata, app0 and app1, spiffs.
fn crosspoint_table() -> Vec<u8> {
    let mut bytes = [
        entry("nvs", 1, 2, 0x9000, 0x5000),
        entry("otadata", 1, 0, 0xE000, 0x2000),
        entry("app0", 0, 0x10, 0x10000, 0x64_0000),
        entry("app1", 0, 0x11, 0x65_0000, 0x64_0000),
        entry("spiffs", 1, 0x82, 0xC9_0000, 0x36_0000),
    ]
    .concat();
    bytes.extend([0xEB, 0xEB]);
    bytes.resize(0xC00, 0xFF);
    bytes
}

fn firmware(chip_id: u16, boot: bool) -> Firmware {
    let table_bytes = crosspoint_table();
    Firmware {
        app: image(chip_id, 1001),
        boot: boot.then(|| Boot {
            bootloader: image(chip_id, 0x5000),
            table: Table::parse(&table_bytes).unwrap(),
            table_bytes,
        }),
    }
}

fn places(segments: &[Segment]) -> Vec<(u32, &str)> {
    segments
        .iter()
        .map(|segment| (segment.address, segment.what))
        .collect()
}

#[test]
fn reads_a_partition_table() {
    let table = Table::parse(&crosspoint_table()).unwrap();
    assert_eq!(table.partitions.len(), 5);
    let slot = table.app_slot().unwrap();
    assert_eq!((slot.name.as_str(), slot.offset), ("app0", 0x10000));
    assert_eq!(table.otadata().unwrap().offset, 0xE000);
    assert!(Table::parse(&[0xFF; 64]).is_err());
}

#[test]
fn writes_the_app_alone_unless_told_to_write_all() {
    let table = Table::parse(&crosspoint_table()).unwrap();
    let alone = plan(&Profile::of(Board::X3), &firmware(5, false), &table, false).unwrap();
    assert_eq!(
        places(&alone),
        [(0x10000, "firmware"), (0xE000, "boot data (start ota_0)")]
    );
    // The firmware is padded to whole words, as the ROM writes them.
    assert_eq!(alone[0].bytes.len(), 1004);
    assert_eq!(alone[0].bytes[1001..], [0xFF; 3]);

    let all = plan(&Profile::of(Board::X4Pro), &firmware(9, true), &table, true).unwrap();
    assert_eq!(
        places(&all),
        [
            (0x0, "bootloader"),
            (0x8000, "partition table"),
            (0x10000, "firmware"),
            (0xE000, "boot data (start ota_0)"),
        ]
    );
    let missing = plan(&Profile::of(Board::X3), &firmware(5, false), &table, true).unwrap_err();
    assert!(
        missing
            .to_string()
            .starts_with("--full writes the bootloader")
    );
}

#[test]
fn the_boot_data_is_arduinos_boot_app0() {
    let data = boot_first_slot();
    assert_eq!(data.len(), 0x2000);
    assert_eq!(data[..4], [1, 0, 0, 0]);
    assert_eq!(data[0x1C..0x20], [0x9A, 0x98, 0x43, 0x47]);
    assert_eq!(data[0x1000..0x1004], [0, 0, 0, 0]);
    assert_eq!(data.iter().filter(|byte| **byte != 0xFF).count(), 12);
}

#[test]
fn refuses_what_could_harm_the_reader() {
    let table = Table::parse(&crosspoint_table()).unwrap();
    let wrong_chip = plan(
        &Profile::of(Board::X4Pro),
        &firmware(5, false),
        &table,
        false,
    )
    .unwrap_err();
    assert_eq!(
        wrong_chip.to_string(),
        "the firmware is built for the ESP32-C3, not the ESP32-S3 this board has"
    );
    let mut wrong_bootloader = firmware(5, true);
    if let Some(boot) = &mut wrong_bootloader.boot {
        boot.bootloader = image(9, 0x5000);
    }
    assert!(plan(&Profile::of(Board::X3), &wrong_bootloader, &table, true).is_err());

    let mut recovery = [
        entry("nvs", 1, 2, 0x9000, 0xC000),
        entry("otadata", 1, 0, 0x15000, 0x2000),
        entry("safeboot", 0, 0x00, 0x20000, 0xC_0000),
        entry("app", 0, 0x10, 0xE_0000, 0xE7_0000),
    ]
    .concat();
    recovery.resize(0xC00, 0xFF);
    let recovery = Table::parse(&recovery).unwrap();
    let layout = plan(
        &Profile::of(Board::X4Pro),
        &firmware(9, false),
        &recovery,
        false,
    )
    .unwrap_err();
    assert!(
        layout
            .to_string()
            .contains("keeps a recovery app (safeboot at 0x20000)")
    );

    let mut too_big = firmware(5, false);
    too_big.app = image(5, 0x64_0001);
    assert!(plan(&Profile::of(Board::X3), &too_big, &table, false).is_err());
}

#[test]
fn reads_a_whole_flash_image_or_an_app_alone() {
    let mut whole = image(5, 0x5000);
    whole.resize(0x8000, 0xFF);
    whole.extend(crosspoint_table());
    whole.resize(0xE000, 0xFF);
    whole.extend(boot_first_slot());
    whole.extend(image(5, 2000));
    let firmware = from_file(whole).unwrap();
    assert_eq!(firmware.app, image(5, 2000));
    let boot = firmware.boot.unwrap();
    assert_eq!(boot.bootloader.len(), 0x5000);
    assert_eq!(boot.table.app_slot().unwrap().offset, 0x10000);

    let alone = from_file(image(9, 3000)).unwrap();
    assert!(alone.boot.is_none() && alone.app.len() == 3000);

    let blank_start = from_file(vec![0xFF; 0x20000]).err().unwrap();
    assert!(blank_start.to_string().contains("such as the Picco"));
}

mod shown {
    use super::{crosspoint_table, entry, firmware, image};
    use crate::emulator::Board;
    use crate::flash::boot_first_slot;
    use crate::flash::checks::{Inspection, ReaderInfo, Security, checks, megabytes, thousands};
    use crate::flash::image::{AppDescription, chip_label};
    use crate::flash::partitions::{Table, entry_crc};
    use crate::flash::profiles::Profile;

    fn reader() -> ReaderInfo {
        ReaderInfo {
            chip: "ESP32-S3".to_string(),
            revision: Some((0, 2)),
            features: vec!["WiFi".to_string()],
            crystal: "40 MHz".to_string(),
            flash_bytes: 16 << 20,
            mac: None,
            security: Some(SAFE),
        }
    }

    const SAFE: Security = Security {
        secure_boot: false,
        crypt_count: 0,
        secure_download: false,
    };

    fn inspected(info: ReaderInfo) -> Inspection {
        Inspection {
            port: "/dev/cu.usbmodem1".to_string(),
            info,
            table: None,
            table_problem: None,
            booted: None,
            bootloader_header: None,
            stored: Vec::new(),
        }
    }

    fn failed(board: Board, info: &ReaderInfo) -> Vec<String> {
        let table = Table::parse(&crosspoint_table()).unwrap();
        let inspection = inspected(info.clone());
        checks(
            &Profile::of(board),
            &firmware(9, false),
            &table,
            Some(&inspection),
            false,
        )
        .into_iter()
        .filter(|check| !check.passed)
        .map(|check| check.text)
        .collect()
    }

    #[test]
    fn every_check_says_what_it_found() {
        let table = Table::parse(&crosspoint_table()).unwrap();
        let inspection = inspected(reader());
        let all = checks(
            &Profile::of(Board::X4Pro),
            &firmware(9, false),
            &table,
            Some(&inspection),
            false,
        );
        let texts: Vec<&str> = all.iter().map(|check| check.text.as_str()).collect();
        assert_eq!(
            texts,
            [
                "the reader is an ESP32-S3; --board x4pro is an ESP32-S3",
                "secure boot is off",
                "flash encryption is off (SPI_BOOT_CRYPT_CNT 0b0)",
                "the loader is in its normal download mode",
                "the partition table ends at 15.9 MB, within the reader's 16 MB of flash",
                "the firmware is built for the ESP32-S3",
                "the firmware fits app0: 1,001 of 6,553,600 bytes (0%)",
                "no recovery app of the maker's beside the firmware's slot",
            ]
        );
        assert!(all.iter().all(|check| check.passed));
    }

    #[test]
    fn a_reader_that_could_be_harmed_fails_its_checks() {
        let secure = ReaderInfo {
            security: Some(Security {
                secure_boot: true,
                ..SAFE
            }),
            ..reader()
        };
        assert_eq!(
            failed(Board::X4Pro, &secure),
            ["secure boot is on: the reader starts only images its maker signed"]
        );
        let encrypted = ReaderInfo {
            security: Some(Security {
                crypt_count: 0b001,
                ..SAFE
            }),
            ..reader()
        };
        assert_eq!(
            failed(Board::X4Pro, &encrypted),
            ["flash encryption is on (SPI_BOOT_CRYPT_CNT 0b1)"]
        );
        // Two of the counter's bits: encryption turned on, then off again.
        let twice = ReaderInfo {
            security: Some(Security {
                crypt_count: 0b011,
                ..SAFE
            }),
            ..reader()
        };
        assert_eq!(failed(Board::X4Pro, &twice), Vec::<String>::new());
        let small = ReaderInfo {
            flash_bytes: 8 << 20,
            ..reader()
        };
        assert_eq!(failed(Board::X4Pro, &small).len(), 1);
        let other_chip = ReaderInfo {
            chip: "ESP32-C3".to_string(),
            ..reader()
        };
        assert_eq!(
            failed(Board::X4Pro, &other_chip),
            ["the reader is an ESP32-C3; --board x4pro is an ESP32-S3"]
        );
        let locked = ReaderInfo {
            security: Some(Security {
                secure_download: true,
                ..SAFE
            }),
            ..reader()
        };
        assert_eq!(
            failed(Board::X4Pro, &locked),
            ["the loader is in its secure download mode"]
        );
        let unread = ReaderInfo {
            security: None,
            ..reader()
        };
        assert_eq!(
            failed(Board::X4Pro, &unread),
            ["the security eFuses were not read"]
        );
    }

    #[test]
    fn knows_which_slot_boots() {
        let table = Table::parse(&crosspoint_table()).unwrap();
        assert_eq!(entry_crc(1), 0x4743_989A);
        assert_eq!(boot_first_slot()[0x1C..0x20], entry_crc(1).to_le_bytes());
        let booted = |otadata: &[u8]| table.booted(otadata).map(|slot| slot.name.clone());
        assert_eq!(booted(&[]).as_deref(), Some("app0"));
        assert_eq!(booted(&boot_first_slot()).as_deref(), Some("app0"));
        let mut second = boot_first_slot();
        second[0x1000..0x1004].copy_from_slice(&2_u32.to_le_bytes());
        second[0x101C..0x1020].copy_from_slice(&entry_crc(2).to_le_bytes());
        assert_eq!(booted(&second).as_deref(), Some("app1"));
        // A broken CRC does not count.
        second[0x101C] ^= 1;
        assert_eq!(booted(&second).as_deref(), Some("app0"));

        let mut recovery = [
            entry("otadata", 1, 0, 0x15000, 0x2000),
            entry("safeboot", 0, 0x00, 0x20000, 0xC_0000),
            entry("app", 0, 0x10, 0xE_0000, 0xE7_0000),
        ]
        .concat();
        recovery.resize(0xC00, 0xFF);
        let recovery = Table::parse(&recovery).unwrap();
        assert_eq!(recovery.booted(&[0xFF; 0x2000]).unwrap().name, "safeboot");
        assert_eq!(recovery.partitions[1].kind_name(), "app factory");
        assert_eq!(recovery.partitions[2].kind_name(), "app ota_0");
    }

    #[test]
    fn reads_what_an_app_image_says_it_is() {
        let mut app = image(5, 0x200);
        app[32..36].copy_from_slice(&0xABCD_5432_u32.to_le_bytes());
        let mut field = |start: usize, text: &str| {
            app[32 + start..32 + start + text.len()].copy_from_slice(text.as_bytes());
        };
        field(16, "2.1.0rc-56-g8af9861d");
        field(48, "feat-dessen-apps");
        field(80, "15:10:22");
        field(96, "Dec  9 2026");
        field(112, "v5.5.5");
        let description = AppDescription::read(&app).unwrap();
        assert_eq!(
            description.to_string(),
            "feat-dessen-apps 2.1.0rc-56-g8af9861d, built Dec 9 2026 15:10:22, ESP-IDF 5.5.5"
        );
        assert!(AppDescription::read(&image(5, 0x200)).is_none());
        assert_eq!(chip_label("esp32s3"), "ESP32-S3");
        assert_eq!(chip_label("esp32"), "ESP32");
        assert_eq!(
            (megabytes(16 << 20), megabytes(0x5000)),
            ("16 MB".to_string(), "20 KB".to_string())
        );
        assert_eq!(thousands(5_427_936), "5,427,936");
    }
}
