#![doc = include_str!("../README.md")]

mod commands;
pub mod ipc;
pub mod plugin;
mod request;
mod round_trip;
mod verify;

pub use round_trip::{GamedataCompileSummary, GamedataDecompileSummary};
pub use verify::{GamedataCheckSummary, GamedataVerifySummary};
