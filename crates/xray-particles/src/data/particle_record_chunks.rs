use xray_chunk::{ChunkDataSource, ChunkReader};
use xrf_error::{XrfError, XrfResult};

/// Reads the chunks of an effect or a group, naming the one that fails.
pub(crate) struct ParticleRecordChunks;

impl ParticleRecordChunks {
  /// Reads a required chunk, naming it in the error when it is missing or malformed.
  pub(crate) fn read_required<D: ChunkDataSource, R>(
    chunks: &[ChunkReader<D>],
    id: u32,
    name: &str,
    read: impl FnOnce(&mut ChunkReader<D>) -> XrfResult<R>,
  ) -> XrfResult<R> {
    ChunkReader::find_required_by_id(chunks, id)
      .and_then(|mut chunk| read(&mut chunk))
      .map_err(|error| XrfError::invalid(format!("Failed to read particle {name} chunk: {error}")))
  }

  /// Reads an optional chunk: `None` when absent, or an error naming it when malformed.
  pub(crate) fn read_optional<D: ChunkDataSource, R>(
    chunks: &[ChunkReader<D>],
    id: u32,
    name: &str,
    read: impl FnOnce(&mut ChunkReader<D>) -> XrfResult<R>,
  ) -> XrfResult<Option<R>> {
    ChunkReader::read_optional_by_id(chunks, id, read)
      .map_err(|error| XrfError::invalid(format!("Failed to read particle {name} chunk: {error}")))
  }
}
