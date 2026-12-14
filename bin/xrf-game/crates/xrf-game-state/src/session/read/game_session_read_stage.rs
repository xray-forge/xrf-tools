/// A stage of the session's read that takes long enough to show: the new game's start and the level's physics. The
/// level's AI map reads well inside the physics' time, so it is no stage of its own.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum GameSessionReadStage {
  /// The new game's start: spawn objects, A-Life, characters and supplies, and the player and creature configs.
  Start,
  /// The level's collision built into its physics world.
  Physics,
}
