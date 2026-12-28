#![doc = include_str!("../README.md")]

mod platform;
mod process;
mod process_activity;
mod process_library;
mod process_memory;
#[cfg(test)]
mod tests;

pub use crate::process::Process;
pub use crate::process_activity::ProcessActivity;
pub use crate::process_library::ProcessLibrary;
pub use crate::process_memory::ProcessMemory;
