/// System the game state steps, in the loop's step order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GameSystem {
  /// Player movement in the level physics.
  Movement,
  /// The level's physics bodies.
  Physics,
  /// Game time.
  Time,
  /// A-Life's switch, schedule and hooks.
  Alife,
}
