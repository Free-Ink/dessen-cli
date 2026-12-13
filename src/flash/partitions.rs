//! An ESP32 partition table: 32-byte entries at 0x8000, each starting
//! 0xAA 0x50, then an MD5 entry (0xEB 0xEB) and blank flash.

use anyhow::{Result, bail};

/// Where the table is, on the C3 and the S3.
pub const TABLE_OFFSET: u32 = 0x8000;
/// The most a table may take.
pub const TABLE_SIZE: usize = 0xC00;

const ENTRY: usize = 32;
pub const KIND_APP: u8 = 0;
const KIND_DATA: u8 = 1;
const SUBTYPE_FACTORY: u8 = 0x00;
const SUBTYPE_OTA_0: u8 = 0x10;
const SUBTYPE_OTADATA: u8 = 0x00;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Partition {
    pub name: String,
    pub kind: u8,
    pub subtype: u8,
    pub offset: u32,
    pub size: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    pub partitions: Vec<Partition>,
}

impl Table {
    /// Reads a table from its bytes: a partitions.bin, or flash from 0x8000.
    pub fn parse(bytes: &[u8]) -> Result<Table> {
        let mut partitions = Vec::new();
        for entry in bytes.as_chunks::<ENTRY>().0 {
            match entry[..2] {
                [0xAA, 0x50] => partitions.push(Partition {
                    name: String::from_utf8_lossy(&entry[12..28])
                        .trim_end_matches('\0')
                        .to_string(),
                    kind: entry[2],
                    subtype: entry[3],
                    offset: u32::from_le_bytes([entry[4], entry[5], entry[6], entry[7]]),
                    size: u32::from_le_bytes([entry[8], entry[9], entry[10], entry[11]]),
                }),
                _ => break,
            }
        }
        if partitions.is_empty() {
            bail!("no partition table there (no entry starts with 0xAA 0x50)");
        }
        Ok(Table { partitions })
    }

    /// Where the firmware goes: the first OTA slot, `ota_0`, which the boot
    /// data dsn writes beside it starts. A table with a factory app beside
    /// its OTA slots keeps a recovery program there (the Picco's safeboot):
    /// a layout dsn leaves to its maker.
    pub fn app_slot(&self) -> Result<&Partition> {
        let ota = self.find(KIND_APP, SUBTYPE_OTA_0);
        let factory = self.find(KIND_APP, SUBTYPE_FACTORY);
        match (ota, factory) {
            (Some(_), Some(recovery)) => bail!(
                "the partition table keeps a recovery app ({} at {:#x}) beside the firmware's \
                 slot: dsn does not flash a reader laid out like this",
                recovery.name,
                recovery.offset
            ),
            (Some(slot), None) | (None, Some(slot)) => Ok(slot),
            (None, None) => bail!("the partition table has no app slot"),
        }
    }

    /// The first OTA slot, whatever else the table has.
    pub fn ota_0(&self) -> Option<&Partition> {
        self.find(KIND_APP, SUBTYPE_OTA_0)
    }

    /// The boot data that says which OTA slot boots, if the table has OTA.
    pub fn otadata(&self) -> Option<&Partition> {
        self.find(KIND_DATA, SUBTYPE_OTADATA)
    }

    /// Where the last partition ends: the flash the table needs.
    pub fn end(&self) -> u64 {
        self.partitions
            .iter()
            .map(|partition| u64::from(partition.offset) + u64::from(partition.size))
            .max()
            .unwrap_or(0)
    }

    /// The app the reader boots, from the boot data read from its otadata
    /// partition: the OTA slot of the newest valid entry, else (none valid)
    /// the factory app or `ota_0`, as the bootloader picks.
    pub fn booted(&self, otadata: &[u8]) -> Option<&Partition> {
        let slots: Vec<&Partition> = self
            .partitions
            .iter()
            .filter(|partition| {
                partition.kind == KIND_APP && (0x10..0x20).contains(&partition.subtype)
            })
            .collect();
        let newest = [0_usize, 0x1000]
            .iter()
            .filter_map(|&start| otadata.get(start..start + 32))
            .filter_map(|entry| {
                let sequence = u32::from_le_bytes([entry[0], entry[1], entry[2], entry[3]]);
                let crc = u32::from_le_bytes([entry[28], entry[29], entry[30], entry[31]]);
                (sequence != u32::MAX && crc == entry_crc(sequence)).then_some(sequence)
            })
            .max();
        match newest {
            Some(sequence) if !slots.is_empty() => {
                let index = (sequence as usize - 1) % slots.len();
                let subtype = SUBTYPE_OTA_0 + u8::try_from(index).ok()?;
                self.find(KIND_APP, subtype)
            }
            _ => self
                .find(KIND_APP, SUBTYPE_FACTORY)
                .or_else(|| self.find(KIND_APP, SUBTYPE_OTA_0)),
        }
    }

    fn find(&self, kind: u8, subtype: u8) -> Option<&Partition> {
        self.partitions
            .iter()
            .find(|partition| partition.kind == kind && partition.subtype == subtype)
    }
}

impl Partition {
    /// Its type and subtype as ESP-IDF's partition tables write them.
    pub fn kind_name(&self) -> String {
        match (self.kind, self.subtype) {
            (KIND_APP, SUBTYPE_FACTORY) => "app factory".to_string(),
            (KIND_APP, ota @ 0x10..=0x1F) => format!("app ota_{}", ota - 0x10),
            (KIND_APP, 0x20) => "app test".to_string(),
            (KIND_DATA, SUBTYPE_OTADATA) => "data ota".to_string(),
            (KIND_DATA, 0x01) => "data phy".to_string(),
            (KIND_DATA, 0x02) => "data nvs".to_string(),
            (KIND_DATA, 0x03) => "data coredump".to_string(),
            (KIND_DATA, 0x04) => "data nvs_keys".to_string(),
            (KIND_DATA, 0x81) => "data fat".to_string(),
            (KIND_DATA, 0x82) => "data spiffs".to_string(),
            (KIND_DATA, 0x83) => "data littlefs".to_string(),
            (kind, subtype) => format!("{kind:#04x} {subtype:#04x}"),
        }
    }
}

/// The CRC an otadata entry keeps of its sequence number: the ROM's
/// `crc32_le(UINT32_MAX, ...)`, which inverts what it is given, so the
/// register starts at zero (zlib's starts at all ones).
pub fn entry_crc(sequence: u32) -> u32 {
    let mut crc = 0_u32;
    for byte in sequence.to_le_bytes() {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}
