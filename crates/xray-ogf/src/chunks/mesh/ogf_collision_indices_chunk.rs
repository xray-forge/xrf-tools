use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter};
use xrf_error::XrfResult;

use crate::data::ogf_collision_face::OgfCollisionFace;

/// Collision triangles the SDK exports beside a static visual, `OGF_COLLISION_INDICES`: faces indexing
/// [`crate::OgfCollisionVerticesChunk`], counted by the chunk's size. No engine loader reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OgfCollisionIndicesChunk {
  pub faces: Vec<OgfCollisionFace>,
}

impl OgfCollisionIndicesChunk {
  /// `OGF_COLLISION_INDICES` (`xrCore/FMesh.hpp`).
  pub const CHUNK_ID: u32 = 26;
}

impl ChunkReadWrite for OgfCollisionIndicesChunk {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Ok(Self {
      faces: reader.read_xr_records(OgfCollisionFace::SERIALIZED_SIZE, "ogf collision indices chunk")?,
    })
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    for face in &self.faces {
      writer.write_xr(face)?;
    }

    Ok(())
  }
}
