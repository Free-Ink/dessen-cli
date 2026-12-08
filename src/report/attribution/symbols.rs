//! Functions grouped by the type they belong to, read from their names:
//! `<T as Trait>::method`, `<T>::method` and `path::Type::method` give `T`
//! and `Type`, with generic arguments left out, so every copy of a generic
//! type's methods is counted together. Drop glue
//! (`core::ptr::drop_in_place::<T>`) is counted apart, per `T`.

use std::collections::BTreeMap;

use crate::image::elf::{Elf, SymbolKind};

/// Code that belongs to one type.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TypeCode {
    pub bytes: u32,
    /// Its functions: every copy of a generic one counts.
    pub functions: u32,
    /// The traits whose methods these are, by name.
    pub traits: Vec<String>,
}

/// The functions of `.text` by type, and the drop glue by type.
#[derive(Default)]
pub struct ByType {
    pub types: BTreeMap<String, TypeCode>,
    pub drop_glue: BTreeMap<String, TypeCode>,
}

/// Groups the ELF's functions by the type each belongs to.
pub fn by_type(elf: &Elf) -> ByType {
    let mut grouped = ByType::default();
    for symbol in &elf.symbols {
        if symbol.kind != SymbolKind::Function || symbol.size == 0 {
            continue;
        }
        let name = format!("{:#}", rustc_demangle::demangle(&symbol.name));
        let (table, owner, trait_name) = match drop_glue_of(&name) {
            Some(dropped) => (&mut grouped.drop_glue, dropped, None),
            None => match owner_of(&name) {
                Some((owner, trait_name)) => (&mut grouped.types, owner, trait_name),
                None => continue,
            },
        };
        let entry = table.entry(owner).or_default();
        entry.bytes += symbol.size;
        entry.functions += 1;
        if let Some(trait_name) = trait_name
            && !entry.traits.contains(&trait_name)
        {
            entry.traits.push(trait_name);
        }
    }
    grouped
}

/// The type `core::ptr::drop_in_place::<T>` (or `drop_glue`) drops.
pub fn drop_glue_of(name: &str) -> Option<String> {
    let argument = ["core::ptr::drop_in_place::<", "core::ptr::drop_glue::<"]
        .iter()
        .find_map(|prefix| name.strip_prefix(prefix))?;
    let argument = argument.strip_suffix('>').unwrap_or(argument);
    Some(type_path(argument))
}

/// The type a function is a method of, and the trait when it implements
/// one; `None` for a free function.
pub fn owner_of(name: &str) -> Option<(String, Option<String>)> {
    let name = without_suffixes(name);
    if name.starts_with('<') {
        let close = matching(name, 0)?;
        let inner = &name[1..close];
        return Some(match top_level(inner, " as ") {
            Some(split) => (
                type_path(&inner[..split]),
                Some(last_segment(&type_path(&inner[split + 4..]))),
            ),
            None => (type_path(inner), None),
        });
    }
    let segments = split_top(name, "::");
    let (_, owners) = segments.split_last()?;
    let last_type = owners
        .iter()
        .rposition(|segment| segment.starts_with(|first: char| first.is_ascii_uppercase()))?;
    Some((type_path(&owners[..=last_type].join("::")), None))
}

/// A type's path without its generic arguments, references or `dyn`:
/// `&mut xpui::Stack<M, (A, B)>` gives `xpui::Stack`.
pub fn type_path(text: &str) -> String {
    let mut text = text.trim();
    for prefix in ["&", "mut ", "dyn ", "*const ", "*mut "] {
        while let Some(rest) = text.strip_prefix(prefix) {
            text = rest.trim_start();
        }
    }
    let mut path = String::new();
    let mut depth = 0_usize;
    for character in text.chars() {
        match character {
            '<' => depth += 1,
            '>' => depth = depth.saturating_sub(1),
            _ if depth == 0 => path.push(character),
            _ => {}
        }
    }
    path.trim().trim_end_matches("::").to_string()
}

fn last_segment(path: &str) -> String {
    path.rsplit("::").next().unwrap_or(path).to_string()
}

/// The name without the `::{closure#0}` and `::{shim:…}` parts at its end.
fn without_suffixes(name: &str) -> &str {
    let mut name = name;
    while name.ends_with('}') {
        match name.rfind("::{") {
            Some(start) => name = &name[..start],
            None => break,
        }
    }
    name
}

/// The index of the `>` that closes the `<` at `open`.
fn matching(text: &str, open: usize) -> Option<usize> {
    let mut depth = 0_usize;
    for (index, character) in text.char_indices().skip_while(|(index, _)| *index < open) {
        match character {
            '<' => depth += 1,
            '>' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(index);
                }
            }
            _ => {}
        }
    }
    None
}

/// Where `needle` first appears outside any `<…>`, `(…)` or `[…]`.
fn top_level(text: &str, needle: &str) -> Option<usize> {
    let mut depth = 0_usize;
    for (index, character) in text.char_indices() {
        match character {
            '<' | '(' | '[' => depth += 1,
            '>' | ')' | ']' => depth = depth.saturating_sub(1),
            _ if depth == 0 && text[index..].starts_with(needle) => return Some(index),
            _ => {}
        }
    }
    None
}

/// `text` split at every `separator` outside brackets.
fn split_top<'text>(text: &'text str, separator: &str) -> Vec<&'text str> {
    let mut parts = Vec::new();
    let mut rest = text;
    while let Some(split) = top_level(rest, separator) {
        parts.push(&rest[..split]);
        rest = &rest[split + separator.len()..];
    }
    parts.push(rest);
    parts
}
