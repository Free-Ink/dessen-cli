//! The number in the title face, and the two buttons under it.

use xpui::{Button, ButtonStyle, Font, Text, View, hstack, vstack};

/// Space between the number and the buttons, and between the buttons.
const ROW_GAP: i32 = 24;
const BUTTON_GAP: i32 = 16;

/// `number` over Reset and Add One; Add One is the screen's primary button.
pub struct Counter<'a, M> {
    number: &'a str,
    reset: M,
    add: M,
}

impl<'a, M> Counter<'a, M> {
    /// Shows `number`; the buttons send `reset` and `add`.
    pub fn new(number: &'a str, reset: M, add: M) -> Self {
        Counter { number, reset, add }
    }
}

impl<M: Clone + 'static> View<M> for Counter<'_, M> {
    fn body(self) -> impl View<M> {
        let reset = Button::new("Reset", self.reset);
        let add = Button::new("Add One", self.add).style(ButtonStyle::Prominent);
        vstack![ROW_GAP;
            Text::new(self.number).font(Font::title()),
            hstack![BUTTON_GAP; reset, add],
        ]
    }
}
