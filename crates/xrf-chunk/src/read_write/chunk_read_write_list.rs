use xrf_error::XrfResult;

use crate::reader::chunk_reader::ChunkReader;
use crate::source::chunk_data_source::ChunkDataSource;
use crate::writer::chunk_writer::ChunkWriter;

/// A typed payload a format stores as a repeated sequence, read and written as one list.
///
/// The format decides the framing: a count, one child chunk per entry, or records up to the end.
pub trait ChunkReadWriteList: Sized {
  fn read_list<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Vec<Self>>;

  fn write_list(writer: &mut ChunkWriter, list: &[Self]) -> XrfResult;
}
