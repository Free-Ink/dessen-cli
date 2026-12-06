//! The report as people read it.

use std::fmt::Write;

use crate::report::boards::{APP_MEMORY, BOARDS};
use crate::report::footprint::Footprint;
use crate::report::numbers::{bytes, kilobytes, share};

impl Footprint {
    /// The report `dsn report` and `dsn build` print.
    pub fn text(&self, requires_psram: bool, with_largest: bool) -> String {
        let mut text = String::new();
        let line = &mut text;
        let _ = writeln!(line, "{} (dessen API {})", self.app, self.api_version);
        let _ = writeln!(
            line,
            "  card    {:>9}  app.bin {}, manifest.json {}",
            bytes(self.image + self.manifest),
            bytes(self.image),
            bytes(self.manifest),
        );
        let _ = writeln!(
            line,
            "  memory  {:>9}  asked for: {}{}",
            bytes(self.memory),
            kilobytes(self.memory),
            if self.memory > APP_MEMORY {
                format!(", more than the {} every app gets", kilobytes(APP_MEMORY))
            } else {
                format!(" of the {} every app gets", kilobytes(APP_MEMORY))
            }
        );
        let _ = writeln!(
            line,
            "  flash   {:>9}  an app lives on the card and runs in memory",
            bytes(0)
        );
        let _ = writeln!(line, "\n  where the memory goes");
        let mut part = |name: &str, size: u32, note: String| {
            let _ = writeln!(
                line,
                "    {name:<9} {:>9}  {:>6}  {note}",
                bytes(size),
                share(size, self.memory)
            );
        };
        part("code", self.code, ".text".into());
        part("constants", self.constants, ".rodata".into());
        part("data", self.data, ".data".into());
        let heap_note = self.heap.map_or_else(
            || ".bss".to_string(),
            |arena| format!(".bss, with the heap's {}", bytes(arena.size)),
        );
        part("zeroed", self.zeroed, heap_note);
        let stack_note = match self.stack_asked {
            Some(asked) => format!("dessen::stack!({asked}), rounded up to 16 bytes"),
            None => "the rest of the memory".to_string(),
        };
        part("stack", self.stack, stack_note);
        let _ = writeln!(text, "\n  boards");
        for board in &BOARDS {
            let mark = if self.fits(board, requires_psram) {
                "ok  "
            } else {
                "FAIL"
            };
            let _ = writeln!(
                text,
                "    {mark} {:<29} up to {}",
                board.name,
                kilobytes(board.memory)
            );
        }
        if with_largest && !self.largest.is_empty() {
            let _ = writeln!(text, "\n  largest functions and data");
            for piece in &self.largest {
                let _ = writeln!(
                    text,
                    "    {:>9}  {:<8} {}",
                    bytes(piece.size),
                    piece.kind,
                    piece.name
                );
            }
        }
        text
    }
}
