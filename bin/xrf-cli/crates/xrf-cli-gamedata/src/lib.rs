#![doc = include_str!("../README.md")]

pub(crate) mod compare;
pub(crate) mod compile;
pub(crate) mod decompile;
mod exclude_argument;
mod findings_printer;
mod gamedata_group;
pub(crate) mod list;
pub(crate) mod verify;

pub use gamedata_group::GamedataGroup;
