#![doc = include_str!("../README.md")]

pub(crate) mod compile;
pub(crate) mod decompile;
mod object_group;
pub(crate) mod verify;

pub use object_group::ObjectGroup;
