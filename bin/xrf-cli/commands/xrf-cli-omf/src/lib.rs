#![doc = include_str!("../README.md")]

pub(crate) mod duplicate_motion;
pub(crate) mod filter_motions;
pub(crate) mod info;
mod omf_group;
pub(crate) mod rename_motions;
pub(crate) mod repack;

pub use omf_group::OmfGroup;
