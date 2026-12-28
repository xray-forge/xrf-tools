use xrf_bytes::LittleEndian;
use xrf_error::XrfResult;
use xrf_math::Vector3d;

use crate::field::chunk_field_reader::ChunkFieldReader;
use crate::field::chunk_field_writer::ChunkFieldWriter;
use crate::read_write::chunk_field_read_write::ChunkFieldReadWrite;
use crate::read_write::chunk_record::ChunkRecord;

/// Stored as `w_vec3` writes an `Fvector`: three floats as one value.
impl ChunkFieldReadWrite for Vector3d<f32> {
  #[inline]
  fn read_fields<R: ChunkFieldReader>(reader: &mut R) -> XrfResult<Self> {
    Ok(Self::from(reader.read_vector3()?))
  }

  #[inline]
  fn write_fields<W: ChunkFieldWriter>(&self, writer: &mut W) -> XrfResult {
    writer.write_vector3(self.to_array())
  }
}

/// Element of an `Fvector` array, such as a collision form's vertices.
impl ChunkRecord<12> for Vector3d<f32> {
  #[inline]
  fn decode(bytes: &[u8; 12]) -> Self {
    Self::new(
      LittleEndian::read_f32(&bytes[0..4]),
      LittleEndian::read_f32(&bytes[4..8]),
      LittleEndian::read_f32(&bytes[8..12]),
    )
  }

  #[inline]
  fn encode(&self) -> [u8; 12] {
    let mut bytes: [u8; 12] = [0; 12];

    LittleEndian::write_f32(&mut bytes[0..4], self.x);
    LittleEndian::write_f32(&mut bytes[4..8], self.y);
    LittleEndian::write_f32(&mut bytes[8..12], self.z);

    bytes
  }
}

#[cfg(test)]
mod tests {
  use xrf_error::XrfResult;
  use xrf_math::Vector3d;
  use xrf_testing::{FileSlice, GeneratedResources};

  use crate::{ChunkReadWrite, ChunkReader, ChunkRecord, ChunkWriter};

  #[test]
  fn reads_back_what_it_writes() -> XrfResult {
    let filename: String = String::from("read_write.chunk");
    let mut writer: ChunkWriter = ChunkWriter::new();

    let original: Vector3d = Vector3d { x: 1.5, y: 2.7, z: 3.2 };

    original.write(&mut writer)?;

    assert_eq!(writer.bytes_written(), 12);

    let bytes_written: usize = writer.flush_chunk_into(
      &mut GeneratedResources::overwrite(&GeneratedResources::sample_name(file!(), &filename))?,
      0,
    )?;

    assert_eq!(bytes_written, 12);

    let file: FileSlice = GeneratedResources::open_slice(&GeneratedResources::sample_name(file!(), &filename))?;

    assert_eq!(file.bytes_remaining(), 12 + 8);

    let mut reader: ChunkReader = ChunkReader::from_slice(file)?
      .read_child_by_index(0)
      .expect("0 index chunk to exist");

    assert_eq!(Vector3d::read(&mut reader)?, original);

    Ok(())
  }

  #[test]
  fn encodes_as_a_record_the_bytes_it_writes_as_fields() -> XrfResult {
    let original: Vector3d = Vector3d::new(1.5, -2.7, 3.2);
    let mut writer: ChunkWriter = ChunkWriter::new();

    original.write(&mut writer)?;

    assert_eq!(writer.buffer, original.encode());
    assert_eq!(Vector3d::decode(&original.encode()), original);

    Ok(())
  }
}
