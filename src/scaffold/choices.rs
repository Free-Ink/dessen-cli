//! What `dsn new`'s answers about the app's board decide: the manifest's
//! `requires`, the readers its screen tests are for, their golden sizes and
//! which of the template's walks stay.

use crate::emulator::Board;
use crate::project::manifest::unmet;
use crate::scaffold::readers::{READERS, Reader};
use crate::testing::engine::options::GOLDEN_SIZE;

/// How a person drives the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Driven {
    KeysAndTouch,
    TouchOnly,
    KeysOnly,
}

impl Driven {
    /// In the order `dsn new` offers them, the default first.
    pub const ALL: [Driven; 3] = [Driven::KeysAndTouch, Driven::TouchOnly, Driven::KeysOnly];

    pub fn words(self) -> &'static str {
        match self {
            Driven::KeysAndTouch => "Keys and touch",
            Driven::TouchOnly => "Touch only",
            Driven::KeysOnly => "Keys only",
        }
    }

    /// What the manifest's `requires` names for it.
    fn requirement(self) -> Option<&'static str> {
        match self {
            Driven::KeysAndTouch => None,
            Driven::TouchOnly => Some("touch"),
            Driven::KeysOnly => Some("buttons"),
        }
    }

    /// How an app that requires these is driven.
    pub fn of(requires: &[String]) -> Driven {
        let names = |word: &str| requires.iter().any(|need| need == word);
        match (names("touch"), names("buttons")) {
            (true, false) => Driven::TouchOnly,
            (false, true) => Driven::KeysOnly,
            _ => Driven::KeysAndTouch,
        }
    }
}

/// The manifest's `requires` for these answers.
pub fn requires(driven: Driven, psram: bool) -> Vec<String> {
    driven
        .requirement()
        .into_iter()
        .chain(psram.then_some("psram"))
        .map(str::to_string)
        .collect()
}

/// The readers that can run an app that requires these.
pub fn readers_for(requires: &[String]) -> Vec<Reader> {
    READERS
        .into_iter()
        .filter(|reader| unmet(requires, reader.board.has()).is_empty())
        .collect()
}

/// The sizes `dsn.toml` keeps goldens at for these readers: 480x800 first
/// when one of them has it, then each other screen once, in the readers'
/// order.
pub fn golden_sizes(readers: &[Reader]) -> Vec<&'static str> {
    let mut sizes: Vec<&'static str> = Vec::new();
    if readers.iter().any(|reader| reader.screen == GOLDEN_SIZE) {
        sizes.push(GOLDEN_SIZE);
    }
    for reader in readers {
        if !sizes.contains(&reader.screen) {
            sizes.push(reader.screen);
        }
    }
    sizes
}

/// Whether the template's X3 walks stay (keys alone, at its screen): the X3
/// is among the readers, and can run the app.
pub fn keeps_x3_walks(requires: &[String], readers: &[Reader]) -> bool {
    readers
        .iter()
        .any(|reader| reader.board == Board::X3 && unmet(requires, reader.board.has()).is_empty())
}

/// Whether the template's walks on a board with touch alone stay: the app
/// does not require keys, and a reader with touch is among the readers.
pub fn keeps_touch_walks(requires: &[String], readers: &[Reader]) -> bool {
    !requires.iter().any(|need| need == "buttons")
        && readers.iter().any(|reader| reader.has_touch())
}
