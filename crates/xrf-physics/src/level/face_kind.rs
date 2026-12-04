/// What a level face becomes in the physics world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FaceKind {
  /// Collision the character stands on and stops at.
  Solid,
  /// Passed through, and taken for the character's material while it is in it.
  Passed,
  /// Passed through and never asked: injurious passable faces, whose harm is not a material the character takes.
  Ignored,
}
