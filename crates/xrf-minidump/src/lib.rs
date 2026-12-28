#![doc = include_str!("../README.md")]

mod module;
mod report;
mod symbols;
#[cfg(test)]
mod tests;
mod unwind;

mod crash_dump;

pub use crash_dump::CrashDump;
pub use report::{CrashDumpFrame, CrashDumpModule, CrashDumpReport, CrashDumpThread, SymbolsState};
pub use symbols::SymbolDirectories;
