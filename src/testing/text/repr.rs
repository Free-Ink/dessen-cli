//! Python's `repr()`, for labels and lists in messages.

use std::fmt::Write;

use crate::testing::trace::Rect;

/// What Python's `str.isprintable()` refuses, near enough for labels on a
/// screen: controls, the no-break and other special spaces, format characters.
pub(super) fn unprintable(code: u32) -> bool {
    code < 0x20
        || (0x7f..=0xa0).contains(&code)
        || code == 0xad
        || (0x2000..=0x200f).contains(&code)
        || (0x2028..=0x202f).contains(&code)
        || (0x205f..=0x206f).contains(&code)
        || code == 0x3000
        || code == 0xfeff
}

/// Python's `repr` of a `str`.
pub fn repr(text: &str) -> String {
    let quote = if text.contains('\'') && !text.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut out = String::new();
    out.push(quote);
    for character in text.chars() {
        let code = u32::from(character);
        match character {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            _ if character == quote => {
                out.push('\\');
                out.push(quote);
            }
            _ if unprintable(code) => {
                if code < 0x100 {
                    let _ = write!(out, "\\x{code:02x}");
                } else {
                    let _ = write!(out, "\\u{code:04x}");
                }
            }
            _ => out.push(character),
        }
    }
    out.push(quote);
    out
}

/// `(x, y, w, h)`, as Python prints a tuple.
pub fn repr_rect(rect: &Rect) -> String {
    format!(
        "({}, {}, {}, {})",
        rect.left, rect.top, rect.width, rect.height
    )
}

/// `['a', 'b']`, as Python prints a list of strings.
pub fn repr_list<Text: AsRef<str>>(texts: &[Text]) -> String {
    let items: Vec<String> = texts.iter().map(|text| repr(text.as_ref())).collect();
    format!("[{}]", items.join(", "))
}
