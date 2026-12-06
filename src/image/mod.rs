//! A dessen app image (`app.bin`): the bytes the VM loads at address 0, cut
//! from the app's ELF, and the header at their start.

pub mod elf;
pub mod flatten;
pub mod header;

#[cfg(test)]
mod tests;
