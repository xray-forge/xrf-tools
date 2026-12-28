use xrf_error::XrfResult;
use xrf_math::Vector2d;

use crate::field::chunk_field_reader::ChunkFieldReader;
use crate::field::chunk_field_writer::ChunkFieldWriter;
use crate::read_write::chunk_field_read_write::ChunkFieldReadWrite;

/// Stored as two floats, as the engine writes one with two `w_float`.
impl ChunkFieldReadWrite for Vector2d<f32> {
  #[inline]
  fn read_fields<R: ChunkFieldReader>(reader: &mut R) -> XrfResult<Self> {
    Ok(Self {
      x: reader.read_f32()?,
      y: reader.read_f32()?,
    })
  }

  #[inline]
  fn write_fields<W: ChunkFieldWriter>(&self, writer: &mut W) -> XrfResult {
    writer.write_f32(self.x)?;
    writer.write_f32(self.y)
  }
}

#[cfg(test)]
mod tests {
  use xrf_error::XrfResult;
  use xrf_math::Vector2d;

  use crate::{ChunkReadWrite, ChunkReader, ChunkWriter};

  #[test]
  fn reads_back_what_it_writes() -> XrfResult {
    let original: Vector2d = Vector2d::new(0.25, -1.5);
    let mut writer: ChunkWriter = ChunkWriter::new();

    original.write(&mut writer)?;

    assert_eq!(writer.bytes_written() as u64, Vector2d::SERIALIZED_SIZE);
    assert_eq!(Vector2d::read(&mut ChunkReader::from_bytes(&writer.buffer)?)?, original);

    Ok(())
  }
}
