/// How an obstacle stands in the world: still where it was placed, or moved by its owner each step.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ObstacleMotion {
  /// A prop that stays put, moved only by being placed again.
  Static,
  /// A creature's form, placed where its owner stands each step.
  Kinematic,
}
