//! Each instruction of `.text` charged to a source file: the innermost frame
//! of its inline chain whose crate is not `core` or `alloc`, so a library
//! helper inlined into a framework counts as the framework's.

use std::borrow::Cow;
use std::collections::BTreeMap;

use addr2line::gimli;
use anyhow::{Context as _, Result};
use object::{Object as _, ObjectSection as _};

use crate::image::elf::{Elf, SymbolKind};
use crate::report::attribution::crates::{Crates, Source};

/// What the instructions of `.text` were charged to.
#[derive(Default)]
pub struct Charged {
    /// Bytes per source file: (crate, path inside it).
    pub sources: BTreeMap<(String, String), u32>,
    /// Bytes with no debug information (assembly, the image header), per
    /// function.
    pub unknown: BTreeMap<String, u32>,
}

type Reader<'data> = gimli::EndianSlice<'data, gimli::LittleEndian>;

/// Charges every instruction of the ELF's `.text`, read with its DWARF.
pub fn charge(elf: &Elf, crates: &Crates) -> Result<Charged> {
    let file = object::File::parse(elf.bytes()).context("the ELF cannot be read for its DWARF")?;
    let load = |id: gimli::SectionId| -> Result<Reader<'_>, gimli::Error> {
        let data = file
            .section_by_name(id.name())
            .and_then(|section| section.data().ok())
            .unwrap_or(&[]);
        Ok(gimli::EndianSlice::new(data, gimli::LittleEndian))
    };
    let dwarf = gimli::Dwarf::load(load)?;
    let context = addr2line::Context::from_dwarf(dwarf).context("the ELF's DWARF is unreadable")?;
    let text = elf.section(".text").context("the ELF has no .text")?;
    let code = elf.contents(text)?;
    let functions = Functions::of(elf);
    let starts: Vec<u32> = functions.spans.iter().map(|&(start, _, _)| start).collect();
    let mut charged = Charged::default();
    let mut cache: BTreeMap<String, Source> = BTreeMap::new();
    for (address, length) in instructions(code, text.address, &starts) {
        let mut sources = Vec::new();
        let mut outermost = None;
        let mut frames = context
            .find_frames(u64::from(address))
            .skip_all_loads()
            .context("the ELF's DWARF is unreadable")?;
        while let Some(frame) = frames.next()? {
            outermost = frame
                .function
                .as_ref()
                .and_then(|function| function.raw_name().ok())
                .map(Cow::into_owned);
            if let Some(file) = frame.location.and_then(|location| location.file) {
                let source = cache
                    .entry(file.to_string())
                    .or_insert_with(|| crates.source(file));
                sources.push(source.clone());
            }
        }
        let names = functions.at(address);
        // Code the link dropped or folded keeps its DWARF, moved to address
        // 0: frames whose function is not the one at this address are that.
        if outermost.is_none_or(|name| !names.contains(&name.as_str())) {
            sources.clear();
        }
        if let Some(source) = pick(&sources) {
            *charged
                .sources
                .entry((source.krate.clone(), source.path.clone()))
                .or_default() += length;
        } else {
            let name = names.first().map_or_else(
                || "(no function)".to_string(),
                |name| format!("{:#}", rustc_demangle::demangle(name)),
            );
            *charged.unknown.entry(name).or_default() += length;
        }
    }
    Ok(charged)
}

/// The address and length of each instruction in `code`, which starts at
/// `address`: two bytes for a compressed one (RV32C: its two low bits are not
/// both set), four for any other. The walk starts again at each of `starts`
/// (the functions' first bytes, sorted), so data before code, such as the
/// image header, cannot put it out of step.
pub fn instructions(code: &[u8], address: u32, starts: &[u32]) -> Vec<(u32, u32)> {
    let end = address.saturating_add(u32::try_from(code.len()).unwrap_or(u32::MAX));
    let mut found = Vec::new();
    let mut at = address;
    while at < end {
        let low = code[(at - address) as usize];
        let natural = if low & 3 == 3 { 4 } else { 2 };
        let next = starts
            .iter()
            .copied()
            .find(|&start| start > at)
            .unwrap_or(u32::MAX);
        let length = natural.min(end - at).min(next - at);
        found.push((at, length));
        at += length;
    }
    found
}

/// The frame an instruction is charged to, from the innermost out: the
/// first outside `core` and `alloc`, else the innermost.
pub fn pick(sources: &[Source]) -> Option<&Source> {
    sources
        .iter()
        .find(|source| !source.is_transparent())
        .or_else(|| sources.first())
}

/// The functions of the symbol table, by address: one of size 0 (an
/// assembly label such as `_start`) runs to the next.
struct Functions<'elf> {
    spans: Vec<(u32, u32, &'elf str)>,
}

impl<'elf> Functions<'elf> {
    fn of(elf: &'elf Elf) -> Functions<'elf> {
        let mut starts: Vec<(u32, u32, &str)> = elf
            .symbols
            .iter()
            .filter(|symbol| symbol.kind == SymbolKind::Function)
            .map(|symbol| (symbol.value, symbol.size, symbol.name.as_str()))
            .collect();
        starts.sort_unstable();
        let spans = starts
            .iter()
            .map(|&(start, size, name)| {
                let end = if size > 0 {
                    start + size
                } else {
                    starts
                        .iter()
                        .map(|&(next, _, _)| next)
                        .find(|&next| next > start)
                        .unwrap_or(u32::MAX)
                };
                (start, end, name)
            })
            .collect();
        Functions { spans }
    }

    /// The names, as linked, of the functions `address` is in: several
    /// when the link folded identical ones into one.
    fn at(&self, address: u32) -> Vec<&'elf str> {
        self.spans
            .iter()
            .filter(|&&(start, end, _)| start <= address && address < end)
            .map(|&(_, _, name)| name)
            .collect()
    }
}
