use xray_ogf::OgfGeometryContainerChunk;

/// Run of `level.geom` vertices that one drawable names; drawables with the same range share its vertices.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct SectorVertexRange {
  pub(crate) buffer: u32,
  pub(crate) base: u32,
  pub(crate) count: u32,
}

impl SectorVertexRange {
  /// Creates the range that a geometry container declares.
  pub(crate) const fn of(container: &OgfGeometryContainerChunk) -> Self {
    Self {
      base: container.vertex_base,
      buffer: container.vertex_buffer_id,
      count: container.vertex_count,
    }
  }
}
