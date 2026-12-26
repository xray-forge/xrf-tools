/// Comparison of the compiled geometry of one texture and shader with the reference's.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct OgfMaterialComparison {
  /// Compiled vertices with an equal reference vertex.
  pub(crate) vertices_matched: usize,
  /// Compiled vertices that match but for their normal.
  pub(crate) vertices_normal_only: usize,
  /// Reference faces the compile draws too, with the same corners.
  pub(crate) faces_matched: usize,
  /// Reference faces the compile draws in place, with another normal, texture coordinate or weights at a corner.
  pub(crate) faces_altered: usize,
  /// Reference faces with two corners at one position.
  pub(crate) reference_flat_faces: usize,
  /// Reference faces the compile does not draw.
  pub(crate) faces_missing: usize,
  pub(crate) faces_extra: usize,
}
