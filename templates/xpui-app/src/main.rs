//! Tally: a number, a button that adds one, and one that starts again. A
//! starting point for a dessen app on xpui; replace it with yours.

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

extern crate alloc;

mod screen;

use xpui::App;

// Heap and stack for the VM, 10 % to 50 % over what the walks use at most:
// `dsn test --peaks` measures it, and `dsn check` fails under 10 % over and
// warns past 50 %.
xpui_dessen::heap!(800);
xpui_dessen::stack!(2288);

fn app() -> App {
    App::new(screen::Tally::default())
}

xpui_dessen::main!(app);
