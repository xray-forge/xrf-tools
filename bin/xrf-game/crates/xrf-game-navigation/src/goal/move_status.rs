use xrf_game_archive::Archived;

/// How a creature's walk to its goal stands after the last step (Unreal `EPathFollowingStatus`).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Archived)]
pub enum MoveStatus {
  /// On its way to the goal, or waiting for one to be searched.
  #[archived(tag = 0)]
  Moving,
  /// Within the goal's acceptance radius of it, or beside whoever stands on it.
  #[archived(tag = 1)]
  Reached,
  /// The goal cannot be reached: the creature or the goal is off the AI map, or no way leads from one to the other.
  #[archived(tag = 2)]
  Failed,
}
