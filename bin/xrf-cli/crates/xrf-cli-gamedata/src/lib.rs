#![doc = include_str!("../README.md")]

mod asset_pattern_argument;
pub(crate) mod compare;
pub(crate) mod compile;
pub(crate) mod decompile;
mod findings_printer;
mod gamedata_group;
pub(crate) mod import_definitions;
pub(crate) mod list;
pub(crate) mod verify;

pub use gamedata_group::GamedataGroup;
