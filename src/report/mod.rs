//! What an app costs: the bytes on the card, the memory it asks for and where
//! it goes, which boards can run it, and its largest functions and data.

pub mod boards;
pub mod footprint;
pub mod numbers;
pub mod peaks;
pub mod text;

#[cfg(test)]
mod tests;
