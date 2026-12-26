use xrf_chunk::{ChunkDataSource, ChunkReader};
use xrf_error::XrfResult;
use xrf_level::LevelGeomFile;
use xrf_spawn::LevelSpawnFile;

/// Container that can be read from any chunk data source.
pub trait ArchiveEntryContainer: Sized {
  /// Reads the container from a chunk reader.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not this container.
  fn read_container<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self>;
}

impl ArchiveEntryContainer for LevelGeomFile {
  fn read_container<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Self::read_from_chunk::<D>(reader)
  }
}

impl ArchiveEntryContainer for LevelSpawnFile {
  fn read_container<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Self::read_from_chunk::<D>(reader)
  }
}
