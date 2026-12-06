//! dessen's desktop runner, compiled into dsn (build.rs, `native/`): one app
//! run in this process, with dessen's interpreter, FreeInk binding, desktop
//! services and FreeInk's renderer, as dessen's `build/dessen` runs it, giving
//! its trace lines, states and pictures.
//!
//! ```ignore
//! let (mut session, first) = Session::open(&Options::new("build/hello.bin"))?;
//! assert_eq!(first.state, State::Waiting);
//! let answer = session.events("c");
//! let picture = session.png();
//! ```
//!
//! # One session at a time
//!
//! dessen's runner keeps the random numbers' state in one variable of the
//! process (`host/Session.cpp`), so two sessions alive together would draw
//! from each other's numbers. [`Session::open`] refuses a second one while
//! the first is alive ([`Error::Busy`]): drop it first. A [`Session`] may move
//! to another thread, and cannot be shared between threads.
//!
//! Opening a session also sets `TZ=UTC` for the whole process, so the app's
//! clock reads the same on every machine.

pub mod answer;
mod ffi;
pub mod options;
pub mod session;

/// The runner's version, as `dessen --version` prints it: what screen-test
/// goldens record.
#[must_use]
pub fn version() -> &'static str {
    ffi::version()
}
