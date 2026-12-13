//! What an app costs, measured from its ELF and image.

use std::path::Path;

use anyhow::{Context, Result};
use serde::Serialize;

use crate::image::elf::{Elf, SymbolKind};
use crate::image::header::Header;
use crate::project::Project;
use crate::report::boards::{Board, ceiling};

#[derive(Serialize)]
pub struct Footprint {
    pub app: String,
    /// `app.bin`: what the card holds, and what is copied into memory.
    pub image: u32,
    pub manifest: u32,
    pub api_version: u32,
    /// Built for RV32IMC (the image header says so).
    pub compressed: bool,
    /// The memory the app asks for (the image header's).
    pub memory: u32,
    pub code: u32,
    pub constants: u32,
    pub data: u32,
    /// `.bss`: memory set to zero at the start, the heap with it.
    pub zeroed: u32,
    pub heap: Option<Arena>,
    /// From the end of `.bss` to the top: the stack grows down into it.
    pub stack: u32,
    /// Where `.bss` ends and the stack's room starts.
    pub end_of_zeroed: u32,
    /// What `dessen::stack!` asked for, when it did.
    pub stack_asked: Option<u32>,
    pub largest: Vec<Piece>,
}

/// The heap's arena: `static HEAP`, from `dessen::heap!`.
#[derive(Serialize, Clone, Copy)]
pub struct Arena {
    pub address: u32,
    pub size: u32,
}

#[derive(Serialize)]
pub struct Piece {
    pub name: String,
    pub size: u32,
    pub kind: &'static str,
}

impl Footprint {
    /// What a built app costs: its ELF, its image and its manifest.
    pub fn of_build(
        project: &Project,
        elf_path: &Path,
        image: &Path,
        top: usize,
    ) -> Result<Footprint> {
        let parsed = Elf::read(elf_path)?;
        let bytes =
            std::fs::read(image).with_context(|| format!("cannot read {}", image.display()))?;
        let header = Header::read(&bytes)?;
        let manifest_size =
            std::fs::metadata(&project.manifest).map_or(0, |metadata| metadata.len());
        Footprint::measure(
            &project.binary,
            &parsed,
            u32::try_from(bytes.len())?,
            u32::try_from(manifest_size)?,
            header,
            top,
        )
    }

    pub fn measure(
        app: &str,
        elf: &Elf,
        image: u32,
        manifest: u32,
        header: Header,
        top: usize,
    ) -> Result<Footprint> {
        let size_of = |name: &str| elf.section(name).map_or(0, |section| section.size);
        let end_of_zeroed = ["bss", "data", "rodata", "text"]
            .iter()
            .find_map(|name| elf.section(&format!(".{name}")))
            .map(|section| section.address + section.size)
            .context("the ELF has none of .text, .rodata, .data and .bss")?;
        let heap = elf
            .symbols
            .iter()
            .find(|symbol| {
                symbol.kind == SymbolKind::Object
                    && symbol.size > 0
                    && last_segment(&symbol.name) == "HEAP"
            })
            .map(|symbol| Arena {
                address: symbol.value,
                size: symbol.size,
            });
        let stack_asked = elf
            .symbols
            .iter()
            .find(|symbol| symbol.name == "__app_stack")
            .map(|symbol| symbol.value);
        Ok(Footprint {
            app: app.to_string(),
            image,
            manifest,
            api_version: header.api_version,
            compressed: header.compressed,
            memory: header.memory_size,
            code: size_of(".text"),
            constants: size_of(".rodata"),
            data: size_of(".data"),
            zeroed: size_of(".bss"),
            heap,
            stack: header.memory_size.saturating_sub(end_of_zeroed),
            end_of_zeroed,
            stack_asked,
            largest: largest(elf, top),
        })
    }

    /// Whether the app runs on the board: with PSRAM when it requires it,
    /// and within its [`ceiling`] and the board's memory.
    pub fn fits(&self, board: &Board, requires_psram: bool) -> bool {
        self.memory <= ceiling(requires_psram).min(board.memory) && (board.psram || !requires_psram)
    }
}

/// `nook::HEAP` from a Rust symbol, mangled or not.
pub(super) fn last_segment(symbol: &str) -> String {
    let readable = format!("{:#}", rustc_demangle::demangle(symbol));
    readable.rsplit("::").next().unwrap_or_default().to_string()
}

pub(super) fn largest(elf: &Elf, top: usize) -> Vec<Piece> {
    let mut pieces: Vec<Piece> = elf
        .symbols
        .iter()
        .filter(|symbol| symbol.size > 0 && symbol.kind != SymbolKind::Other)
        .map(|symbol| Piece {
            name: format!("{:#}", rustc_demangle::demangle(&symbol.name)),
            size: symbol.size,
            kind: if symbol.kind == SymbolKind::Function {
                "function"
            } else {
                "data"
            },
        })
        .collect();
    pieces.sort_by(|left, right| {
        right
            .size
            .cmp(&left.size)
            .then_with(|| left.name.cmp(&right.name))
    });
    pieces.truncate(top);
    pieces
}
