/// Ground under an actor after a move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhysicsGround {
  /// Walkable ground.
  Standing,
  /// Ground too steep to stand on; the actor slides down.
  Steep,
  /// No ground; the actor falls.
  Air,
}
