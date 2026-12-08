//! Just enough of ELF to read a dessen app: the sections, segments and
//! symbols of a 32-bit little-endian RISC-V executable.

use anyhow::{Context, Result, ensure};

mod reader;
mod tables;

use crate::image::elf::reader::Reader;
use crate::image::elf::tables::{read_sections, read_segments, read_symbols, to_index};

const MAGIC: &[u8; 4] = b"\x7fELF";

const CLASS_32: u8 = 1;

const LITTLE_ENDIAN: u8 = 1;

const MACHINE_RISCV: u16 = 0xf3;

const SECTION_HEADER_SIZE: usize = 40;

const PROGRAM_HEADER_SIZE: usize = 32;

const SYMBOL_SIZE: usize = 16;

const SECTION_SYMBOL_TABLE: u32 = 2;

const SECTION_NO_BITS: u32 = 8;

const SECTION_FLAG_ALLOCATED: u32 = 0x2;

const SEGMENT_LOAD: u32 = 1;

const SYMBOL_OBJECT: u8 = 1;

const SYMBOL_FUNCTION: u8 = 2;

/// An app's ELF, read whole.
pub struct Elf {
    pub sections: Vec<Section>,
    pub segments: Vec<Segment>,
    pub symbols: Vec<Symbol>,
    bytes: Vec<u8>,
}

pub struct Section {
    pub name: String,
    kind: u32,
    flags: u32,
    pub address: u32,
    offset: u32,
    pub size: u32,
    /// For the symbol table: the section that holds its names.
    link: u32,
}

impl Section {
    /// Whether the section takes memory when the app runs.
    pub fn is_allocated(&self) -> bool {
        self.flags & SECTION_FLAG_ALLOCATED != 0
    }

    /// Whether the file holds its bytes (`.bss` takes memory but has none).
    pub fn has_contents(&self) -> bool {
        self.kind != SECTION_NO_BITS
    }
}

pub struct Segment {
    kind: u32,
    offset: u32,
    physical_address: u32,
    file_size: u32,
}

impl Segment {
    pub fn is_load(&self) -> bool {
        self.kind == SEGMENT_LOAD
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SymbolKind {
    Function,
    Object,
    Other,
}

pub struct Symbol {
    /// The name as linked: mangled, for Rust.
    pub name: String,
    pub value: u32,
    pub size: u32,
    pub kind: SymbolKind,
}

impl Elf {
    pub fn read(path: &std::path::Path) -> Result<Elf> {
        let bytes =
            std::fs::read(path).with_context(|| format!("cannot read {}", path.display()))?;
        Elf::parse(bytes).with_context(|| format!("{} is not a dessen app's ELF", path.display()))
    }

    pub fn parse(bytes: Vec<u8>) -> Result<Elf> {
        let reader = Reader(&bytes);
        ensure!(reader.slice(0, 4)? == MAGIC, "no ELF magic number");
        ensure!(reader.byte(4)? == CLASS_32, "not a 32-bit ELF");
        ensure!(reader.byte(5)? == LITTLE_ENDIAN, "not a little-endian ELF");
        ensure!(reader.half(18)? == MACHINE_RISCV, "not a RISC-V ELF");
        let segments = read_segments(&reader)?;
        let sections = read_sections(&reader)?;
        let symbols = read_symbols(&reader, &sections)?;
        Ok(Elf {
            sections,
            segments,
            symbols,
            bytes,
        })
    }

    /// The whole file, as read.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn section(&self, name: &str) -> Option<&Section> {
        self.sections.iter().find(|section| section.name == name)
    }

    /// The bytes the file holds for a section (none for `.bss`).
    pub fn contents(&self, section: &Section) -> Result<&[u8]> {
        if !section.has_contents() {
            return Ok(&[]);
        }
        Reader(&self.bytes).slice(to_index(section.offset), to_index(section.size))
    }

    /// The load address of a section: where it sits in the image, which is
    /// its address unless a segment loads it somewhere else.
    pub fn load_address(&self, section: &Section) -> u32 {
        let parent = self.segments.iter().find(|segment| {
            segment.is_load()
                && section.offset >= segment.offset
                && section.offset + section.size <= segment.offset + segment.file_size
        });
        match parent {
            Some(segment) => section.offset - segment.offset + segment.physical_address,
            None => section.address,
        }
    }
}

#[cfg(test)]
mod tests;
