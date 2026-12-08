//! What `.rodata` holds: vtables, jump tables, strings, named data and the
//! rest, found by looking at its words and bytes.
//!
//! - A **vtable** is a drop function (or none), a size, an alignment, and
//!   then the addresses of its methods: words that are where functions start.
//! - A **jump table** is a run of addresses inside functions (a `match`'s
//!   branches), not where they start.
//! - A **string** is a run of at least four printable characters.
//! - **Named** data has a symbol of its own (`WHITESPACE_MAP`), not one of
//!   the compiler's `.Lanon.…` labels.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use crate::image::elf::{Elf, Section, SymbolKind};
use crate::report::attribution::symbols::{drop_glue_of, owner_of};

/// The fewest printable characters in a row that count as a string.
const STRING_LENGTH: usize = 4;

/// The fewest addresses in a row that count as a jump table.
const JUMP_TABLE_LENGTH: usize = 3;

#[derive(Serialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Rodata {
    pub size: u32,
    pub vtables: Kind,
    /// Vtables per trait, as their methods are named.
    pub vtables_by_trait: Vec<(String, Kind)>,
    pub jump_tables: Kind,
    pub strings: Kind,
    /// Data with a symbol of its own, the largest first.
    pub named: Vec<(String, u32)>,
    pub other: u32,
}

/// How many of a kind there are, and their bytes.
#[derive(Serialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Kind {
    pub count: u32,
    pub bytes: u32,
}

impl Kind {
    fn add(&mut self, bytes: u32) {
        self.count += 1;
        self.bytes += bytes;
    }
}

/// Classifies the ELF's `.rodata`.
pub fn classify(elf: &Elf) -> Rodata {
    let Some(section) = elf.section(".rodata") else {
        return Rodata::default();
    };
    let bytes = elf.contents(section).unwrap_or_default();
    let words = Words::of(elf, bytes);
    let mut rodata = Rodata {
        size: section.size,
        ..Rodata::default()
    };
    let mut taken = vec![false; bytes.len()];
    let mut by_trait: BTreeMap<String, Kind> = BTreeMap::new();
    named(elf, section, &mut rodata, &mut taken);
    let free = |taken: &[bool], offset: usize, length: usize| {
        taken[offset..offset + length].iter().all(|used| !used)
    };
    let mut offset = (4 - section.address % 4) as usize % 4;
    while offset + 4 <= bytes.len() {
        if let Some(methods) = words.vtable_methods(offset)
            && free(&taken, offset, 4 * (3 + methods))
        {
            let length = 4 * (3 + methods);
            let size = u32::try_from(length).unwrap_or(u32::MAX);
            rodata.vtables.add(size);
            by_trait
                .entry(words.vtable_trait(offset, methods))
                .or_default()
                .add(size);
            taken[offset..offset + length].fill(true);
            offset += length;
            continue;
        }
        let entries = words.jump_table_entries(offset);
        if entries >= JUMP_TABLE_LENGTH && free(&taken, offset, 4 * entries) {
            let length = 4 * entries;
            rodata
                .jump_tables
                .add(u32::try_from(length).unwrap_or(u32::MAX));
            taken[offset..offset + length].fill(true);
            offset += length;
            continue;
        }
        offset += 4;
    }
    strings(bytes, &mut rodata, &mut taken);
    let classified: u32 = rodata.vtables.bytes
        + rodata.jump_tables.bytes
        + rodata.strings.bytes
        + rodata.named.iter().map(|(_, size)| size).sum::<u32>();
    rodata.other = rodata.size.saturating_sub(classified);
    let mut traits: Vec<(String, Kind)> = by_trait.into_iter().collect();
    traits.sort_by(|left, right| right.1.bytes.cmp(&left.1.bytes).then(left.0.cmp(&right.0)));
    rodata.vtables_by_trait = traits;
    rodata
}

/// The words of `.rodata`, and what the code's functions say about them.
struct Words<'elf> {
    bytes: &'elf [u8],
    /// The functions, by where they start: name and end.
    functions: BTreeMap<u32, (String, u32)>,
    text: std::ops::Range<u32>,
}

