use crate::geom::vertex::level_vertex_layout::LevelVertexLayout;

/// Byte range of one visual's vertices in their buffer's payload, and their layout.
pub(crate) struct LevelVertexRange {
  pub(crate) layout: LevelVertexLayout,
  pub(crate) offset: u64,
  pub(crate) size: usize,
}
