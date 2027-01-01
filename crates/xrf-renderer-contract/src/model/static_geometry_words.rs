use crate::model::vertex_layout::VertexLayout;

/// Geometry as a static arena holds it: vertices of `VertexLayout::STRIDE` words, and indices from its first vertex.
#[derive(Clone, Debug, Default)]
pub struct StaticGeometryWords {
  pub words: Vec<u32>,
  pub indices: Vec<u32>,
}

impl StaticGeometryWords {
  /// Returns the number of its vertices.
  pub const fn get_vertex_count(&self) -> u32 {
    (self.words.len() / VertexLayout::STRIDE as usize) as u32
  }

  /// Returns its size in bytes.
  pub fn get_bytes(&self) -> u64 {
    (size_of_val(self.words.as_slice()) + size_of_val(self.indices.as_slice())) as u64
  }
}
