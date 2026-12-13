//! The 16 bytes at the start of an image.

use anyhow::{Result, ensure};
/// "DSN1", little-endian: the first word of every image.
pub const MAGIC: u32 = 0x314e_5344;

/// The bit of the `api_version` word that says the image uses compressed
/// (RV32C) instructions: dessen's `DSN_IMAGE_RVC`.
pub const COMPRESSED: u32 = 0x8000_0000;

const HEADER_SIZE: usize = 16;

/// The 16 bytes at the start of an image (dessen's `sdk/crt0.S`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    /// The memory the app asks the VM for: code, data, heap and stack.
    pub memory_size: u32,
    pub entry: u32,
    /// The `DSN_API_VERSION` the app was built against.
    pub api_version: u32,
    /// Built for RV32IMC: a VM without compressed instructions refuses it.
    pub compressed: bool,
}

impl Header {
    /// The instruction set, as the reports name it.
    pub fn instruction_set(&self) -> &'static str {
        instruction_set(self.compressed)
    }
}

/// `RV32IMC` or `RV32IM`.
pub fn instruction_set(compressed: bool) -> &'static str {
    if compressed { "RV32IMC" } else { "RV32IM" }
}

impl Header {
    pub fn read(image: &[u8]) -> Result<Header> {
        ensure!(
            image.len() >= HEADER_SIZE,
            "{} bytes is too short for a dessen image's header",
            image.len()
        );
        let word = |index: usize| {
            let start = index * 4;
            u32::from_le_bytes([
                image[start],
                image[start + 1],
                image[start + 2],
                image[start + 3],
            ])
        };
        ensure!(
            word(0) == MAGIC,
            "not a dessen image: it does not start with DSN1"
        );
        Ok(Header {
            memory_size: word(1),
            entry: word(2),
            api_version: word(3) & !COMPRESSED,
            compressed: word(3) & COMPRESSED != 0,
        })
    }
}
