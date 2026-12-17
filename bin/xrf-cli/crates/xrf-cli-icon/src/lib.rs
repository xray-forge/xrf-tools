#![doc = include_str!("../README.md")]

pub(crate) mod arguments;
mod icon_group;
pub(crate) mod icon_rendering;
pub(crate) mod item_tree;
pub(crate) mod render;
pub(crate) mod render_items;
pub(crate) mod render_sheet;

#[cfg(test)]
mod tests;

pub use icon_group::IconGroup;
