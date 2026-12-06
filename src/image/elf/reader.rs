//! Little-endian numbers and names at offsets of the file, checked.

use anyhow::{Context, Result};

/// Little-endian reads that fail, rather than panic, past the end.
pub(super) struct Reader<'bytes>(pub(super) &'bytes [u8]);

impl<'bytes> Reader<'bytes> {
    pub(super) fn slice(&self, start: usize, length: usize) -> Result<&'bytes [u8]> {
        start
            .checked_add(length)
            .and_then(|end| self.0.get(start..end))
            .with_context(|| format!("{length} bytes at {start} are past the end of the file"))
    }

    pub(super) fn byte(&self, offset: usize) -> Result<u8> {
        Ok(self.slice(offset, 1)?[0])
    }

    pub(super) fn half(&self, offset: usize) -> Result<u16> {
        let bytes = self.slice(offset, 2)?;
        Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
    }

    pub(super) fn word(&self, offset: usize) -> Result<u32> {
        let bytes = self.slice(offset, 4)?;
        Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    /// A NUL-terminated string from a string table.
    pub(super) fn text(&self, offset: usize) -> Result<String> {
        let rest = self
            .0
            .get(offset..)
            .context("a name is past the end of the file")?;
        let length = rest
            .iter()
            .position(|&byte| byte == 0)
            .unwrap_or(rest.len());
        Ok(String::from_utf8_lossy(&rest[..length]).into_owned())
    }
}
