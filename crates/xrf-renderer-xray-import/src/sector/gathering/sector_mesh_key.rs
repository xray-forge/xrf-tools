use xray_ogf::OgfGeometryContainerChunk;

use crate::sector::gathering::sector_index_range::SectorIndexRange;
use crate::sector::gathering::sector_vertex_range::SectorVertexRange;

/// Geometry and surface that placed copies of a mesh share to be drawn as one instanced draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct SectorMeshKey {
  pub(crate) vertices: SectorVertexRange,
  pub(crate) indices: SectorIndexRange,
  pub(crate) shader_id: u16,
}

impl SectorMeshKey {
  /// Creates the key of a placed visual.
  pub(crate) const fn of(container: &OgfGeometryContainerChunk, shader_id: u16) -> Self {
    Self {
      indices: SectorIndexRange::of(container),
      shader_id,
      vertices: SectorVertexRange::of(container),
    }
  }
}
