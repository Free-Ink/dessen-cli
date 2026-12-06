//! The FAT32 volume of a card image: reading a file from it and writing one
//! onto it.

use std::fs::File;
use std::io::{self, Read, Write};

use fatfs::{FileSystem, FsOptions, StdIoWrapper};

use crate::emulator::card::card_path::CardPath;
use crate::emulator::card::clock::FixedClock;
use crate::emulator::card::mbr::Partition;
use crate::emulator::card::window::PartitionWindow;

pub type Volume = FileSystem<StdIoWrapper<PartitionWindow<File>>, FixedClock>;

pub fn mount(image: File, partition: Partition) -> io::Result<Volume> {
    let window = PartitionWindow::new(image, partition.start_byte(), partition.length_bytes());
    Ok(FileSystem::new(
        window,
        FsOptions::new().time_provider(FixedClock),
    )?)
}

/// The file at `path`, or `None` when it (or a folder above it) is missing.
pub fn read_file(volume: &Volume, path: &CardPath) -> io::Result<Option<Vec<u8>>> {
    match volume.root_dir().open_file(&path.relative()) {
        Ok(mut file) => {
            let mut bytes = Vec::new();
            file.read_to_end(&mut bytes)?;
            Ok(Some(bytes))
        }
        Err(fatfs::Error::NotFound) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

/// Writes `contents` to `path`, making the folders above it and replacing a
/// file already there.
pub fn write_file(volume: &Volume, path: &CardPath, contents: &mut dyn Read) -> io::Result<()> {
    let root = volume.root_dir();
    for folder in path.folders() {
        root.create_dir(&folder)?;
    }
    let mut file = root.create_file(&path.relative())?;
    file.truncate()?;
    io::copy(contents, &mut file)?;
    file.flush()
}
