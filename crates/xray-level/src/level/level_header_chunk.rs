use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_error::XrfResult;

/// Header of a `level` file, `hdrLEVEL`, stored in its `fsL_HEADER` chunk.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelHeaderChunk {
  pub xrlc_version: u16,
  pub xrlc_quality: u16,
}

impl LevelHeaderChunk {
  pub const CHUNK_ID: u32 = 1;
}

impl ChunkReadWrite for LevelHeaderChunk {
  /// Reads the header.
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Ok(Self {
      xrlc_version: reader.read_u16()?,
      xrlc_quality: reader.read_u16()?,
    })
  }

  /// Writes the header.
  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_u16(self.xrlc_version)?;
    writer.write_u16(self.xrlc_quality)?;

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use xray_chunk::{ChunkReadWrite, ChunkReader, ChunkWriter};
  use xrf_error::XrfResult;
  use xrf_testing::{FileSlice, GeneratedResources};

  use crate::level::level_header_chunk::LevelHeaderChunk;

  #[test]
  fn test_read_write() -> XrfResult {
    let filename: String = String::from("read_write.chunk");
    let mut writer: ChunkWriter = ChunkWriter::new();

    let original: LevelHeaderChunk = LevelHeaderChunk {
      xrlc_version: 14,
      xrlc_quality: 1,
    };

    original.write(&mut writer)?;

    assert_eq!(writer.bytes_written(), 4);

    writer.flush_chunk_into(
      &mut GeneratedResources::overwrite(&GeneratedResources::sample_name(file!(), &filename))?,
      LevelHeaderChunk::CHUNK_ID,
    )?;

    let file: FileSlice = GeneratedResources::open_slice(&GeneratedResources::sample_name(file!(), &filename))?;

    let mut reader: ChunkReader = ChunkReader::from_slice(file)?
      .read_child_by_index(0)
      .expect("0 index chunk to exist");

    assert_eq!(LevelHeaderChunk::read(&mut reader)?, original);

    Ok(())
  }
}
