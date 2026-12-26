use serde::Serialize;

/// Counts of the geometry comparison.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ObjectGeometryStats {
  pub children: usize,
  pub reference_children: usize,
  /// Children that shed faces at a distance, no difference since the engine draws either the same close by.
  pub progressive_children: usize,
  pub reference_progressive_children: usize,
  pub vertices: usize,
  /// Compiled vertices with a reference vertex of the same position, normal, texture coordinate and weights.
  pub vertices_matched: usize,
  /// Compiled vertices that match but for their normal, so they are shaded otherwise.
  pub vertices_normal_only: usize,
  /// Distinct faces drawn, a face written twice counted once and its mirror apart.
  pub faces: usize,
  pub reference_faces: usize,
  /// Reference faces the compile draws too, by their corners in winding order.
  pub faces_matched: usize,
  /// Reference faces with two corners at one position, which cover nothing and are dropped by a compile.
  pub reference_flat_faces: usize,
}
