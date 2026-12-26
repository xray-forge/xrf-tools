#![doc = include_str!("../README.md")]

pub(crate) mod checksum;
pub(crate) mod content;
pub(crate) mod digest_hex;

/// CRC-32 over content streamed in pieces, with the same result as [`Crc32::of`].
pub use crc32fast::Hasher as Crc32Hasher;
/// Hasher for map keys and other in-memory values: `rustc-hash`'s Fx, with its builder.
pub use rustc_hash::{FxBuildHasher, FxHasher};

pub use crate::checksum::crc32::Crc32;
pub use crate::checksum::fnv1a::Fnv1a;
pub use crate::content::content_guid::ContentGuid;
pub use crate::content::content_key::ContentKey;
pub use crate::content::content_key_hasher::ContentKeyHasher;
pub use crate::digest_hex::DigestHex;
