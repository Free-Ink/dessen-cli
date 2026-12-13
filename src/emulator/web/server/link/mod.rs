//! The link that opens eink-qemu's web page, served from this machine, with
//! a firmware and a card.

use std::fmt::{self, Write};

use crate::emulator::Board;

/// What the page opens with. `turbo`, `wifi` and `ghosting` left `None` keep
/// what the visitor chose last (the page's defaults: all on).
#[derive(Clone, Debug)]
pub struct PageLink<'link> {
    /// Where the page is served: `http://127.0.0.1:<port>`.
    pub origin: &'link str,
    /// The firmware's and the card's URLs, or their paths on `origin`.
    pub flash: &'link str,
    pub sd: &'link str,
    pub board: Board,
    pub turbo: Option<bool>,
    pub wifi: Option<bool>,
    pub ghosting: Option<bool>,
}

impl fmt::Display for PageLink<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}/?flash={}&sd={}&device={}",
            self.origin,
            percent_encode(self.flash),
            percent_encode(self.sd),
            self.board.name()
        )?;
        for (name, value) in [
            ("turbo", self.turbo),
            ("wifi", self.wifi),
            ("ghosting", self.ghosting),
        ] {
            if let Some(on) = value {
                write!(formatter, "&{name}={}", u8::from(on))?;
            }
        }
        Ok(())
    }
}

/// `text` as a query value: every byte but RFC 3986's unreserved ones as
/// `%XX`, so a URL inside the query stays one value.
#[must_use]
pub fn percent_encode(text: &str) -> String {
    let mut encoded = String::with_capacity(text.len() * 3);
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            // Writing to a String cannot fail.
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}

#[cfg(test)]
mod tests;
