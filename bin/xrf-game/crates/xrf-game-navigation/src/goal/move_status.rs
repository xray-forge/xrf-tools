use xrf_game_serialization::StateSerialize;

/// State of a creature's walk to its goal after the last step (Unreal `EPathFollowingStatus`).
#[derive(Clone, Copy, Debug, Eq, PartialEq, StateSerialize)]
pub enum MoveStatus {
  /// On its way to the goal, or waiting for a way to be searched.
  #[state(tag = 0)]
  Moving,
  /// Within the goal's acceptance radius, or beside another body that stands on it.
  #[state(tag = 1)]
  Reached,
  /// Unable to reach the goal: the creature or the goal is off the AI map, or no way leads between them.
  #[state(tag = 2)]
  Failed,
}
