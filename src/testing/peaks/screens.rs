//! A screen's name: the title its bar reports on the test image, else the
//! title it draws.

use crate::testing::trace::{Op, Run};

/// The title the bar reports (`dsn_describe`, a `bar`), whole, on the last
/// frame refreshed: the test build's. `None` when nothing reports a bar.
pub fn reported_title(run: &Run) -> Option<String> {
    let frame = run.frames.last()?;
    frame
        .reports
        .iter()
        .find(|report| report.kind == "bar")
        .map(|bar| bar.label.trim().to_string())
        .filter(|title| !title.is_empty())
}

/// The bar's title on the last frame refreshed: the first text from the left
/// in the bar (8 px from the top, one bold line plus 16 px tall, as the
/// `bar` standard has it), with the pieces drawn right after it on its line
/// (a title cut short ends in a `…` of its own). `None` when nothing was
/// refreshed or no text is in the bar.
pub fn screen_title(run: &Run) -> Option<String> {
    let frame = run.frames.last()?;
    let bar_bottom = 8 + run.line_of(1) + 16;
    let mut pieces: Vec<&Op> = frame
        .texts()
        .filter(|text| text.rect.top < bar_bottom && !text.text.trim().is_empty())
        .collect();
    pieces.sort_by_key(|text| text.words().left);
    let (first, rest) = pieces.split_first()?;
    let mut title = first.text.clone();
    let mut end = right_of(first);
    for piece in rest {
        let words = piece.words();
        if words.top != first.words().top || (words.left - end).abs() > 1 {
            break;
        }
        title.push_str(&piece.text);
        end = right_of(piece);
    }
    Some(title.trim().to_string())
}

fn right_of(text: &Op) -> i32 {
    let words = text.words();
    words.left + words.width
}
