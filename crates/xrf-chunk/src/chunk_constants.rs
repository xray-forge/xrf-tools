//! Layout of the chunk header every chunked X-Ray format shares.

/// Bytes of a chunk's id field.
pub const CHUNK_ID_FIELD_SIZE: u64 = 4;

/// Bytes of a chunk's size field.
pub const CHUNK_SIZE_FIELD_SIZE: u64 = 4;

/// Bytes of a chunk header, before the payload.
pub const CHUNK_HEADER_SIZE: u64 = CHUNK_ID_FIELD_SIZE + CHUNK_SIZE_FIELD_SIZE;

/// High bit of a chunk id, set when the payload is compressed: `CFS_CompressMark` in `xrCore/FS.h`.
pub const CHUNK_ID_COMPRESSED_MASK: u32 = 1 << 31;

/// Mask that clears the compression flag from a chunk id.
///
/// The engine compares ids with the flag cleared (`xrCore/FS.h`), so an exact comparison would miss chunks it finds.
pub const CHUNK_ID_MASK: u32 = !CHUNK_ID_COMPRESSED_MASK;
