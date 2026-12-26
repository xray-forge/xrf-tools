use xrf_error::XrfError;

use crate::source::chunk_data_source::ChunkDataSource;

/// Bytes after the last well-formed child of a chunk, returned by [`crate::ChunkReader::read_children_with_trailing`].
///
/// Each format decides whether to accept these bytes, since X-Ray loaders differ on whether a declared chunk size
/// bounds the read. A caller that cannot accept them returns [`Self::error`].
pub struct ChunkTrailing<T: ChunkDataSource> {
  /// Offset of the first trailing byte, in the coordinates of the reader that produced it.
  pub position: u64,
  pub size: u64,
  /// Window over the trailing bytes, cut from the same source.
  pub data: T,
  /// Error [`crate::ChunkReader::read_children`] would have returned for them.
  pub error: XrfError,
}
