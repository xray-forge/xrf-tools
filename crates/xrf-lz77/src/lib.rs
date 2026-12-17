#![doc = include_str!("../README.md")]

pub(crate) mod match_bytes;
pub(crate) mod match_chains;

pub use crate::match_bytes::MatchBytes;
pub use crate::match_chains::MatchChains;
