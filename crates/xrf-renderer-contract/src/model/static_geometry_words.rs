/// Geometry as a static arena holds it: vertices of `VertexLayout::STRIDE` words, and indices from its first vertex.
///
/// Both are empty when there is nothing to draw.
#[derive(Clone, Debug, Default)]
pub struct StaticGeometryWords {
  pub words: Vec<u32>,
  pub indices: Vec<u32>,
}
