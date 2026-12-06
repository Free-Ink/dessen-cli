//! Numbers as a person reads them: `65,536 B`, `64.0 KB`, `12.5 %`.

/// Bytes with thousands grouped: `65,536 B`.
pub fn bytes(count: u32) -> String {
    format!("{} B", grouped(u64::from(count)))
}

pub fn grouped(count: u64) -> String {
    let digits = count.to_string();
    let mut text = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

/// Kilobytes (of 1,024 bytes) with one decimal unless it is zero, or
/// megabytes past 1,024 KB: `63.6 KB`, `64 KB`, `4 MB`.
pub fn kilobytes(count: u32) -> String {
    let tenths = u64::from(count) * 10 / 1024;
    let (tenths, unit) = if tenths >= 10 * 1024 {
        (tenths / 1024, "MB")
    } else {
        (tenths, "KB")
    };
    match tenths % 10 {
        0 => format!("{} {unit}", tenths / 10),
        decimal => format!("{}.{decimal} {unit}", tenths / 10),
    }
}

/// `part` as a share of `whole`, with one decimal: `12.5 %`.
pub fn share(part: u32, whole: u32) -> String {
    if whole == 0 {
        return "-".to_string();
    }
    let tenths = u64::from(part) * 1000 / u64::from(whole);
    format!("{}.{} %", tenths / 10, tenths % 10)
}

#[cfg(test)]
mod tests;
