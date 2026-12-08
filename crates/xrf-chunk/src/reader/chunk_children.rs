use crate::reader::chunk_reader::ChunkReader;
use crate::reader::chunk_trailing::ChunkTrailing;
use crate::source::chunk_data_source::ChunkDataSource;

/// The children a tolerant walk read, and the bytes after the last well-formed one when the walk stopped early.
///
/// Produced by [`ChunkReader::read_children_with_trailing`].
pub struct ChunkChildren<T: ChunkDataSource> {
  /// Every well-formed child, in stored order.
  pub chunks: Vec<ChunkReader<T>>,
  /// The bytes no child accounts for, or `None` when the children fill the chunk.
  pub trailing: Option<ChunkTrailing<T>>,
}
