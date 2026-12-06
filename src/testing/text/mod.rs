//! Text helpers shaped like Python's, so the messages read exactly as dessen's
//! screen tests always have (`screen_test.py`, then `dessen test`): `repr()`,
//! difflib's unified diff (its `SequenceMatcher`, ported), `str.splitlines()`
//! and `shlex.split()`.

pub mod diff;
pub mod repr;
pub mod split;

#[cfg(test)]
mod tests;
