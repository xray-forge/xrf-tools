/// Authored tangent space of each vertex of a mesh, beside its normals.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshTangents {
  /// Direction in which `u` grows.
  pub tangents: Vec<[f32; 3]>,
  /// Direction in which `v` grows.
  pub binormals: Vec<[f32; 3]>,
}
