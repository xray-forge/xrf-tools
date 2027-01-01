#![doc = include_str!("../README.md")]

#[cfg(test)]
mod fixtures;
mod standard_stream;
mod terminal_output;
mod terminal_stream;

pub use crate::standard_stream::StandardStream;
pub use crate::terminal_output::TerminalOutput;
