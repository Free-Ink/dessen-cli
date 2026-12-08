//! `dsn report --by` as people read it.

use std::fmt::Write;

use crate::report::attribution::rodata::Rodata;
use crate::report::attribution::{Attribution, By, Share};
use crate::report::numbers::{bytes, share};

/// The groupings asked for, each its `top` largest, then `.rodata`.
pub fn text(attribution: &Attribution, by: &[By], top: usize) -> String {
    let mut text = String::new();
    let code: u32 = attribution
        .crates
        .iter()
        .map(|crate_share| crate_share.bytes)
        .sum();
    if let Some(differs) = &attribution.differs {
        let _ = writeln!(
            text,
            "\n  warning: the build with debug info differs from the release build ({differs}): \
             the numbers below are near, not exact"
        );
    }
    for grouping in by {
        match grouping {
            By::Crate => {
                list(
                    &mut text,
                    "code by crate (each instruction charged to the innermost frame outside core and alloc)",
                    &attribution.crates,
                    usize::MAX,
                    code,
                );
                if !attribution.no_debug_info.is_empty() {
                    list(
                        &mut text,
                        "code without debug info (assembly)",
                        &attribution.no_debug_info,
                        top,
                        code,
                    );
                }
            }
            By::File => {
                list(
                    &mut text,
                    "code by crate and top source folder",
                    &attribution.folders,
                    top,
                    code,
                );
                list(&mut text, "code by file", &attribution.files, top, code);
            }
            By::Type => {
                list(
                    &mut text,
                    "code by type (functions: every copy of a generic)",
                    &attribution.types,
                    top,
                    code,
                );
                list(
                    &mut text,
                    "drop glue by type",
                    &attribution.drop_glue,
                    top,
                    code,
                );
            }
        }
    }
    if let Some(rodata) = &attribution.rodata {
        constants(&mut text, rodata, top);
    }
    text
}

/// `.rodata` by what it holds.
fn constants(text: &mut String, rodata: &Rodata, top: usize) {
    let _ = writeln!(text, "\n  constants (.rodata, {})", bytes(rodata.size));
    let kind = |text: &mut String, name: &str, count: u32, size: u32| {
        let _ = writeln!(text, "    {:>9}  {name} ({count})", bytes(size));
    };
    kind(text, "vtables", rodata.vtables.count, rodata.vtables.bytes);
    for (trait_name, vtables) in rodata.vtables_by_trait.iter().take(top) {
        let _ = writeln!(
            text,
            "    {:>9}    {trait_name} ({})",
            bytes(vtables.bytes),
            vtables.count
        );
    }
    kind(
        text,
        "jump tables",
        rodata.jump_tables.count,
        rodata.jump_tables.bytes,
    );
    kind(text, "strings", rodata.strings.count, rodata.strings.bytes);
    let named: u32 = rodata.named.iter().map(|(_, size)| size).sum();
    let count = u32::try_from(rodata.named.len()).unwrap_or(u32::MAX);
    kind(text, "named data", count, named);
    for (name, size) in rodata.named.iter().take(top) {
        let _ = writeln!(text, "    {:>9}    {name}", bytes(*size));
    }
    let _ = writeln!(text, "    {:>9}  other", bytes(rodata.other));
}

fn list(text: &mut String, title: &str, shares: &[Share], top: usize, whole: u32) {
    let _ = writeln!(text, "\n  {title}");
    for entry in shares.iter().take(top) {
        let functions = if entry.functions > 0 {
            format!("  {:>3} fns", entry.functions)
        } else {
            String::new()
        };
        let traits = if entry.traits.is_empty() {
            String::new()
        } else {
            format!("  ({})", entry.traits.join(", "))
        };
        let _ = writeln!(
            text,
            "    {:>9}  {:>6}{functions}  {}{traits}",
            bytes(entry.bytes),
            share(entry.bytes, whole),
            entry.name
        );
    }
    if shares.len() > top {
        let rest: u32 = shares.iter().skip(top).map(|entry| entry.bytes).sum();
        let _ = writeln!(
            text,
            "    {:>9}  {:>6}  {} more",
            bytes(rest),
            share(rest, whole),
            shares.len() - top
        );
    }
}
