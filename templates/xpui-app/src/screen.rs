//! The app's one screen: the count, Add One and Reset.

use xpui::{ButtonStyle, NavigationScreen, PushButton, Screen, Text, View, hstack, join, vstack};

#[derive(Clone, Copy)]
pub enum Msg {
    Add,
    Reset,
}

#[derive(Default)]
pub struct Tally {
    count: u32,
}

impl Screen for Tally {
    type Message = Msg;

    fn title(&self) -> Option<&'static str> {
        Some("Tally")
    }

    fn body(&self) -> impl View<Msg> {
        let reset = PushButton::new("Reset", Msg::Reset);
        let add = PushButton::new("Add One", Msg::Add).style(ButtonStyle::Prominent);
        NavigationScreen::new(vstack![24;
            Text::new(join!(self.count)),
            hstack![16; reset, add],
        ])
        .detail(if self.count == 1 { "1 tap" } else { "taps" })
    }

    fn update(&mut self, message: Msg) {
        self.count = match message {
            Msg::Add => self.count + 1,
            Msg::Reset => 0,
        };
    }
}
