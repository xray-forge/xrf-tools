#![doc = include_str!("../README.md")]

pub(crate) mod arguments;
mod icon_group;
pub(crate) mod icon_rendering;
pub(crate) mod render;
pub(crate) mod render_items;

#[cfg(test)]
mod tests;

pub use icon_group::IconGroup;
