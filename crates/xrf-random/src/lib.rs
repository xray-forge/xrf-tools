#![doc = include_str!("../README.md")]

pub(crate) mod philox;
pub(crate) mod stream;

#[cfg(test)]
mod tests;

pub use crate::stream::random_address::RandomAddress;
pub use crate::stream::random_stream::RandomStream;
