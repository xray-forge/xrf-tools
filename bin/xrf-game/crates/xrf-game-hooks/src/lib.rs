#![doc = include_str!("../README.md")]

pub(crate) mod hook;

#[cfg(test)]
mod tests;

pub use crate::hook::hook::Hook;
pub use crate::hook::hook_kind::HookKind;
pub use crate::hook::hook_listing::HookListing;
