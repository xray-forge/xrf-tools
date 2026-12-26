/// Largest deviation of a level of detail from the whole mesh, at any vertex the level leaves out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LevelTolerance {
  /// Distance of the surface from the vertex, and of the texture's slide over the surface, in the mesh's units.
  pub distance: f32,
  /// Length of the difference between the unit normals.
  pub normal: f32,
  /// Share of the weight that may follow other bones, from 0 to 1.
  pub weight: f32,
}
