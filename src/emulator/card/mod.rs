//! SD card images for eink-qemu: MBR + FAT32, made blank (as mksd.py makes
//! them) or from a copy of a user's card, holding the files put on them.
//!
//! The same card, files and calls always write the same bytes: files go on
//! in path order and every timestamp is 1980-01-01.

pub mod card_path;
pub mod clock;
pub mod error;
pub mod format;
pub mod geometry;
pub mod home_app;
pub mod mbr;
pub mod volume;
pub mod window;

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use crate::emulator::card::card_path::CardPath;
use crate::emulator::card::error::CardError;
use crate::emulator::card::geometry::{Geometry, PARTITION_FIRST_SECTOR};
use crate::emulator::card::home_app::{SETTINGS_PATH, with_home_app};
use crate::emulator::card::mbr::Partition;

/// A card to write: where it starts from and the files to put on it.
#[derive(Debug)]
pub struct Card {
    base: Base,
    files: BTreeMap<Vec<String>, PendingFile>,
}

#[derive(Debug)]
enum Base {
    Blank(Geometry),
    Image { path: PathBuf, partition: Partition },
}

#[derive(Debug)]
struct PendingFile {
    path: CardPath,
    contents: Contents,
}

#[derive(Debug)]
enum Contents {
    HostFile(PathBuf),
    Bytes(Vec<u8>),
}

impl Card {
    /// An empty card of `size_mib` (34 MiB up; [`DEFAULT_SIZE_MIB`] is the
    /// web page's own blank card).
    ///
    /// # Errors
    ///
    /// [`CardError::UnsupportedSize`] for a size FAT32 cannot fill.
    pub fn blank(size_mib: u32) -> Result<Self, CardError> {
        let geometry =
            Geometry::for_size(size_mib).ok_or(CardError::UnsupportedSize { size_mib })?;
        Ok(Self::starting_from(Base::Blank(geometry)))
    }

    /// A copy of the card image at `path` (left untouched): its first FAT32
    /// partition, found through the MBR, gets the files.
    ///
    /// # Errors
    ///
    /// The image cannot be read, or holds no FAT32 partition.
    pub fn from_image(path: &Path) -> Result<Self, CardError> {
        let mut image = File::open(path)?;
        let mut first_sector = [0_u8; mbr::SECTOR_LENGTH];
        image.read_exact(&mut first_sector)?;
        let partition = mbr::find_fat32(&first_sector)?;
        let image_length = image.metadata()?.len();
        if partition.start_byte() + partition.length_bytes() > image_length {
            return Err(CardError::NoFat32Partition);
        }
        let volume = volume::mount(image, partition)?;
        if volume.fat_type() != fatfs::FatType::Fat32 {
            return Err(CardError::NoFat32Partition);
        }
        Ok(Self::starting_from(Base::Image {
            path: path.to_owned(),
            partition,
        }))
    }

    fn starting_from(base: Base) -> Self {
        Self {
            base,
            files: BTreeMap::new(),
        }
    }

