//! Short hashes a format or a name pins: the CRC-32 a file records beside its bytes, and the FNV-1a a name or a
//! description is told apart by.

pub(crate) mod crc32;
pub(crate) mod fnv1a;
