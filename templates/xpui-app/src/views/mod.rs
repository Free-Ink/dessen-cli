//! The views: the screen's parts, each a small component that takes ready
//! data and only turns it into pixels.
//!
//! - `counter`: the number, with Reset and Add One under it.

mod counter;

pub use counter::Counter;
