//! `dsn report --against` as people read it.

use std::fmt::Write;

use crate::report::diff::{Change, Listed, Movement};
use crate::report::numbers::{bytes, grouped};

/// What moved, each list its `top` largest movements.
pub fn text(movement: &Movement, against: &str, top: usize) -> String {
    let mut text = format!("\n  since {against}\n");
    if movement.sections.is_empty() {
        text.push_str("    no section moved\n");
    } else {
        list(&mut text, "sections", &movement.sections, usize::MAX, false);
    }
    if movement.attributed {
        list(&mut text, "crates", &movement.crates, top, true);
        list(&mut text, "source folders", &movement.folders, top, true);
    } else {
        text.push_str(
            "    (crates and folders: both reports need --by; save the baseline with dsn report --by crate --json)\n",
        );
    }
    list(
        &mut text,
        "largest functions and data, in both reports",
        &movement.symbols,
        top,
        false,
    );
    listed(&mut text, "new among the largest", &movement.entered, top);
    listed(
        &mut text,
        "no longer among the largest",
        &movement.left,
        top,
    );
    text
}

/// `dash`: a 0 is shown as `-`, something one report does not have.
fn list(text: &mut String, title: &str, changes: &[Change], top: usize, dash: bool) {
    if changes.is_empty() {
        return;
    }
    let _ = writeln!(text, "    {title}");
    for change in changes.iter().take(top) {
        let _ = writeln!(
            text,
            "      {:>10}  {:>10} -> {:<10}  {}",
            signed(change.growth()),
            shown(change.before, dash),
            shown(change.after, dash),
            change.name
        );
    }
    if changes.len() > top {
        let _ = writeln!(text, "      … {} more", changes.len() - top);
    }
}

fn listed(text: &mut String, title: &str, entries: &[Listed], top: usize) {
    if entries.is_empty() {
        return;
    }
    let _ = writeln!(text, "    {title}");
    for entry in entries.iter().take(top) {
        let _ = writeln!(
            text,
            "      {:>10}  {}",
            shown(entry.size, false),
            entry.name
        );
    }
    if entries.len() > top {
        let _ = writeln!(text, "      … {} more", entries.len() - top);
    }
}

/// `+1,024 B` or `-96 B`.
fn signed(growth: i64) -> String {
    let sign = if growth < 0 { '-' } else { '+' };
    format!("{sign}{} B", grouped(growth.unsigned_abs()))
}

fn shown(size: u64, dash: bool) -> String {
    if size == 0 && dash {
        "-".to_string()
    } else {
        u32::try_from(size).map_or_else(|_| grouped(size), bytes)
    }
}