impl<'elf> Words<'elf> {
    fn of(elf: &Elf, bytes: &'elf [u8]) -> Words<'elf> {
        let functions = elf
            .symbols
            .iter()
            .filter(|symbol| symbol.kind == SymbolKind::Function && symbol.size > 0)
            .map(|symbol| {
                let name = format!("{:#}", rustc_demangle::demangle(&symbol.name));
                (symbol.value, (name, symbol.value + symbol.size))
            })
            .collect();
        let text = elf
            .section(".text")
            .map_or(0..0, |text| text.address..text.address + text.size);
        Words {
            bytes,
            functions,
            text,
        }
    }

    fn word(&self, offset: usize) -> Option<u32> {
        self.bytes
            .get(offset..offset + 4)
            .map(|word| u32::from_le_bytes([word[0], word[1], word[2], word[3]]))
    }

    fn is_start(&self, offset: usize) -> bool {
        self.word(offset)
            .is_some_and(|value| self.functions.contains_key(&value))
    }

    /// Whether a vtable's header starts here: a drop function or none, a
    /// size, an alignment, then a function.
    fn is_header(&self, offset: usize) -> bool {
        self.word(offset)
            .is_some_and(|drop| drop == 0 || self.functions.contains_key(&drop))
            && self.word(offset + 4).is_some_and(|size| size < 0x0100_0000)
            && self
                .word(offset + 8)
                .is_some_and(|align| align.is_power_of_two() && align <= 16)
            && self.is_start(offset + 12)
    }

    /// How many methods the vtable here has, if one starts here: it ends
    /// where the words stop being functions, or where the next one starts.
    fn vtable_methods(&self, offset: usize) -> Option<usize> {
        if !self.is_header(offset) {
            return None;
        }
        let methods = (3..self.bytes.len() / 4)
            .map(|index| offset + 4 * index)
            .take_while(|&at| self.is_start(at) && (at == offset + 12 || !self.is_header(at)))
            .count();
        Some(methods)
    }

    /// The trait of a vtable's methods, as their names say.
    fn vtable_trait(&self, offset: usize, methods: usize) -> String {
        (0..methods)
            .filter_map(|index| self.word(offset + 12 + 4 * index))
            .filter_map(|method| self.functions.get(&method))
            .find_map(|(name, _)| owner_of(name).and_then(|(_, trait_name)| trait_name))
            .or_else(|| {
                self.word(offset)
                    .and_then(|drop| self.functions.get(&drop))
                    .and_then(|(name, _)| drop_glue_of(name))
                    .map(|_| "(drop only)".to_string())
            })
            .unwrap_or_else(|| "(unnamed)".to_string())
    }

    /// How many words from here are addresses of instructions inside one
    /// function, past its start: a jump table's branches.
    fn jump_table_entries(&self, offset: usize) -> usize {
        let Some(function) = self
            .word(offset)
            .filter(|value| self.text.contains(value) && value % 4 == 0)
            .and_then(|value| self.functions.range(..value).next_back())
            .map(|(start, (_, end))| *start..*end)
        else {
            return 0;
        };
        (0..)
            .map_while(|index| self.word(offset + 4 * index))
            .take_while(|value| {
                value % 4 == 0 && function.contains(value) && *value != function.start
            })
            .count()
    }
}

/// Data objects with symbols of their own, taken first.
fn named(elf: &Elf, section: &Section, rodata: &mut Rodata, taken: &mut [bool]) {
    let mut seen = BTreeSet::new();
    let end = section.address + section.size;
    for symbol in &elf.symbols {
        // `.Lanon.…` labels are the compiler's names for anonymous
        // constants (strings, vtables): not named data.
        if symbol.kind != SymbolKind::Object
            || symbol.size == 0
            || symbol.name.starts_with(".L")
            || symbol.value < section.address
            || symbol.value + symbol.size > end
            || !seen.insert(symbol.value)
        {
            continue;
        }
        let start = (symbol.value - section.address) as usize;
        taken[start..start + symbol.size as usize].fill(true);
        let name = format!("{:#}", rustc_demangle::demangle(&symbol.name));
        rodata.named.push((name, symbol.size));
    }
    rodata
        .named
        .sort_by(|left, right| right.1.cmp(&left.1).then(left.0.cmp(&right.0)));
}

/// Runs of printable text not taken by anything else.
fn strings(bytes: &[u8], rodata: &mut Rodata, taken: &mut [bool]) {
    let mut offset = 0;
    while offset < bytes.len() {
        let length = printable_run(&bytes[offset..], &taken[offset..]);
        if length >= STRING_LENGTH {
            rodata
                .strings
                .add(u32::try_from(length).unwrap_or(u32::MAX));
            taken[offset..offset + length].fill(true);
            offset += length;
        } else {
            offset += length.max(1);
        }
    }
}

/// How many bytes from the start are printable UTF-8 text, nothing taken.
fn printable_run(bytes: &[u8], taken: &[bool]) -> usize {
    let mut length = 0;
    while length < bytes.len() && !taken[length] {
        let width = match bytes[length] {
            0x20..=0x7e | b'\n' | b'\t' => 1,
            0xc2..=0xdf => 2,
            0xe0..=0xef => 3,
            0xf0..=0xf4 => 4,
            _ => break,
        };
        let Some(character) = bytes.get(length..length + width) else {
            break;
        };
        if taken[length..length + width].iter().any(|used| *used)
            || std::str::from_utf8(character).is_err()
        {
            break;
        }
        length += width;
    }
    length
}
