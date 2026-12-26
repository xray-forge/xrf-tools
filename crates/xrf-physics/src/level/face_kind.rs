/// Role of a level face in the physics world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FaceKind {
  /// Face the character stands on and collides with.
  Solid,
  /// Passable face whose material is taken for the character's while it is inside.
  Passed,
  /// Passable face of an injurious material, which is never taken for the character's. Only rays see it.
  Injurious,
}
