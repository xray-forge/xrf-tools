#![doc = include_str!("../README.md")]

pub(crate) mod decode;
pub(crate) mod encode;
pub(crate) mod lzo_constants;

pub use crate::decode::LzoDecoder;
pub use crate::encode::LzoEncoder;
