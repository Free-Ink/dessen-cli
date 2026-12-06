//! A `describe` line: what the app reports it drew (`dsn_describe`).

use crate::testing::trace::Described;
use crate::testing::trace::cursor::Cursor;
use crate::testing::trace::ops::need;

/// A value as the report gave it, from its trace form (`%20`, `%25`, `%7C`).
pub fn unescape_value(value: &str) -> String {
    let mut out = String::new();
    let mut rest = value;
    while let Some(character) = rest.chars().next() {
        if character == '%' && rest.len() >= 3 {
            let plain = match &rest.as_bytes()[1..3] {
                b"20" => Some(' '),
                b"25" => Some('%'),
                b"7C" => Some('|'),
                _ => None,
            };
            if let Some(plain) = plain {
                out.push(plain);
                rest = &rest[3..];
                continue;
            }
        }
        out.push(character);
        rest = &rest[character.len_utf8()..];
    }
    out
}

/// A `describe` line: `describe 40,100 120x50 button style=prominent | New`.
pub fn parse_described(line: &str) -> Option<Described> {
    let bytes = line.as_bytes();
    let cursor = &mut Cursor { bytes, position: 0 };
    need(cursor.literal("describe "))?;
    let rect = cursor.rect()?;
    need(cursor.literal(" "))?;
    let kind = cursor.report_word()?;
    let mut props = Vec::new();
    loop {
        if cursor.literal(" | ") {
            break;
        }
        need(cursor.literal(" "))?;
        let key = cursor.report_word()?;
        need(cursor.literal("="))?;
        let end = cursor.position
            + bytes[cursor.position..]
                .iter()
                .position(|&byte| byte == b' ')?;
        props.push((key, unescape_value(&line[cursor.position..end])));
        cursor.position = end;
    }
    Some(Described {
        line: line.to_string(),
        kind,
        label: cursor.rest(),
        rect,
        props,
    })
}
