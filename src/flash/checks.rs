//! What `dsn flash` checks before it writes, each with what it found, so
//! the terminal shows the reasons along with the verdict. [`super::plan`]
//! holds the same lines again, so nothing is written past a failed one.

use crate::flash::image::{self, AppDescription};
use crate::flash::partitions::{Partition, Table};
use crate::flash::profiles::{Profile, Writes, matches_layout};
use crate::flash::source::Firmware;

/// What the reader said about itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReaderInfo {
    /// Its chip, as Espressif names it (`ESP32-S3`).
    pub chip: String,
    pub revision: Option<(u32, u32)>,
    pub features: Vec<String>,
    pub crystal: String,
    pub flash_bytes: u64,
    pub mac: Option<String>,
    /// Its security eFuses; `None` on a chip dsn does not read them on.
    pub security: Option<Security>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Security {
    pub secure_boot: bool,
    /// The flash-encryption counter's bits: encryption is on while an odd
    /// number are set.
    pub crypt_count: u32,
    /// The ROM loader's restricted mode, which reads nothing back.
    pub secure_download: bool,
}

impl Security {
    pub fn encrypted(self) -> bool {
        self.crypt_count.count_ones() % 2 == 1
    }
}

/// What dsn read from a reader: what it is, its partition table, the app it
/// boots, and its bootloader's first bytes.
#[derive(Debug, Clone)]
pub struct Inspection {
    pub port: String,
    pub info: ReaderInfo,
    pub table: Option<Table>,
    /// Why there is no table.
    pub table_problem: Option<String>,
    /// The app slot the reader boots, and what that app says it is.
    pub booted: Option<(String, Option<AppDescription>)>,
    /// The bootloader's image header (its flash mode, size and speed).
    pub bootloader_header: Option<[u8; 4]>,
    /// How many bytes the image in each app slot takes, by the slot's
    /// offset (a slot is not listed when it holds no image).
    pub stored: Vec<(u32, u32)>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Check {
    pub passed: bool,
    pub text: String,
}

impl Check {
    pub fn new(passed: bool, text: impl Into<String>) -> Check {
        Check {
            passed,
            text: text.into(),
        }
    }
}

/// The slot the firmware goes into under `profile`: the table's own app
/// slot, or on a reader that keeps its maker's layout, its `ota_0`.
pub fn slot<'table>(profile: &Profile, table: &'table Table) -> Result<&'table Partition, String> {
    match profile.writes {
        Writes::Whole => table.app_slot().map_err(|problem| problem.to_string()),
        Writes::AppOnly { floor } => match table.ota_0() {
            Some(slot) if slot.offset >= floor => Ok(slot),
            Some(slot) => Err(format!(
                "the app slot starts at {:#x}, below {floor:#x}",
                slot.offset
            )),
            None => Err("the partition table has no ota_0 slot".to_string()),
        },
    }
}

/// Every check, in the order they read best: the reader (when one is
/// connected), the layout, the firmware. `table` is where the firmware goes.
pub fn checks(
    profile: &Profile,
    firmware: &Firmware,
    table: &Table,
    reader: Option<&Inspection>,
    full: bool,
) -> Vec<Check> {
    let mut found = Vec::new();
    if let Some(reader) = reader {
        reader_checks(profile, table, reader, &mut found);
    }
    if let Some(layout) = profile.layout {
        found.push(Check::new(
            matches_layout(table, layout),
            format!(
                "the partition table is the {}'s stock layout, entry for entry",
                profile.board.name()
            ),
        ));
    }
    if let (Writes::AppOnly { .. }, Some(reader)) = (profile.writes, reader) {
        let target = table.ota_0().map(|slot| slot.name.as_str());
        let booted = reader.booted.as_ref().map(|(slot, _)| slot.as_str());
        found.push(Check::new(
            booted.is_some() && booted == target,
            format!(
                "the reader boots {}, the slot the firmware goes to",
                booted.unwrap_or("nothing dsn can tell")
            ),
        ));
    }
    firmware_checks(profile, firmware, table, full, &mut found);
    if let Some(header) = reader.and_then(|reader| reader.bootloader_header) {
        found.push(flash_settings(&firmware.app, header));
    }
    found
}

