use xrf_error::XrfResult;
use xrf_math::Matrix4x4;

use crate::field::chunk_field_reader::ChunkFieldReader;
use crate::field::chunk_field_writer::ChunkFieldWriter;
use crate::read_write::chunk_field_read_write::ChunkFieldReadWrite;

/// Stored as sixteen floats, row by row.
impl ChunkFieldReadWrite for Matrix4x4 {
  #[inline]
  fn read_fields<R: ChunkFieldReader>(reader: &mut R) -> XrfResult<Self> {
    let mut values: [f32; Self::ELEMENTS] = [0.0; Self::ELEMENTS];

    for value in &mut values {
      *value = reader.read_f32()?;
    }

    Ok(Self { values })
  }

  #[inline]
  fn write_fields<W: ChunkFieldWriter>(&self, writer: &mut W) -> XrfResult {
    for value in self.values {
      writer.write_f32(value)?;
    }

    Ok(())
  }
}