    /// Puts the host file `host_file` on the card at `card_path` (like
    /// `/plugins/hello/app.bin`), making its folders. It is read when the card
    /// is written.
    ///
    /// # Errors
    ///
    /// `host_file` is not a file, or `card_path` not a card path.
    pub fn put(&mut self, host_file: &Path, card_path: &str) -> Result<(), CardError> {
        if !fs::metadata(host_file)?.is_file() {
            return Err(CardError::Io(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{} is not a file", host_file.display()),
            )));
        }
        self.add(card_path, Contents::HostFile(host_file.to_owned()))
    }

    /// Puts `bytes` on the card at `card_path`.
    ///
    /// # Errors
    ///
    /// `card_path` is not a card path.
    pub fn put_bytes(&mut self, bytes: Vec<u8>, card_path: &str) -> Result<(), CardError> {
        self.add(card_path, Contents::Bytes(bytes))
    }

    fn add(&mut self, card_path: &str, contents: Contents) -> Result<(), CardError> {
        let path = CardPath::parse(card_path)?;
        self.files
            .insert(path.key(), PendingFile { path, contents });
        Ok(())
    }

    /// The file at `card_path` as the written card will hold it: one put on
    /// it, else the source image's, else `None`.
    ///
    /// # Errors
    ///
    /// `card_path` is not a card path, or the file cannot be read.
    pub fn read(&self, card_path: &str) -> Result<Option<Vec<u8>>, CardError> {
        let path = CardPath::parse(card_path)?;
        if let Some(pending) = self.files.get(&path.key()) {
            return Ok(Some(pending.contents.bytes()?));
        }
        match &self.base {
            Base::Blank(_) => Ok(None),
            Base::Image {
                path: image,
                partition,
            } => {
                let volume = volume::mount(File::open(image)?, *partition)?;
                Ok(volume::read_file(&volume, &path)?)
            }
        }
    }

    /// Makes `app_path` the app CrossPoint opens at boot (and turns plugins
    /// on), keeping the card's other settings.
    ///
    /// # Errors
    ///
    /// `app_path` is not a card path, or the card's settings are not JSON.
    pub fn set_home_app(&mut self, app_path: &str) -> Result<(), CardError> {
        CardPath::parse(app_path)?;
        let settings = self.read(SETTINGS_PATH)?;
        let merged = with_home_app(settings.as_deref(), app_path)?;
        self.put_bytes(merged, SETTINGS_PATH)
    }

    /// Writes the card image to `destination`, replacing it only once the
    /// whole image is written.
    ///
    /// # Errors
    ///
    /// `destination` is the source image, or writing fails (no file is left).
    pub fn write_to(&self, destination: &Path) -> Result<(), CardError> {
        if let Base::Image { path, .. } = &self.base
            && is_same_file(path, destination)?
        {
            return Err(CardError::DestinationIsSource);
        }
        let mut partial = destination.as_os_str().to_owned();
        partial.push(".partial");
        let partial = PathBuf::from(partial);
        match self.write_image(&partial) {
            Ok(()) => Ok(fs::rename(&partial, destination)?),
            Err(error) => {
                // The partial image is useless; the error says why.
                let _ = fs::remove_file(&partial);
                Err(error)
            }
        }
    }

    fn write_image(&self, path: &Path) -> Result<(), CardError> {
        let (image, partition) = match &self.base {
            Base::Blank(geometry) => (blank_image(path, *geometry)?, blank_partition(*geometry)),
            Base::Image {
                path: source,
                partition,
            } => {
                // A clone on APFS: instant, and no more disk than the changes.
                fs::copy(source, path)?;
                let image = OpenOptions::new().read(true).write(true).open(path)?;
                (image, *partition)
            }
        };
        let volume = volume::mount(image, partition)?;
        for pending in self.files.values() {
            let mut contents = pending.contents.open()?;
            volume::write_file(&volume, &pending.path, &mut contents)?;
        }
        volume.unmount()?;
        Ok(())
    }
}

impl Contents {
    fn open(&self) -> io::Result<Box<dyn Read + '_>> {
        Ok(match self {
            Self::HostFile(path) => Box::new(File::open(path)?),
            Self::Bytes(bytes) => Box::new(bytes.as_slice()),
        })
    }

    fn bytes(&self) -> io::Result<Vec<u8>> {
        match self {
            Self::HostFile(path) => fs::read(path),
            Self::Bytes(bytes) => Ok(bytes.clone()),
        }
    }
}

fn blank_partition(geometry: Geometry) -> Partition {
    Partition {
        first_sector: PARTITION_FIRST_SECTOR,
        sector_count: geometry.partition_sectors(),
    }
}

/// A sparse file of the card's size with its MBR and a formatted partition.
fn blank_image(path: &Path, geometry: Geometry) -> Result<File, CardError> {
    let mut image = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)?;
    image.set_len(geometry.total_bytes())?;
    let partition = blank_partition(geometry);
    image.write_all(&mbr::encode(partition))?;
    let mut window =
        window::PartitionWindow::new(&mut image, partition.start_byte(), partition.length_bytes());
    format::format(&mut window, geometry)?;
    Ok(image)
}

fn is_same_file(source: &Path, destination: &Path) -> io::Result<bool> {
    if !destination.exists() {
        return Ok(false);
    }
    Ok(fs::canonicalize(source)? == fs::canonicalize(destination)?)
}

#[cfg(test)]
mod tests;
