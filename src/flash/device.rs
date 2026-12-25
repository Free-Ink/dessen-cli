//! The reader on USB, through espflash: found by Espressif's USB vendor ID,
//! put into its ROM loader (as `pio run -t upload` does), read, checked
//! and written.

use std::borrow::Cow;
use std::io::Write;

use anyhow::{Context, Result, anyhow, bail};
use espflash::connection::{Connection, ResetAfterOperation, ResetBeforeOperation};
use espflash::flasher::Flasher;
use espflash::image_format::Segment as EspSegment;
use espflash::target::{ProgressCallbacks, efuse};
use serialport::{FlowControl, SerialPortInfo, SerialPortType, UsbPortInfo};

use crate::flash::checks::{Inspection, ReaderInfo, Security};
use crate::flash::image::{AppDescription, MAGIC, chip_label, stored_length};
use crate::flash::partitions::{KIND_APP, TABLE_OFFSET, TABLE_SIZE, Table};
use crate::flash::{BOOTLOADER_OFFSET, Segment};

/// Espressif's USB vendor ID: the C3's and the S3's own USB port.
const ESPRESSIF: u16 = 0x303A;

/// Every Espressif device on USB (on macOS, its `/dev/cu.*` port).
pub fn readers_on_usb() -> Result<Vec<SerialPortInfo>> {
    let ports = serialport::available_ports().context("cannot list the serial ports")?;
    Ok(ports
        .into_iter()
        .filter(
            |port| matches!(&port.port_type, SerialPortType::UsbPort(usb) if usb.vid == ESPRESSIF),
        )
        // macOS lists each port twice; /dev/cu.* is the one to open.
        .filter(|port| !port.port_name.starts_with("/dev/tty."))
        .collect())
}

/// `named`, as a port.
pub fn named_port(name: &str) -> Result<SerialPortInfo> {
    let ports = serialport::available_ports().context("cannot list the serial ports")?;
    Ok(ports
        .into_iter()
        .find(|port| port.port_name == name)
        .unwrap_or_else(|| SerialPortInfo {
            port_name: name.to_string(),
            port_type: SerialPortType::Unknown,
        }))
}

