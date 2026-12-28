use xrf_error::XrfResult;
use xrf_math::Color;

use crate::field::chunk_field_reader::ChunkFieldReader;
use crate::field::chunk_field_writer::ChunkFieldWriter;
use crate::read_write::chunk_field_read_write::ChunkFieldReadWrite;

/// Stored as four floats, red first.
impl ChunkFieldReadWrite for Color {
  #[inline]
  fn read_fields<R: ChunkFieldReader>(reader: &mut R) -> XrfResult<Self> {
    Ok(Self {
      r: reader.read_f32()?,
      g: reader.read_f32()?,
      b: reader.read_f32()?,
      a: reader.read_f32()?,
    })
  }

  #[inline]
  fn write_fields<W: ChunkFieldWriter>(&self, writer: &mut W) -> XrfResult {
    writer.write_f32(self.r)?;
    writer.write_f32(self.g)?;
    writer.write_f32(self.b)?;
    writer.write_f32(self.a)
  }
}

#[cfg(test)]
mod tests {
  use xrf_error::XrfResult;
  use xrf_math::Color;

  use crate::{ChunkReadWrite, ChunkReader, ChunkWriter};

  #[test]
  fn reads_back_what_it_writes_red_first() -> XrfResult {
    let original: Color = Color::new(0.25, 0.5, 0.75, 1.0);
    let mut writer: ChunkWriter = ChunkWriter::new();

    original.write(&mut writer)?;

    assert_eq!(writer.bytes_written() as u64, Color::SERIALIZED_SIZE);
    assert_eq!(&writer.buffer[..4], &0.25_f32.to_le_bytes());
    assert_eq!(Color::read(&mut ChunkReader::from_bytes(&writer.buffer)?)?, original);

    Ok(())
  }
}
