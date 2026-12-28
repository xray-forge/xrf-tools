use xrf_error::XrfResult;
use xrf_math::Cylinder;

use crate::field::chunk_field_reader::ChunkFieldReader;
use crate::field::chunk_field_writer::ChunkFieldWriter;
use crate::read_write::chunk_field_read_write::ChunkFieldReadWrite;

/// Stored as centre, axis, height, radius.
impl ChunkFieldReadWrite for Cylinder {
  #[inline]
  fn read_fields<R: ChunkFieldReader>(reader: &mut R) -> XrfResult<Self> {
    Ok(Self {
      center: reader.read_xr()?,
      direction: reader.read_xr()?,
      height: reader.read_f32()?,
      radius: reader.read_f32()?,
    })
  }

  #[inline]
  fn write_fields<W: ChunkFieldWriter>(&self, writer: &mut W) -> XrfResult {
    writer.write_xr(&self.center)?;
    writer.write_xr(&self.direction)?;
    writer.write_f32(self.height)?;
    writer.write_f32(self.radius)
  }
}
