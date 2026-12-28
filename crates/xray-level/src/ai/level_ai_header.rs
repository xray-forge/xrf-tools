use serde::{Deserialize, Serialize};
use uuid::Uuid;
use xray_chunk::{AiNodePosition, ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_error::XrfResult;
use xrf_math::{Aabb, Vector3d};

use crate::ai::level_ai_grid::LevelAiGrid;
use crate::ai::level_ai_node::LevelAiNode;

/// Header of a `level.ai`, `hdrNODES`.
///
/// The file is not chunked: `CLevelGraph` casts its pointer onto this structure, the first 56 bytes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelAiHeader {
  /// Node layout, a [`crate::LevelAiVersion`] number.
  pub version: u32,
  /// Nodes the file holds.
  pub count: u32,
  /// Side of one grid cell in metres, `cell_size`.
  pub size: f32,
  /// Vertical extent a node's packed height spreads over, `factor_y`.
  pub size_y: f32,
  /// Box the grid covers, `aabb`, with the first cell centred on its lowest corner.
  pub bounds: Aabb,
  /// Graph identity, which a spawn set built against this map also carries.
  pub guid: Uuid,
}

impl LevelAiHeader {
  /// Byte size of the header as laid out by the engine.
  pub const SIZE: u64 = 56;

  /// Returns the grid the nodes are packed over, checked to be one `CLevelGraph` can unpack.
  ///
  /// # Errors
  ///
  /// Returns an error where [`LevelAiGrid::new`] refuses the header's box and cell size.
  pub fn get_grid(&self) -> XrfResult<LevelAiGrid> {
    LevelAiGrid::new(&self.bounds, self.size)
  }

  /// Returns the cells along z, the stride of x in a packed cell (`m_row_length`), unchecked unlike [`Self::get_grid`].
  pub fn get_row_length(&self) -> u32 {
    LevelAiGrid::covering(&self.bounds, self.size).get_row_length()
  }

  /// Returns the cells along x (`m_column_length`), unchecked unlike [`Self::get_grid`].
  pub fn get_column_length(&self) -> u32 {
    LevelAiGrid::covering(&self.bounds, self.size).get_column_length()
  }

  /// Returns a node's world position: the centre of its cell at its packed height (`CLevelGraph::vertex_position`). The
  /// node's plane passes through it.
  pub fn get_node_position(&self, node: &LevelAiNode) -> Vector3d<f32> {
    let (x, z) = LevelAiGrid::covering(&self.bounds, self.size).unpack(node.packed_xz);

    Vector3d::new(
      x,
      AiNodePosition::unpack_height(node.packed_y, self.bounds.min.y, self.size_y),
      z,
    )
  }
}

impl ChunkReadWrite for LevelAiHeader {
  /// Reads the header.
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Ok(Self {
      version: reader.read_u32()?,
      count: reader.read_u32()?,
      size: reader.read_f32()?,
      size_y: reader.read_f32()?,
      bounds: reader.read_xr()?,
      guid: Uuid::from_u128(reader.read_u128()?),
    })
  }

  /// Writes the header.
  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_u32(self.version)?;
    writer.write_u32(self.count)?;
    writer.write_f32(self.size)?;
    writer.write_f32(self.size_y)?;
    writer.write_xr(&self.bounds)?;
    writer.write_u128(self.guid.as_u128())?;

    Ok(())
  }
}
