//! Tally: a number, a button that adds one, and one that starts again. A
//! starting point for a dessen app on xpui; replace it with yours.

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

extern crate alloc;

mod screen;

use xpui::App;

// Heap and stack for the VM, measured with room to spare: `dsn report --peaks`
// measures what the app really uses.
dessen::heap!(2048);
dessen::stack!(4096);

fn app() -> App {
    App::new(screen::Tally::default())
}

xpui_dessen::main!(app);
