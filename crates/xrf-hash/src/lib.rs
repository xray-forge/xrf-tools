#![doc = include_str!("../README.md")]

pub(crate) mod checksum;
pub(crate) mod content;
pub(crate) mod digest_hex;

pub use crate::checksum::crc32::Crc32;
pub use crate::checksum::fnv1a::Fnv1a;
pub use crate::content::content_guid::ContentGuid;
pub use crate::content::content_hash::ContentHash;
pub use crate::content::content_key::ContentKey;
pub use crate::content::content_key_hasher::ContentKeyHasher;
pub use crate::digest_hex::DigestHex;
/// The CRC-32 of content streamed in pieces, as [`Crc32::of`] gives it whole.
pub use crc32fast::Hasher as Crc32Hasher;
/// The hasher a map's keys and in-memory values are hashed by: `rustc-hash`'s Fx, its builder and its state.
pub use rustc_hash::{FxBuildHasher, FxHasher};
