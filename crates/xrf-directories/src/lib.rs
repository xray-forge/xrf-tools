#![doc = include_str!("../README.md")]

pub(crate) mod data_cache;
pub(crate) mod data_directories;
pub(crate) mod install_layout;
#[cfg(test)]
mod tests;

pub use crate::data_cache::DataCache;
pub use crate::data_directories::DataDirectories;
pub use crate::install_layout::InstallLayout;
