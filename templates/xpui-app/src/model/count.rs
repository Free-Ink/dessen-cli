//! The count: how many times Add One was tapped, and the words the screen
//! shows for it, worked out when the count changes.

use alloc::string::String;

use xpui::join;

/// The taps since the app opened or since Reset, and their words.
pub struct Count {
    taps: u32,
    number: String,
    detail: String,
}

impl Default for Count {
    /// No taps yet.
    fn default() -> Self {
        let mut count = Count {
            taps: 0,
            number: String::new(),
            detail: String::new(),
        };
        count.word();
        count
    }
}

impl Count {
    /// The number, as the screen shows it: "0", "12".
    pub fn number(&self) -> &str {
        &self.number
    }

    /// The line beside the title: "No taps yet", "1 tap", "12 taps".
    pub fn detail(&self) -> &str {
        &self.detail
    }

    /// One more tap; the count stops at the largest number it holds.
    pub fn add(&mut self) {
        self.taps = self.taps.saturating_add(1);
        self.word();
    }

    /// Back to no taps.
    pub fn reset(&mut self) {
        self.taps = 0;
        self.word();
    }

    /// The words for the count as it is now.
    fn word(&mut self) {
        self.number = join!(self.taps);
        self.detail = match self.taps {
            0 => String::from("No taps yet"),
            1 => String::from("1 tap"),
            taps => join!(taps, " taps"),
        };
    }
}
