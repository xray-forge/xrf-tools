use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_error::XrfResult;

/// One triangle of a sound environment mesh, a `CDB::TRI` whose packed word names the environment on either side
/// (`CSoundRender_Scene::set_geometry_env`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSndEnvFace {
  /// Corners, by index into the mesh's vertices.
  pub vertices: [u32; 3],
  /// Environment in front of the face, by index into the file's names, from the low half of the word. The level editor
  /// writes a volume's outer environment here.
  pub front: u16,
  /// Environment behind the face, from the high half: the volume's inner environment.
  pub back: u16,
}

impl LevelSndEnvFace {
  /// Bytes one face occupies: three vertex indices and the packed word.
  pub const SERIALIZED_SIZE: u64 = 16;
}

impl ChunkReadWrite for LevelSndEnvFace {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let vertices: [u32; 3] = [reader.read_u32()?, reader.read_u32()?, reader.read_u32()?];
    let packed: u32 = reader.read_u32()?;

    Ok(Self {
      vertices,
      front: (packed & 0xFFFF) as u16,
      back: (packed >> 16) as u16,
    })
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    for vertex in self.vertices {
      writer.write_u32(vertex)?;
    }

    writer.write_u32(u32::from(self.front) | (u32::from(self.back) << 16))?;

    Ok(())
  }
}
