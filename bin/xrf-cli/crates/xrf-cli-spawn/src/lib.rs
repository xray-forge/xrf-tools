#![doc = include_str!("../README.md")]

pub(crate) mod build;
#[cfg(test)]
pub(crate) mod fixtures;
pub(crate) mod info;
mod spawn_file_format;
mod spawn_group;
#[cfg(test)]
mod tests;

pub use spawn_group::SpawnGroup;
