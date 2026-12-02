/// Estimated sky and light reaching a spawned object from each direction, as the game does for dynamic objects.
#[derive(Clone, Debug, PartialEq)]
pub struct LevelSpawnObjectHemi {
  /// Object index among the level's spawned objects.
  pub index: u32,
  /// Faces toward `+x +y +z`, then `-x -y -z`, in renderer space.
  pub cube: [f32; 6],
  /// Scalar sky share, `hemi_value`, lighting forward-drawn models.
  pub sky: f32,
}