/// The port to use: `named`, else the one Espressif device on USB.
pub fn find_port(named: Option<&str>) -> Result<SerialPortInfo> {
    if let Some(name) = named {
        return named_port(name);
    }
    let readers = readers_on_usb()?;
    match readers.as_slice() {
        [] => bail!("{NO_READER}"),
        [one] => Ok(one.clone()),
        several => bail!(
            "{} readers on USB: name one with --port ({})",
            several.len(),
            several
                .iter()
                .map(|port| port.port_name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// The port of the reader once it is on USB (`named`, else the one
/// Espressif device): waits for it, saying so once.
pub fn wait_for_reader(named: Option<&str>, waiting: &str) -> Result<String> {
    let mut said = false;
    loop {
        let found = match named {
            Some(name) => serialport::available_ports()
                .context("cannot list the serial ports")?
                .into_iter()
                .any(|port| port.port_name == name)
                .then(|| name.to_string()),
            None => match readers_on_usb()?.as_slice() {
                [] => None,
                [one] => Some(one.port_name.clone()),
                _ => return find_port(None).map(|port| port.port_name),
            },
        };
        if let Some(port) = found {
            return Ok(port);
        }
        if !said {
            println!("{waiting}");
            said = true;
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
}

pub const NO_READER: &str = "no reader on USB: plug it in with a data cable, wake it (press a \
                             key), and try again; or name its port with --port";

/// A reader in its ROM loader, with espflash's stub running.
pub struct Reader {
    flasher: Flasher,
    port: String,
}

impl Reader {
    /// Connects to the reader on `port`: its ROM loader, then espflash's
    /// stub. Nothing is checked yet: [`inspect`] says what the checks need.
    ///
    /// [`inspect`]: Reader::inspect
    pub fn connect(port: &SerialPortInfo) -> Result<Reader> {
        let serial = serialport::new(&port.port_name, 115_200)
            .flow_control(FlowControl::None)
            .open_native()
            .with_context(|| format!("cannot open {}", port.port_name))?;
        let usb = match &port.port_type {
            SerialPortType::UsbPort(usb) => usb.clone(),
            _ => UsbPortInfo {
                vid: 0,
                pid: 0,
                serial_number: None,
                manufacturer: None,
                product: None,
            },
        };
        let connection = Connection::new(
            serial,
            usb,
            ResetAfterOperation::HardReset,
            ResetBeforeOperation::DefaultReset,
            115_200,
        );
        let flasher = Flasher::connect(connection, true, true, false, None, None)
            .map_err(|problem| anyhow!("{problem}"))
            .with_context(|| {
                format!(
                    "cannot reach the reader's loader on {}: if the reader is asleep, wake it \
                     (press a key) and try again",
                    port.port_name
                )
            })?;
        Ok(Reader {
            flasher,
            port: port.port_name.clone(),
        })
    }

    /// What the reader says about itself, and its security eFuses: secure
    /// boot runs only signed images, flash encryption expects encrypted
    /// ones, so an image written over either may never start again; the
    /// secure download mode reads nothing back.
    pub fn info(&mut self) -> Result<ReaderInfo> {
        let found = self.flasher.chip();
        let fields = match found {
            espflash::target::Chip::Esp32c3 => Some((
                efuse::esp32c3::SECURE_BOOT_EN,
                efuse::esp32c3::SPI_BOOT_CRYPT_CNT,
                efuse::esp32c3::ENABLE_SECURITY_DOWNLOAD,
            )),
            espflash::target::Chip::Esp32s3 => Some((
                efuse::esp32s3::SECURE_BOOT_EN,
                efuse::esp32s3::SPI_BOOT_CRYPT_CNT,
                efuse::esp32s3::ENABLE_SECURITY_DOWNLOAD,
            )),
            _ => None,
        };
        let security = match fields {
            Some((secure_boot, crypt_count, secure_download)) => {
                let mut read = |field: efuse::EfuseField| {
                    found
                        .read_efuse_le::<u32>(self.flasher.connection(), field)
                        .map_err(|problem| anyhow!("{problem}"))
                        .context("cannot read the reader's security eFuses")
                };
                Some(Security {
                    secure_boot: read(secure_boot)? != 0,
                    crypt_count: read(crypt_count)?,
                    secure_download: read(secure_download)? != 0,
                })
            }
            None => None,
        };
        let device = self
            .flasher
            .device_info()
            .map_err(|problem| anyhow!("{problem}"))
            .context("cannot read what the reader is")?;
        Ok(ReaderInfo {
            chip: chip_label(&found.to_string()),
            revision: device.revision,
            features: device.features,
            crystal: device.crystal_frequency.to_string(),
            flash_bytes: u64::from(device.flash_size.size()),
            mac: device.mac_address,
            security,
        })
    }

    /// Everything dsn reads before it writes: what the reader is, its
    /// partition table, the app it boots, its bootloader's header.
    pub fn inspect(&mut self) -> Result<Inspection> {
        let info = self.info()?;
        let (table, table_problem) = match self.table() {
            Ok(table) => (Some(table), None),
            Err(problem) => (None, Some(format!("{problem:#}"))),
        };
        let booted = match &table {
            Some(table) => self.booted(table)?,
            None => None,
        };
        let head = self.read(BOOTLOADER_OFFSET, 0x1000)?;
        let bootloader_header = match head.get(..4) {
            Some(&[MAGIC, segments, mode, size_speed]) => Some([MAGIC, segments, mode, size_speed]),
            _ => None,
        };
        let mut stored = Vec::new();
        for slot in table.iter().flat_map(|table| &table.partitions) {
            if slot.kind != KIND_APP {
                continue;
            }
            let (start, size) = (slot.offset, slot.size);
            let length = stored_length(
                |offset, length| self.read(start + offset, length).ok(),
                size,
            );
            if let Some(length) = length {
                stored.push((start, length));
            }
        }
        Ok(Inspection {
            stored,
            port: self.port.clone(),
            info,
            table,
            table_problem,
            booted,
            bootloader_header,
        })
    }

    /// The MD5 the reader computes of `size` bytes of its flash from `offset`.
    pub fn md5(&mut self, offset: u32, size: u32) -> Result<[u8; 16]> {
        self.flasher
            .checksum_md5(offset, size)
            .map(u128::to_be_bytes)
            .map_err(|problem| anyhow!("{problem}"))
            .with_context(|| format!("cannot have the reader check its flash at {offset:#x}"))
    }

    /// All `size` bytes from `offset`, a megabyte at a time, counting up.
    pub fn read_all(&mut self, offset: u32, size: u32) -> Result<Vec<u8>> {
        const STEP: u32 = 1 << 20;
        let mut bytes = Vec::with_capacity(size as usize);
        let mut done = 0;
        while done < size {
            let step = STEP.min(size - done);
            bytes.extend(self.read(offset + done, step)?);
            done += step;
            print!(
                "\r  read {:3}%",
                u64::from(done) * 100 / u64::from(size.max(1))
            );
            let _ = std::io::stdout().flush();
        }
        println!();
        Ok(bytes)
    }

    /// `size` bytes of the reader's flash from `offset`, read through a file
    /// of dsn's own.
    pub fn read(&mut self, offset: u32, size: u32) -> Result<Vec<u8>> {
        let scratch =
            std::env::temp_dir().join(format!("dsn-read-{}-{offset:x}.bin", std::process::id()));
        let read = self
            .flasher
            .read_flash(offset, size, 0x1000, 64, scratch.clone())
            .map_err(|problem| anyhow!("{problem}"))
            .with_context(|| format!("cannot read the reader's flash at {offset:#x}"))
            .and_then(|()| {
                std::fs::read(&scratch)
                    .with_context(|| format!("cannot read {}", scratch.display()))
            });
        let _ = std::fs::remove_file(&scratch);
        read
    }

    /// The app the reader boots under `table`, and what it says it is.
    pub fn booted(&mut self, table: &Table) -> Result<Option<(String, Option<AppDescription>)>> {
        let otadata = match table.otadata() {
            Some(partition) => self.read(partition.offset, partition.size)?,
            None => Vec::new(),
        };
        let Some(slot) = table.booted(&otadata) else {
            return Ok(None);
        };
        let (name, offset) = (slot.name.clone(), slot.offset);
        let head = self.read(offset, 0x1000)?;
        Ok(Some((name, AppDescription::read(&head))))
    }

    /// The reader's own partition table.
    pub fn table(&mut self) -> Result<Table> {
        let bytes = self.read(TABLE_OFFSET, u32::try_from(TABLE_SIZE)?)?;
        Table::parse(&bytes).context("the reader's partition table")
    }

    /// Restarts the reader into its firmware, with nothing written.
    pub fn restart(&mut self) -> Result<()> {
        let chip = self.flasher.chip();
        self.flasher
            .connection()
            .reset_after(true, chip)
            .map_err(|problem| anyhow!("{problem}"))
            .context("cannot restart the reader: unplug it, or press its reset")
    }

    /// Writes every segment, checks each, and restarts the reader.
    pub fn write(&mut self, segments: &[Segment]) -> Result<()> {
        let segments: Vec<EspSegment<'_>> = segments
            .iter()
            .map(|segment| EspSegment {
                addr: segment.address,
                data: Cow::Borrowed(&segment.bytes),
            })
            .collect();
        self.flasher
            .write_bins_to_flash(&segments, &mut Progress::default())
            .map_err(|problem| anyhow!("{problem}"))
            .context("the write did not finish: run dsn flash again (the reader's loader is in ROM, so it can always be written again)")
    }
}

/// One line per region, counting up in place.
#[derive(Default)]
struct Progress {
    address: u32,
    total: usize,
}

impl ProgressCallbacks for Progress {
    fn init(&mut self, address: u32, total: usize) {
        self.address = address;
        self.total = total.max(1);
    }

    fn update(&mut self, current: usize) {
        print!(
            "\r  {:#08x}  {:3}%",
            self.address,
            current.min(self.total) * 100 / self.total
        );
        let _ = std::io::stdout().flush();
    }

    fn verifying(&mut self) {
        print!("  checking");
        let _ = std::io::stdout().flush();
    }

    fn finish(&mut self, skipped: bool) {
        let note = if skipped { "already there" } else { "written" };
        println!("\r  {:#08x}  {note}          ", self.address);
    }
}
