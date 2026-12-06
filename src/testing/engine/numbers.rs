//! Numbers as the scenario files write them, read the way C's atoi and strtod
//! read them, so the walks mean what they always meant.

/// C's `atoi`: an optional sign and the leading digits, 0 for none.
pub(super) fn atoi(text: &str) -> i32 {
    let text = text.trim_start();
    let (sign, digits) = match text.as_bytes().first() {
        Some(b'-') => (-1, &text[1..]),
        Some(b'+') => (1, &text[1..]),
        _ => (1, text),
    };
    let magnitude =
        digits
            .bytes()
            .take_while(u8::is_ascii_digit)
            .fold(0_i32, |magnitude, digit| {
                magnitude
                    .saturating_mul(10)
                    .saturating_add(i32::from(digit - b'0'))
            });
    sign * magnitude
}

/// C's `strtod` of a number's leading part, 0 for none.
pub(super) fn strtod(text: &str) -> f64 {
    let text = text.trim_start();
    (1..=text.len())
        .rev()
        .filter(|&length| text.is_char_boundary(length))
        .find_map(|length| text[..length].parse().ok())
        .unwrap_or(0.0)
}

/// `50%` of an extent (as `int(extent * 50.0 / 100)`), else the number.
#[expect(
    clippy::cast_possible_truncation,
    reason = "as C's int(): toward zero, and a share of a screen's extent is well within i32"
)]
pub(super) fn coordinate(text: &str, extent: i32) -> i32 {
    if text.ends_with('%') {
        (f64::from(extent) * strtod(text) / 100.0) as i32
    } else {
        atoi(text)
    }
}
