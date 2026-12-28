/// Result of looking for the collision face under a render triangle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LevelCollisionLookup {
  /// Game material of a face with the same three points.
  Exact(u16),
  /// Game material of the nearest face along the triangle's normal, where xrLC split the render face or moved its
  /// points.
  Traced(u16),
  /// No face: the surface's compiler shader has no collision.
  None,
}

impl LevelCollisionLookup {
  /// Returns the game material found, if any.
  pub const fn get_material(self) -> Option<u16> {
    match self {
      Self::Exact(material) | Self::Traced(material) => Some(material),
      Self::None => None,
    }
  }
}
