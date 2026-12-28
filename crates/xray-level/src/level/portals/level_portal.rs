use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_error::{XrfError, XrfResult};
use xrf_math::Vector3d;

/// One portal of a compiled level, the polygon two sectors see each other through.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelPortal {
  /// Sector on the facing side, by index in the sectors chunk.
  pub sector_front: u16,
  /// Sector behind, by index in the sectors chunk.
  pub sector_back: u16,
  /// Vertices of the record; only the first [`Self::vertex_count`] are the portal.
  pub vertices: Vec<Vector3d>,
  pub vertex_count: u32,
}

impl LevelPortal {
  /// Vertices a `Poly` has room for, `svector<Fvector, 6>`.
  pub const MAXIMUM_VERTICES: usize = 6;

  /// Bytes one record occupies: two ids, six vectors, and the count.
  pub const SERIALIZED_SIZE: u64 = 2 + 2 + (Self::MAXIMUM_VERTICES as u64 * 12) + 4;

  /// Returns the vertices the portal spans, or `None` when its count is not a polygon's.
  pub fn get_polygon(&self) -> Option<&[Vector3d]> {
    self.vertices.get(..self.vertex_count as usize)
  }

  /// Returns whether the count is a polygon's: at least three vertices, and no more than the record holds.
  pub const fn is_polygon(&self) -> bool {
    self.vertex_count >= 3 && self.vertex_count as usize <= Self::MAXIMUM_VERTICES
  }
}

impl ChunkReadWrite for LevelPortal {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let sector_front: u16 = reader.read_u16()?;
    let sector_back: u16 = reader.read_u16()?;
    let vertices: Vec<Vector3d> = reader.read_records(Self::MAXIMUM_VERTICES as u64, "level portal vertices")?;

    Ok(Self {
      sector_back,
      sector_front,
      vertex_count: reader.read_u32()?,
      vertices,
    })
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    if self.vertices.len() != Self::MAXIMUM_VERTICES {
      return Err(XrfError::invalid(format!(
        "Unexpected level portal of {} vertices, where the record has room for exactly {}",
        self.vertices.len(),
        Self::MAXIMUM_VERTICES
      )));
    }

    writer.write_u16(self.sector_front)?;
    writer.write_u16(self.sector_back)?;
    writer.write_records(&self.vertices)?;
    writer.write_u32(self.vertex_count)?;

    Ok(())
  }
}
