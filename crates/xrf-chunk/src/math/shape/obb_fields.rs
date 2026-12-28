use xrf_error::XrfResult;
use xrf_math::Obb;

use crate::field::chunk_field_reader::ChunkFieldReader;
use crate::field::chunk_field_writer::ChunkFieldWriter;
use crate::read_write::chunk_field_read_write::ChunkFieldReadWrite;

/// Stored as the rotation's rows, the centre, then the half sizes, each a vector.
impl ChunkFieldReadWrite for Obb {
  #[inline]
  fn read_fields<R: ChunkFieldReader>(reader: &mut R) -> XrfResult<Self> {
    Ok(Self {
      rotation: [reader.read_xr()?, reader.read_xr()?, reader.read_xr()?],
      center: reader.read_xr()?,
      half_extents: reader.read_xr()?,
    })
  }

  #[inline]
  fn write_fields<W: ChunkFieldWriter>(&self, writer: &mut W) -> XrfResult {
    for row in &self.rotation {
      writer.write_xr(row)?;
    }

    writer.write_xr(&self.center)?;
    writer.write_xr(&self.half_extents)
  }
}
