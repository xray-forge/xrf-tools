#![doc = include_str!("../README.md")]

pub(crate) mod decode;
pub(crate) mod encode;
pub(crate) mod lz4_constants;

pub use crate::decode::Lz4Decoder;
pub use crate::encode::Lz4Encoder;
