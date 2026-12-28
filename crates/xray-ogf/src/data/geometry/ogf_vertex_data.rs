use crate::data::geometry::ogf_static_vertex::OgfStaticVertex;
use crate::data::geometry::skin::ogf_vertex::OgfVertex;

/// Decoded vertices of a visual, by the engine class that reads its kind: `CSkeletonX` for skinned children, `Fvisual`
/// for every other visual.
#[derive(Clone, Debug, PartialEq)]
pub enum OgfVertexData {
  /// `vertBoned1W` to `vertBoned4W`, each vertex with its bone links.
  Skinned(Vec<OgfVertex>),
  /// A flexible vertex format, `OGF_VERTICES` of a static visual.
  Static(Vec<OgfStaticVertex>),
}

impl OgfVertexData {
  /// Returns the number of vertices.
  pub fn len(&self) -> usize {
    match self {
      Self::Skinned(vertices) => vertices.len(),
      Self::Static(vertices) => vertices.len(),
    }
  }

  /// Returns whether there are no vertices.
  pub fn is_empty(&self) -> bool {
    self.len() == 0
  }
}
