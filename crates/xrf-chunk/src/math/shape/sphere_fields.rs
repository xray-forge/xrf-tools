use xrf_error::XrfResult;
use xrf_math::Sphere;

use crate::field::chunk_field_reader::ChunkFieldReader;
use crate::field::chunk_field_writer::ChunkFieldWriter;
use crate::read_write::chunk_field_read_write::ChunkFieldReadWrite;

/// Stored as the centre, then the radius: the raw bytes of an `Fsphere`, or the vector and float fields that
/// `CSE_Shape::cform_write` gives an ini stream.
impl ChunkFieldReadWrite for Sphere {
  #[inline]
  fn read_fields<R: ChunkFieldReader>(reader: &mut R) -> XrfResult<Self> {
    Ok(Self {
      center: reader.read_xr()?,
      radius: reader.read_f32()?,
    })
  }

  #[inline]
  fn write_fields<W: ChunkFieldWriter>(&self, writer: &mut W) -> XrfResult {
    writer.write_xr(&self.center)?;
    writer.write_f32(self.radius)
  }
}
