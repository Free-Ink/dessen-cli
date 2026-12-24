//! Tally: a number, a button that adds one, and one that starts again. A
//! starting point for a dessen app on XPUI; replace it with yours. See
//! README.md.
//!
//! The modules, from the data to the screen:
//! - `model`: the count and its words, as plain data;
//! - `views`: the screen's parts, which only draw what they are given;
//! - `screen`: the screen, its state and what a tap or a key does.

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

extern crate alloc;

mod model;
mod screen;
mod views;

use xpui::App;

// Measured on the VM (`dsn test --peaks`: every walk, keys and taps, at
// every size): heap 800 B and stack 1,780 B at most. Each gets at most 50 %
// more, rounded to 256 bytes; `dsn check` fails under 10 % over and warns
// past 50 %.
xpui_dessen::heap!(1024);
xpui_dessen::stack!(2560);

fn app() -> App {
    App::new(screen::Tally::default())
}

xpui_dessen::main!(app);
