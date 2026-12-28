use std::io::Write;

use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter};
use xrf_error::XrfResult;

/// Texture and shader names of a visual, `OGF_TEXTURE`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OgfTextureChunk {
  pub texture_name: String,
  pub shader_name: String,
  /// Bytes after the two names, kept so the chunk writes back as read. The engine never reads them
  /// (`dxRender_Visual::Load`, `FBasicVisual.cpp`); some exporters pad the chunk with zeros, as 31 shipped visuals do.
  pub trailing: Vec<u8>,
}

impl OgfTextureChunk {
  pub const CHUNK_ID: u32 = 2;
}

impl ChunkReadWrite for OgfTextureChunk {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Ok(Self {
      texture_name: reader.read_w1251_string()?,
      shader_name: reader.read_w1251_string()?,
      trailing: reader.read_remaining()?,
    })
  }

  /// Writes the chunk back exactly as read, trailing bytes included.
  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_w1251_string(&self.texture_name)?;
    writer.write_w1251_string(&self.shader_name)?;
    writer.write_all(&self.trailing)?;

    Ok(())
  }
}
