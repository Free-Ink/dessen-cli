//! `dsn report --by`: where an app's code comes from, by crate, by source
//! folder and file, and by type, from a side build with debug information
//! (`build/attribution/`) whose code is the release build's.
//!
//! One rule for every crate: each instruction is charged to the innermost
//! frame of its inline chain outside `core` and `alloc`
//! ([`dwarf::pick`]); crates are the packages `cargo metadata` names
//! ([`crates`]); types come from function names ([`symbols`]); `.rodata`
//! is told apart by what its words look like ([`rodata`]).

pub mod crates;
pub mod dwarf;
pub mod rodata;
pub mod symbols;
pub mod text;

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::Result;
use serde::Serialize;

use crate::image::elf::Elf;
use crate::report::attribution::crates::{Crates, Source};
use crate::report::attribution::dwarf::{Charged, charge};
use crate::report::attribution::rodata::{Rodata, classify};
use crate::report::attribution::symbols::{ByType, by_type};

/// What groupings `--by` asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum By {
    Crate,
    File,
    Type,
}

/// Where the code of an app comes from.
#[derive(Serialize, Clone, Debug, Default)]
pub struct Attribution {
    /// `.text` bytes per crate, the most first.
    pub crates: Vec<Share>,
    /// Per crate's top source folder (`layout/`) or top file (`app.rs`).
    pub folders: Vec<Share>,
    pub files: Vec<Share>,
    /// Functions per type, with how many there are (every copy of a generic).
    pub types: Vec<Share>,
    /// Drop glue per type.
    pub drop_glue: Vec<Share>,
    /// Code without debug information (assembly), per function.
    pub no_debug_info: Vec<Share>,
    pub rodata: Option<Rodata>,
    /// A difference from the release build, when there is one: the side
    /// build's code is then not quite the release build's.
    pub differs: Option<String>,
}

/// Bytes charged to one thing: a crate, `crate folder`, `crate file`, a type.
#[derive(Serialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Share {
    pub name: String,
    pub bytes: u32,
    /// Functions, for a type; 0 otherwise.
    #[serde(skip_serializing_if = "is_zero")]
    pub functions: u32,
    /// The traits a type's functions implement.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub traits: Vec<String>,
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde's skip_serializing_if passes a reference"
)]
fn is_zero(count: &u32) -> bool {
    *count == 0
}

/// Attributes the code of `debug` (the side build with debug information),
/// and says when its `.text` or `.rodata` differs from `release`'s.
pub fn attribute(debug: &Path, release: &Path, crates: &Crates) -> Result<Attribution> {
    let elf = Elf::read(debug)?;
    let mut attribution = from_parts(&charge(&elf, crates)?, by_type(&elf), classify(&elf));
    attribution.differs = differs(&elf, &Elf::read(release)?);
    Ok(attribution)
}

/// The groupings, from what each instruction was charged to.
pub fn from_parts(charged: &Charged, types: ByType, rodata: Rodata) -> Attribution {
    let mut crate_bytes: BTreeMap<String, u32> = BTreeMap::new();
    let mut folders: BTreeMap<String, u32> = BTreeMap::new();
    let mut files: Vec<Share> = Vec::new();
    for ((krate, path), bytes) in &charged.sources {
        let source = Source {
            krate: krate.clone(),
            path: path.clone(),
        };
        *crate_bytes.entry(krate.clone()).or_default() += bytes;
        *folders
            .entry(format!("{krate} {}", source.folder()))
            .or_default() += bytes;
        files.push(share(format!("{krate} {path}"), *bytes));
    }
    let unknown: u32 = charged.unknown.values().sum();
    if unknown > 0 {
        crate_bytes.insert("(no debug info)".to_string(), unknown);
    }
    Attribution {
        crates: most_first(
            crate_bytes
                .into_iter()
                .map(|(name, bytes)| share(name, bytes)),
        ),
        folders: most_first(folders.into_iter().map(|(name, bytes)| share(name, bytes))),
        files: most_first(files),
        types: most_first(types.types.into_iter().map(|(name, code)| Share {
            name,
            bytes: code.bytes,
            functions: code.functions,
            traits: code.traits,
        })),
        drop_glue: most_first(types.drop_glue.into_iter().map(|(name, code)| Share {
            name,
            bytes: code.bytes,
            functions: code.functions,
            traits: Vec::new(),
        })),
        no_debug_info: most_first(
            charged
                .unknown
                .iter()
                .map(|(name, bytes)| share(name.clone(), *bytes)),
        ),
        rodata: Some(rodata),
        differs: None,
    }
}

fn share(name: String, bytes: u32) -> Share {
    Share {
        name,
        bytes,
        functions: 0,
        traits: Vec::new(),
    }
}

fn most_first(shares: impl IntoIterator<Item = Share>) -> Vec<Share> {
    let mut shares: Vec<Share> = shares.into_iter().collect();
    shares.sort_by(|left, right| {
        right
            .bytes
            .cmp(&left.bytes)
            .then(left.name.cmp(&right.name))
    });
    shares
}

/// How the side build's `.text` and `.rodata` differ from the release
/// build's, if they do.
fn differs(debug: &Elf, release: &Elf) -> Option<String> {
    let size = |elf: &Elf, name: &str| elf.section(name).map_or(0, |section| section.size);
    let moved: Vec<String> = [".text", ".rodata"]
        .iter()
        .filter(|name| size(debug, name) != size(release, name))
        .map(|name| {
            format!(
                "{name} {} B here, {} B in the release build",
                size(debug, name),
                size(release, name)
            )
        })
        .collect();
    (!moved.is_empty()).then(|| moved.join(", "))
}

#[cfg(test)]
mod tests;
