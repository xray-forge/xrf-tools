use std::io::Write;

use xrf_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter};
use xrf_error::XrfResult;
use xrf_utils::XrayEncoding;

/// Free-form ini text attached to a skeleton, `OGF_S_USERDATA` in the engine.
#[derive(Debug)]
pub struct OgfUserDataChunk {
  pub user_data: String,
}

impl OgfUserDataChunk {
  pub const CHUNK_ID: u32 = 17;
}

impl ChunkReadWrite for OgfUserDataChunk {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let bytes: Vec<u8> = reader.read_remaining()?;

    Ok(Self {
      user_data: XrayEncoding::WINDOWS_1251.decode_field(&bytes)?,
    })
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_all(&XrayEncoding::WINDOWS_1251.encode(&self.user_data)?)?;

    Ok(())
  }
}
