//! The app's one screen: the bar, the count, Reset and Add One, and what a
//! tap or a key asks for.

use xpui::{NavigationScreen, Screen, View};

use crate::model::count::Count;
use crate::views::Counter;

/// What the screen's buttons ask for.
#[derive(Clone, Copy)]
pub enum Msg {
    /// Add One: one more tap.
    Add,
    /// Reset: back to no taps.
    Reset,
}

/// The screen: the count it shows, no taps yet at the start.
#[derive(Default)]
pub struct Tally {
    count: Count,
}

impl Screen for Tally {
    type Message = Msg;

    fn title(&self) -> Option<&'static str> {
        Some("Tally")
    }

    /// With keys, Up and Down move between the buttons and Confirm presses
    /// the one shown selected; a tap selects a button, then presses it.
    fn body(&self) -> impl View<Msg> {
        let counter = Counter::new(self.count.number(), Msg::Reset, Msg::Add);
        NavigationScreen::new(counter).detail(self.count.detail())
    }

    fn update(&mut self, message: Msg) {
        match message {
            Msg::Add => self.count.add(),
            Msg::Reset => self.count.reset(),
        }
    }
}
