//! The firmware's functions and source lines, from its ELF's DWARF: what a
//! crash's addresses were running.

use std::path::{Path, PathBuf};

use addr2line::gimli;
use anyhow::{Context as _, Result};
use object::{Object as _, ObjectSection as _};

type Reader = gimli::EndianSlice<'static, gimli::LittleEndian>;

pub struct Symbols {
    pub elf: PathBuf,
    context: addr2line::Context<Reader>,
}

/// One frame at an address: a function, and where in the source, innermost
/// (inlined) first.
#[derive(Debug, PartialEq, Eq)]
pub struct Frame {
    pub function: String,
    pub place: Option<String>,
}

impl Symbols {
    /// Reads `elf`. The monitor runs until it is stopped, so the ELF's bytes
    /// are kept for good, which lets the DWARF borrow them.
    pub fn load(elf: &Path) -> Result<Symbols> {
        let bytes: &'static [u8] = Box::leak(
            std::fs::read(elf)
                .with_context(|| format!("cannot read {}", elf.display()))?
                .into_boxed_slice(),
        );
        let file = object::File::parse(bytes)
            .with_context(|| format!("{} is not an ELF", elf.display()))?;
        let load = |id: gimli::SectionId| -> Result<Reader, gimli::Error> {
            let data = file
                .section_by_name(id.name())
                .and_then(|section| section.data().ok())
                .unwrap_or(&[]);
            Ok(gimli::EndianSlice::new(data, gimli::LittleEndian))
        };
        let dwarf = gimli::Dwarf::load(load)?;
        let context = addr2line::Context::from_dwarf(dwarf)
            .with_context(|| format!("{}'s DWARF is unreadable", elf.display()))?;
        Ok(Symbols {
            elf: elf.to_path_buf(),
            context,
        })
    }

    /// The frames at `address`; none when the ELF does not know it (the
    /// chip's ROM, data, or another build).
    pub fn frames(&self, address: u32) -> Vec<Frame> {
        let mut found = Vec::new();
        let Ok(mut frames) = self
            .context
            .find_frames(u64::from(address))
            .skip_all_loads()
        else {
            return found;
        };
        while let Ok(Some(frame)) = frames.next() {
            let Some(function) = frame
                .function
                .as_ref()
                .and_then(|function| function.demangle().ok())
            else {
                continue;
            };
            let place = frame.location.and_then(|location| {
                let file = location.file?;
                Some(match location.line {
                    Some(line) => format!("{file}:{line}"),
                    None => file.to_string(),
                })
            });
            found.push(Frame {
                function: function.into_owned(),
                place,
            });
        }
        found
    }
}
