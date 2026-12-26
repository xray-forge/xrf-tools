/// Motion of an obstacle: still where it was placed, or moved by its owner each step.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ObstacleMotion {
  /// Prop that stays where it was last placed.
  Static,
  /// Creature's body, placed at its owner's position each step.
  Kinematic,
}
