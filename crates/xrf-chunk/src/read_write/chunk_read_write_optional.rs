use xrf_error::XrfResult;

use crate::reader::chunk_reader::ChunkReader;
use crate::source::chunk_data_source::ChunkDataSource;
use crate::writer::chunk_writer::ChunkWriter;

/// A typed payload a format may leave out, read back as `None` when absent.
///
/// The format decides how absence is stored, such as a leading presence flag.
pub trait ChunkReadWriteOptional: Sized {
  fn read_optional<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Option<Self>>;

  fn write_optional(writer: &mut ChunkWriter, it: Option<&Self>) -> XrfResult;
}
