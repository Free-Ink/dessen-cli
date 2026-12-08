//! `dsn test --peaks` as people read it.

use std::fmt::Write;

use crate::report::numbers::{bytes, grouped};
use crate::testing::peaks::Peaks;

/// Each walk's steps, then each screen's most, then the most of all.
pub fn text(peaks: &Peaks) -> String {
    let mut text = String::from("peaks per step: heap, stack, instructions run\n");
    let event_width = peaks
        .walks
        .iter()
        .flat_map(|walk| walk.steps.iter().map(|step| step.event.chars().count()))
        .max()
        .unwrap_or(5)
        .clamp(5, 24);
    let screen_width = screen_width(peaks);
    for walk in &peaks.walks {
        let _ = writeln!(text, "  {}/{}@{}", walk.app, walk.walk, walk.size);
        for step in &walk.steps {
            let _ = writeln!(
                text,
                "    {:<event_width$}  {:<screen_width$}  heap {:>9}  stack {:>9}  {:>11}",
                shortened(&step.event, event_width),
                step.screen,
                bytes(step.heap),
                bytes(step.stack),
                grouped(step.instructions),
            );
        }
        if !walk.heap_alone {
            text.push_str(
                "    (the heap's free list was unreadable: each step's heap counts the steps before it)\n",
            );
        }
    }
    let _ = writeln!(text, "\nper screen, the most one step used");
    for screen in &peaks.screens {
        let _ = writeln!(
            text,
            "  {:<screen_width$}  heap {:>9}  stack {:>9}  {:>11}  ({} steps)",
            screen.screen,
            bytes(screen.heap),
            bytes(screen.stack),
            grouped(screen.instructions),
            screen.steps,
        );
    }
    let most = &peaks.most;
    let room =
        |room: Option<u32>| room.map_or_else(String::new, |room| format!(" of {}", bytes(room)));
    let _ = writeln!(
        text,
        "\nmost: heap {}{} ({})",
        bytes(most.heap),
        room(peaks.heap_room),
        most.heap_at
    );
    let _ = writeln!(
        text,
        "      stack {}{} ({})",
        bytes(most.stack),
        room(Some(peaks.stack_room)),
        most.stack_at
    );
    let _ = writeln!(
        text,
        "      {} instructions in one step ({})",
        grouped(most.instructions),
        most.instructions_at
    );
    text
}

fn screen_width(peaks: &Peaks) -> usize {
    peaks
        .screens
        .iter()
        .map(|screen| screen.screen.chars().count())
        .max()
        .unwrap_or(6)
        .clamp(6, 28)
}

/// `text` cut to `width` characters, with `…` when cut.
fn shortened(text: &str, width: usize) -> String {
    if text.chars().count() <= width {
        return text.to_string();
    }
    let mut cut: String = text.chars().take(width - 1).collect();
    cut.push('…');
    cut
}
