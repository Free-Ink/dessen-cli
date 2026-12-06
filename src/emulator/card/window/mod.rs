//! A partition seen as a disk of its own: fatfs reads and writes the FAT32
//! volume through this window onto the card's bytes.

use std::io::{self, Read, Seek, SeekFrom, Write};

pub struct PartitionWindow<Storage> {
    storage: Storage,
    start: u64,
    length: u64,
    position: u64,
}

impl<Storage: Seek> PartitionWindow<Storage> {
    pub fn new(storage: Storage, start: u64, length: u64) -> Self {
        Self {
            storage,
            start,
            length,
            position: 0,
        }
    }

    /// How many of `wanted` bytes lie inside the window, after seeking the
    /// storage to the current position.
    fn prepare(&mut self, wanted: usize) -> io::Result<usize> {
        let remaining = self.length.saturating_sub(self.position);
        let allowed = usize::try_from(remaining).map_or(wanted, |remaining| remaining.min(wanted));
        if allowed > 0 {
            self.storage
                .seek(SeekFrom::Start(self.start + self.position))?;
        }
        Ok(allowed)
    }
}

impl<Storage: Read + Seek> Read for PartitionWindow<Storage> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let allowed = self.prepare(buffer.len())?;
        if allowed == 0 {
            return Ok(0);
        }
        let count = self.storage.read(&mut buffer[..allowed])?;
        self.position += count as u64;
        Ok(count)
    }
}

impl<Storage: Write + Seek> Write for PartitionWindow<Storage> {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        let allowed = self.prepare(buffer.len())?;
        if allowed == 0 && !buffer.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::WriteZero,
                "past the end of the partition",
            ));
        }
        let count = self.storage.write(&buffer[..allowed])?;
        self.position += count as u64;
        Ok(count)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.storage.flush()
    }
}

impl<Storage> Seek for PartitionWindow<Storage> {
    fn seek(&mut self, target: SeekFrom) -> io::Result<u64> {
        let (base, delta) = match target {
            SeekFrom::Start(offset) => {
                self.position = offset;
                return Ok(offset);
            }
            SeekFrom::End(delta) => (self.length, delta),
            SeekFrom::Current(delta) => (self.position, delta),
        };
        self.position = base.checked_add_signed(delta).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "seek before the partition")
        })?;
        Ok(self.position)
    }
}

#[cfg(test)]
mod tests;
