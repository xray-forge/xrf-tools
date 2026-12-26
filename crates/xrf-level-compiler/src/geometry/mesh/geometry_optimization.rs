/// Counts of what `GeometryMesh::optimize` removed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GeometryOptimization {
  /// Vertices welded onto another.
  pub welded_vertices: usize,
  /// Faces dropped because two of their corners welded together.
  pub degenerate_faces: usize,
  /// Vertices dropped because no face used them.
  pub isolated_vertices: usize,
}
