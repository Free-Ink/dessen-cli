//! The ELF's tables: program headers, section headers and the symbol table.

use anyhow::{Result, bail};

use crate::image::elf::reader::Reader;
use crate::image::elf::{
    PROGRAM_HEADER_SIZE, SECTION_HEADER_SIZE, SECTION_SYMBOL_TABLE, SYMBOL_FUNCTION, SYMBOL_OBJECT,
    SYMBOL_SIZE, Section, Segment, Symbol, SymbolKind,
};

pub(super) fn read_segments(reader: &Reader) -> Result<Vec<Segment>> {
    let table = to_index(reader.word(28)?);
    let count = usize::from(reader.half(44)?);
    (0..count)
        .map(|index| {
            let entry = table + index * PROGRAM_HEADER_SIZE;
            Ok(Segment {
                kind: reader.word(entry)?,
                offset: reader.word(entry + 4)?,
                physical_address: reader.word(entry + 12)?,
                file_size: reader.word(entry + 16)?,
            })
        })
        .collect()
}

pub(super) fn read_sections(reader: &Reader) -> Result<Vec<Section>> {
    let table = to_index(reader.word(32)?);
    let count = usize::from(reader.half(48)?);
    let mut name_offsets = Vec::with_capacity(count);
    let mut sections = (0..count)
        .map(|index| {
            let entry = table + index * SECTION_HEADER_SIZE;
            name_offsets.push(to_index(reader.word(entry)?));
            Ok(Section {
                name: String::new(),
                kind: reader.word(entry + 4)?,
                flags: reader.word(entry + 8)?,
                address: reader.word(entry + 12)?,
                offset: reader.word(entry + 16)?,
                size: reader.word(entry + 20)?,
                link: reader.word(entry + 24)?,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let names_index = usize::from(reader.half(50)?);
    let Some(names) = sections.get(names_index) else {
        bail!("the section names' index is past the section table");
    };
    let names_offset = to_index(names.offset);
    for (section, name_offset) in sections.iter_mut().zip(name_offsets) {
        section.name = reader.text(names_offset + name_offset)?;
    }
    Ok(sections)
}

pub(super) fn read_symbols(reader: &Reader, sections: &[Section]) -> Result<Vec<Symbol>> {
    let Some(table) = sections
        .iter()
        .find(|section| section.kind == SECTION_SYMBOL_TABLE)
    else {
        return Ok(Vec::new()); // a stripped ELF
    };
    let Some(names) = sections.get(to_index(table.link)) else {
        bail!("the symbol table's names are past the section table");
    };
    let names_offset = to_index(names.offset);
    let start = to_index(table.offset);
    let count = to_index(table.size) / SYMBOL_SIZE;
    (0..count)
        .map(|index| {
            let entry = start + index * SYMBOL_SIZE;
            let kind = match reader.byte(entry + 12)? & 0xf {
                SYMBOL_FUNCTION => SymbolKind::Function,
                SYMBOL_OBJECT => SymbolKind::Object,
                _ => SymbolKind::Other,
            };
            Ok(Symbol {
                name: reader.text(names_offset + to_index(reader.word(entry)?))?,
                value: reader.word(entry + 4)?,
                size: reader.word(entry + 8)?,
                kind,
            })
        })
        .collect()
}

pub(super) fn to_index(value: u32) -> usize {
    usize::try_from(value).expect("dsn runs where usize holds a u32")
}
