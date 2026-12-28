#![doc = include_str!("../README.md")]

pub(crate) mod declared_count;
pub(crate) mod format_width;
pub(crate) mod little_endian;

pub use crate::declared_count::DeclaredCount;
pub use crate::format_width::FormatWidth;
pub use crate::little_endian::LittleEndian;
