use xrf_error::XrfResult;
use xrf_math::Aabb;

use crate::field::chunk_field_reader::ChunkFieldReader;
use crate::field::chunk_field_writer::ChunkFieldWriter;
use crate::read_write::chunk_field_read_write::ChunkFieldReadWrite;

/// Stored as the lowest corner, then the highest.
impl ChunkFieldReadWrite for Aabb {
  #[inline]
  fn read_fields<R: ChunkFieldReader>(reader: &mut R) -> XrfResult<Self> {
    Ok(Self {
      min: reader.read_xr()?,
      max: reader.read_xr()?,
    })
  }

  #[inline]
  fn write_fields<W: ChunkFieldWriter>(&self, writer: &mut W) -> XrfResult {
    writer.write_xr(&self.min)?;
    writer.write_xr(&self.max)
  }
}
