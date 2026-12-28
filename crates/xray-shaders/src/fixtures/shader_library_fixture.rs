use xray_chunk::{ChunkReadWrite, ChunkReader, ChunkWriter};
use xrf_error::XrfResult;

use crate::library::{ShaderBlender, ShaderLibraryFile};

/// Writer of a `shaders.xr` holding only the blenders a test needs.
pub struct ShaderLibraryFixture;

impl ShaderLibraryFixture {
  /// Writes a library of exactly these blenders, in this order.
  pub fn library<B: Clone + Into<ShaderBlender>>(blenders: &[B]) -> XrfResult<Vec<u8>> {
    let mut chunk: ChunkWriter = ChunkWriter::new();

    for (index, blender) in blenders.iter().enumerate() {
      let mut blender_writer: ChunkWriter = ChunkWriter::new();

      blender.clone().into().write(&mut blender_writer)?;
      blender_writer.flush_chunk_into(&mut chunk, index as u32)?;
    }

    chunk.flush_chunk_into_buffer(ShaderLibraryFile::BLENDERS_CHUNK_ID)
  }

  /// Reads a library back from bytes.
  pub fn read(bytes: &[u8]) -> XrfResult<ShaderLibraryFile> {
    ShaderLibraryFile::read_from_chunk(&mut ChunkReader::from_bytes(bytes)?)
  }
}
