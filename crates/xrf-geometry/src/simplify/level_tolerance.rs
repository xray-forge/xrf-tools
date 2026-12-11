/// How far a level of detail may stray from the whole mesh at any vertex the level leaves out, as it is drawn there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LevelTolerance {
  /// How far the surface may lie from the vertex, and how far over the surface its texture may slide, in the mesh's
  /// units.
  pub distance: f32,
  /// How long the difference of the unit normals may be.
  pub normal: f32,
  /// How much of the weight may follow other bones, from 0 to 1.
  pub weight: f32,
}
