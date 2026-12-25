//! The report as people read it.

use std::fmt::Write;

use crate::image::header::instruction_set;
use crate::report::boards::{CEILING, boards, ceiling, ceiling_words};
use crate::report::footprint::Footprint;
use crate::report::numbers::{bytes, kilobytes, share};

impl Footprint {
    /// The report `dsn report` and `dsn build` print.
    pub fn text(&self, requires_psram: bool, with_largest: bool) -> String {
        let mut text = String::new();
        let line = &mut text;
        let _ = writeln!(
            line,
            "{} (dessen API {}, {})",
            self.app,
            self.api_version,
            instruction_set(self.compressed)
        );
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
            if self.memory > ceiling(requires_psram) {
                format!(", over the {}", ceiling_words(requires_psram))
            } else {
                format!(" of the {}", ceiling_words(requires_psram))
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
            Some(asked) => format!("stack!({asked}), rounded up to 16 bytes"),
            None => "the rest of the memory".to_string(),
        };
        part("stack", self.stack, stack_note);
        let _ = if requires_psram {
            writeln!(
                text,
                "\n  boards (it requires psram: at most {}, as a PSRAM board gives)",
                bytes(ceiling(true))
            )
        } else {
            writeln!(
                text,
                "\n  boards (every one: at most {}, 64 KB less a 4 KB buffer)",
                bytes(CEILING)
            )
        };
        for board in boards() {
            let (mark, why) = if self.fits(board, requires_psram) {
                ("ok  ", "")
            } else if requires_psram && !board.psram {
                ("FAIL", "unsupported: the app requires psram")
            } else {
                ("FAIL", "over the ceiling")
            };
            let line = format!("    {mark} {:<29} {why}", board.name);
            let _ = writeln!(text, "{}", line.trim_end());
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
