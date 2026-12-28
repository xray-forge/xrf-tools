use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_error::XrfResult;

/// One triangle of the collision mesh the SDK exports beside a static visual: three indices into collision vertices
/// shared by every part of the object (`CExportObjectOGF::Export`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OgfCollisionFace {
  pub vertices: [u32; 3],
}

impl OgfCollisionFace {
  /// Bytes of one face.
  pub const SERIALIZED_SIZE: u64 = 3 * 4;
}

impl ChunkReadWrite for OgfCollisionFace {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Ok(Self {
      vertices: [reader.read_u32()?, reader.read_u32()?, reader.read_u32()?],
    })
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    for vertex in self.vertices {
      writer.write_u32(vertex)?;
    }

    Ok(())
  }
}