fn reader_checks(profile: &Profile, table: &Table, reader: &Inspection, found: &mut Vec<Check>) {
    let info = &reader.info;
    let chip = profile.chip;
    found.push(Check::new(
        info.chip == chip.name(),
        format!(
            "the reader is an {}; --board {} is an {}",
            info.chip,
            profile.board.name(),
            chip.name()
        ),
    ));
    match info.security {
        Some(security) => {
            found.push(Check::new(
                !security.secure_boot,
                if security.secure_boot {
                    "secure boot is on: the reader starts only images its maker signed"
                } else {
                    "secure boot is off"
                },
            ));
            found.push(Check::new(
                !security.encrypted(),
                format!(
                    "flash encryption is {} (SPI_BOOT_CRYPT_CNT {:#b})",
                    if security.encrypted() { "on" } else { "off" },
                    security.crypt_count
                ),
            ));
            found.push(Check::new(
                !security.secure_download,
                if security.secure_download {
                    "the loader is in its secure download mode"
                } else {
                    "the loader is in its normal download mode"
                },
            ));
        }
        None => found.push(Check::new(false, "the security eFuses were not read")),
    }
    found.push(Check::new(
        table.end() <= info.flash_bytes,
        format!(
            "the partition table ends at {}, within the reader's {} of flash",
            megabytes(table.end()),
            megabytes(info.flash_bytes)
        ),
    ));
}

fn firmware_checks(
    profile: &Profile,
    firmware: &Firmware,
    table: &Table,
    full: bool,
    found: &mut Vec<Check>,
) {
    let chip = profile.chip;
    found.push(match image::check(&firmware.app, "the firmware", chip) {
        Ok(()) => Check::new(
            true,
            format!("the firmware is built for the {}", chip.name()),
        ),
        Err(problem) => Check::new(false, problem.to_string()),
    });
    if full {
        found.push(match (profile.writes, &firmware.boot) {
            (Writes::AppOnly { .. }, _) => Check::new(
                false,
                format!(
                    "--full is refused: the {}'s bootloader and partition table are its maker's",
                    profile.board.name()
                ),
            ),
            (Writes::Whole, Some(boot)) => {
                match image::check(&boot.bootloader, "the bootloader", chip) {
                    Ok(()) => Check::new(
                        true,
                        format!("the bootloader is built for the {}", chip.name()),
                    ),
                    Err(problem) => Check::new(false, problem.to_string()),
                }
            }
            (Writes::Whole, None) => Check::new(
                false,
                "--full needs the build's bootloader and partition table",
            ),
        });
    }
    match slot(profile, table) {
        Ok(slot) => {
            let size = firmware.app.len() as u64;
            found.push(Check::new(
                size <= u64::from(slot.size),
                format!(
                    "the firmware fits {}: {} of {} bytes ({}%)",
                    slot.name,
                    thousands(size),
                    thousands(u64::from(slot.size)),
                    size * 100 / u64::from(slot.size.max(1))
                ),
            ));
            match profile.writes {
                Writes::Whole => found.push(Check::new(
                    true,
                    "no recovery app of the maker's beside the firmware's slot",
                )),
                Writes::AppOnly { floor } => found.push(Check::new(
                    slot.offset >= floor,
                    format!(
                        "only {} at {:#x} is written: nothing below {floor:#x}, not the boot data",
                        slot.name, slot.offset
                    ),
                )),
            }
        }
        Err(problem) => found.push(Check::new(false, problem)),
    }
}

/// The firmware's flash settings (mode and size: bytes 2 and 3 of its
/// header) beside the bootloader's, which are the ones the chip boots with.
/// A difference is shown, not refused: the bootloader's settings rule.
fn flash_settings(app: &[u8], bootloader: [u8; 4]) -> Check {
    let describe = |mode: u8, size_speed: u8| {
        let mode = match mode {
            0 => "QIO",
            1 => "QOUT",
            2 => "DIO",
            3 => "DOUT",
            _ => "?",
        };
        let size = match size_speed >> 4 {
            0 => "1 MB",
            1 => "2 MB",
            2 => "4 MB",
            3 => "8 MB",
            4 => "16 MB",
            5 => "32 MB",
            _ => "?",
        };
        format!("{mode}, {size}")
    };
    let theirs = describe(bootloader[2], bootloader[3]);
    match app.get(2..4) {
        Some(&[mode, size_speed]) if [mode, size_speed] == bootloader[2..4] => Check::new(
            true,
            format!("the firmware's flash settings match the bootloader's ({theirs})"),
        ),
        Some(&[mode, size_speed]) => Check::new(
            true,
            format!(
                "the firmware says {}, the bootloader {theirs}: the bootloader's are used",
                describe(mode, size_speed)
            ),
        ),
        _ => Check::new(false, "the firmware has no image header"),
    }
}

/// `bytes` in MB (MiB), or KB below one.
pub fn megabytes(bytes: u64) -> String {
    if bytes >= 1 << 20 && bytes.is_multiple_of(1 << 20) {
        format!("{} MB", bytes >> 20)
    } else if bytes >= 1 << 20 {
        let tenths = bytes * 10 / (1 << 20);
        format!("{}.{} MB", tenths / 10, tenths % 10)
    } else {
        format!("{} KB", bytes >> 10)
    }
}

/// `number` with a comma every three digits.
pub fn thousands(number: u64) -> String {
    let digits = number.to_string();
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}
