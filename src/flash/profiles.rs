//! What dsn knows about each reader it flashes: its chip, what may be
//! written on it, and the safeguards it gets.
//!
//! Most readers take CrossPoint's whole layout (`Writes::Whole`): the app
//! by default, the bootloader and table too with `--full`. The BOOX Picco
//! keeps its maker's bootloader, table, boot data and recovery partition,
//! which its maker asked CrossPoint to leave alone (`Writes::AppOnly`):
//! only the app slot is ever written, on a reader whose table is the stock
//! one byte for byte, after a backup of its whole flash and a rehearsal of
//! the write on that backup in eink-qemu.

use crate::emulator::Board;
use crate::flash::checks::ReaderInfo;
use crate::flash::image::Chip;
use crate::flash::partitions::Table;

/// What may be written on a reader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Writes {
    /// The app and the boot data; with `--full` the bootloader and table.
    Whole,
    /// The app alone, never below `floor`, never the boot data.
    AppOnly { floor: u32 },
}

/// One partition as a known layout has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Expected {
    pub name: &'static str,
    pub kind: u8,
    pub subtype: u8,
    pub offset: u32,
    pub size: u32,
}

pub struct Profile {
    pub board: Board,
    pub chip: Chip,
    pub writes: Writes,
    /// The table the reader must have, entry for entry, to be written.
    pub layout: Option<&'static [Expected]>,
    /// A backup of the whole flash before the first write, and a rehearsal
    /// of each write on it in eink-qemu.
    pub guarded: bool,
}

/// The Picco's stock layout, as CrossPoint read it from a retail unit
/// (`partitions_picco.csv` there).
pub const PICCO_LAYOUT: [Expected; 6] = [
    Expected {
        name: "nvs",
        kind: 1,
        subtype: 0x02,
        offset: 0x9000,
        size: 0xC000,
    },
    Expected {
        name: "otadata",
        kind: 1,
        subtype: 0x00,
        offset: 0x15000,
        size: 0x2000,
    },
    Expected {
        name: "safeboot",
        kind: 0,
        subtype: 0x00,
        offset: 0x20000,
        size: 0xC_0000,
    },
    Expected {
        name: "app",
        kind: 0,
        subtype: 0x10,
        offset: 0xE_0000,
        size: 0xE7_0000,
    },
    Expected {
        name: "spiffs",
        kind: 1,
        subtype: 0x82,
        offset: 0xF5_0000,
        size: 0x8_0000,
    },
    Expected {
        name: "coredump",
        kind: 1,
        subtype: 0x03,
        offset: 0xFD_0000,
        size: 0x1_0000,
    },
];

/// Where the Picco's app slot starts: nothing below it is ever written.
pub const PICCO_FLOOR: u32 = 0xE_0000;

impl Profile {
    pub fn of(board: Board) -> Profile {
        let chip = Chip::of(board);
        match board {
            Board::Picco => Profile {
                board,
                chip,
                writes: Writes::AppOnly { floor: PICCO_FLOOR },
                layout: Some(&PICCO_LAYOUT),
                guarded: true,
            },
            _ => Profile {
                board,
                chip,
                writes: Writes::Whole,
                layout: None,
                guarded: false,
            },
        }
    }
}

/// Whether `table` is `layout`, entry for entry (names, types, offsets and
/// sizes; nothing more, nothing less).
pub fn matches_layout(table: &Table, layout: &[Expected]) -> bool {
    table.partitions.len() == layout.len()
        && table
            .partitions
            .iter()
            .zip(layout)
            .all(|(partition, expected)| {
                partition.name == expected.name
                    && partition.kind == expected.kind
                    && partition.subtype == expected.subtype
                    && partition.offset == expected.offset
                    && partition.size == expected.size
            })
}

/// Which board a reader looks like, from its chip and partition table: the
/// Picco by its stock layout; the others share CrossPoint's layout per chip.
pub fn guess(info: &ReaderInfo, table: Option<&Table>) -> String {
    let picco = table.is_some_and(|table| matches_layout(table, &PICCO_LAYOUT));
    match info.chip.as_str() {
        "ESP32-S3" if picco => "a BOOX Picco: --board picco".to_string(),
        "ESP32-S3" => {
            "an ESP32-S3 reader: X4 Pro, EEGO A4 or Sticky (--board x4pro, eego_a4, sticky)"
                .to_string()
        }
        "ESP32-C3" => "an ESP32-C3 reader: X3 or X4 (--board x3, x4)".to_string(),
        other => format!("an {other} board dsn has no reader profile for"),
    }
}
