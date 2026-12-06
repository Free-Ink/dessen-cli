//! A cursor over one trace line: literals, numbers, words, boxes.

use crate::testing::trace::Rect;

/// A cursor over one line: each method consumes what it matches, or nothing.
pub(super) struct Cursor<'line> {
    pub(super) bytes: &'line [u8],
    pub(super) position: usize,
}

impl Cursor<'_> {
    pub(super) fn literal(&mut self, expected: &str) -> bool {
        if self.bytes[self.position..].starts_with(expected.as_bytes()) {
            self.position += expected.len();
            true
        } else {
            false
        }
    }

    /// `-?\d+`, at most 9 digits.
    pub(super) fn number(&mut self) -> Option<i32> {
        let mut end = self.position;
        if self.bytes.get(end) == Some(&b'-') {
            end += 1;
        }
        let digits = end;
        let mut value: i64 = 0;
        while end < self.bytes.len() && self.bytes[end].is_ascii_digit() && value < 100_000_000 {
            value = value * 10 + i64::from(self.bytes[end] - b'0');
            end += 1;
        }
        if end == digits || self.bytes.get(end).is_some_and(u8::is_ascii_digit) {
            return None;
        }
        let signed = if self.bytes[self.position] == b'-' {
            -value
        } else {
            value
        };
        self.position = end;
        // At most 9 digits: always an i32.
        i32::try_from(signed).ok()
    }

    /// `\d+`
    pub(super) fn unsigned(&mut self) -> Option<i32> {
        if self
            .bytes
            .get(self.position)
            .is_some_and(|&byte| byte != b'-')
        {
            self.number()
        } else {
            None
        }
    }

    /// `\d`
    pub(super) fn digit(&mut self) -> Option<i32> {
        let byte = *self
            .bytes
            .get(self.position)
            .filter(|byte| byte.is_ascii_digit())?;
        self.position += 1;
        Some(i32::from(byte - b'0'))
    }

    pub(super) fn take_while(&mut self, accept: impl Fn(u8) -> bool) -> Option<String> {
        let start = self.position;
        while self.position < self.bytes.len() && accept(self.bytes[self.position]) {
            self.position += 1;
        }
        (self.position > start)
            .then(|| String::from_utf8_lossy(&self.bytes[start..self.position]).into_owned())
    }

    /// `\w+`
    pub(super) fn word(&mut self) -> Option<String> {
        self.take_while(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
    }

    /// A report's kind or key: `[a-z0-9_-]+`.
    pub(super) fn report_word(&mut self) -> Option<String> {
        self.take_while(report_char)
    }

    pub(super) fn end(&self) -> bool {
        self.position == self.bytes.len()
    }

    pub(super) fn rect(&mut self) -> Option<Rect> {
        let left = self.number()?;
        self.literal(",").then_some(())?;
        let top = self.number()?;
        self.literal(" ").then_some(())?;
        let width = self.number()?;
        self.literal("x").then_some(())?;
        let height = self.number()?;
        Some(Rect::new(left, top, width, height))
    }

    pub(super) fn point(&mut self) -> Option<(i32, i32)> {
        let horizontal = self.number()?;
        self.literal(",").then_some(())?;
        Some((horizontal, self.number()?))
    }

    pub(super) fn rest(&self) -> String {
        String::from_utf8_lossy(&self.bytes[self.position..]).into_owned()
    }
}

pub(super) fn report_char(byte: u8) -> bool {
    byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-' || byte == b'_'
}
