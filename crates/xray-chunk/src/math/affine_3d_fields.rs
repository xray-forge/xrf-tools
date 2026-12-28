use xrf_error::XrfResult;
use xrf_math::Affine3d;

use crate::field::chunk_field_reader::ChunkFieldReader;
use crate::field::chunk_field_writer::ChunkFieldWriter;
use crate::read_write::chunk_field_read_write::ChunkFieldReadWrite;

/// Stored as `w_matrix` writes it: four rows, each a vector.
impl ChunkFieldReadWrite for Affine3d {
  #[inline]
  fn read_fields<R: ChunkFieldReader>(reader: &mut R) -> XrfResult<Self> {
    Ok(Self {
      x_axis: reader.read_xr()?,
      y_axis: reader.read_xr()?,
      z_axis: reader.read_xr()?,
      translation: reader.read_xr()?,
    })
  }

  #[inline]
  fn write_fields<W: ChunkFieldWriter>(&self, writer: &mut W) -> XrfResult {
    writer.write_xr(&self.x_axis)?;
    writer.write_xr(&self.y_axis)?;
    writer.write_xr(&self.z_axis)?;
    writer.write_xr(&self.translation)
  }
}

#[cfg(test)]
mod tests {
  use xrf_error::XrfResult;
  use xrf_math::{Affine3d, Vector3d};

  use crate::{ChunkReadWrite, ChunkReader, ChunkWriter};

  #[test]
  fn reads_back_what_it_writes_in_the_engine_order() -> XrfResult {
    let original: Affine3d = Affine3d {
      x_axis: Vector3d::new(2.0, 0.0, 0.0),
      y_axis: Vector3d::new(0.0, 0.0, 3.0),
      z_axis: Vector3d::new(0.0, -1.0, 0.0),
      translation: Vector3d::new(10.0, 20.0, 30.0),
    };
    let mut writer: ChunkWriter = ChunkWriter::new();

    original.write(&mut writer)?;

    assert_eq!(writer.bytes_written() as u64, Affine3d::SERIALIZED_SIZE);
    assert_eq!(&writer.buffer[..4], &2.0_f32.to_le_bytes(), "i comes first");
    assert_eq!(Affine3d::read(&mut ChunkReader::from_bytes(&writer.buffer)?)?, original);

    Ok(())
  }
}
