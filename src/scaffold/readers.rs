//! The readers `dsn new` can test an app on: each one's board and its screen,
//! in portrait, as walks and goldens give a size.

use crate::emulator::Board;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reader {
    pub board: Board,
    /// As its maker names it.
    pub title: &'static str,
    /// `WIDTHxHEIGHT`, in portrait.
    pub screen: &'static str,
}

/// Every board dsn knows, in `Board`'s order.
pub const READERS: [Reader; 6] = [
    Reader {
        board: Board::X3,
        title: "Xteink X3",
        screen: X3_SCREEN,
    },
    Reader {
        board: Board::X4,
        title: "Xteink X4",
        screen: "480x800",
    },
    Reader {
        board: Board::X4Pro,
        title: "Xteink X4 Pro",
        screen: "480x800",
    },
    Reader {
        board: Board::Picco,
        title: "BOOX Picco",
        screen: "480x800",
    },
    Reader {
        board: Board::EegoA4,
        title: "EEGO A4",
        screen: "552x768",
    },
    Reader {
        board: Board::Sticky,
        title: "Sticky",
        screen: "480x800",
    },
];

/// The Xteink X3's screen: its 792x528 panel in portrait.
pub const X3_SCREEN: &str = "528x792";

impl Reader {
    /// As a list of readers shows it: `Xteink X3 (528x792)`.
    pub fn label(self) -> String {
        format!("{} ({})", self.title, self.screen)
    }

    pub fn has_touch(self) -> bool {
        self.board.has().touch
    }
}
