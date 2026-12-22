use xrf_game_archive::Archived;

/// How a creature's walk to its goal stands after the last step (Unreal `EPathFollowingStatus`).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Archived)]
pub enum MoveStatus {
  /// On its way to the goal.
  #[archived(tag = 0)]
  Moving,
  /// Within the goal's acceptance radius of it.
  #[archived(tag = 1)]
  Reached,
  /// The goal cannot be reached: the creature stands off the AI map, or no link leads on along its way.
  #[archived(tag = 2)]
  Failed,
}
