use crate::reader::chunk_reader::ChunkReader;
use crate::reader::chunk_trailing::ChunkTrailing;
use crate::source::chunk_data_source::ChunkDataSource;

/// Children read by [`ChunkReader::read_children_with_trailing`], and the bytes left when the walk stopped early.
pub struct ChunkChildren<T: ChunkDataSource> {
  /// Every well-formed child, in stored order.
  pub chunks: Vec<ChunkReader<T>>,
  /// Bytes after the last well-formed child, or `None` when the children fill the chunk.
  pub trailing: Option<ChunkTrailing<T>>,
}
