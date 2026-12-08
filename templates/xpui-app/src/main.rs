//! Tally: a number, a button that adds one, and one that starts again. A
//! starting point for a dessen app on xpui; replace it with yours.

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

extern crate alloc;

mod screen;

use xpui::App;

// Heap and stack for the VM, about 30 % over what the walks use at most:
// `dsn test --peaks` measures it, and `dsn check` fails under 10 % over.
dessen::heap!(800);
dessen::stack!(2816);

fn app() -> App {
    App::new(screen::Tally::default())
}

xpui_dessen::main!(app);
