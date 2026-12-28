use xrf_error::XrfResult;

use crate::reader::chunk_reader::ChunkReader;
use crate::source::chunk_data_source::ChunkDataSource;
use crate::writer::chunk_writer::ChunkWriter;

/// A typed payload that reads itself from a chunk and writes itself back.
///
/// Reads from any data source, a file window or bytes in memory. Writes into a [`ChunkWriter`] buffer, which the caller
/// frames and places.
pub trait ChunkReadWrite: Sized {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self>;

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult;
}
