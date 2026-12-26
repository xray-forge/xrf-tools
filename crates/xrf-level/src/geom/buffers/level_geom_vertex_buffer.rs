use serde::{Deserialize, Serialize};

use crate::geom::buffers::level_geom_vertex_element::LevelGeomVertexElement;

/// Declaration, count and place of one vertex buffer of a level's render geometry, without its vertices.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelGeomVertexBuffer {
  /// Elements of a vertex, without the terminator that ends them in the file.
  pub declaration: Vec<LevelGeomVertexElement>,
  pub vertex_count: u32,
  /// Offset of the vertices in the chunk that holds them.
  pub payload_offset: u64,
}

impl LevelGeomVertexBuffer {
  /// Stream the renderer takes a level vertex's stride from, `GetDeclVertexSize(dcl, 0)`.
  pub const VERTEX_STREAM: u16 = 0;

  /// Returns the bytes one vertex occupies, or `None` for a declaration naming a type no `D3DDECLTYPE` names.
  pub fn get_vertex_size(&self) -> Option<u32> {
    LevelGeomVertexElement::get_vertex_size(&self.declaration, Self::VERTEX_STREAM)
  }

  /// Returns the bytes of vertices the buffer holds, or `None` when [`Self::get_vertex_size`] is `None`.
  pub fn get_payload_size(&self) -> Option<u64> {
    Some(u64::from(self.vertex_count) * u64::from(self.get_vertex_size()?))
  }
}
