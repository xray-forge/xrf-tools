use xrf_game_archive::Archived;

/// How an object's move request stands after the last step (Unreal `EPathFollowingStatus`).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Archived)]
pub enum MoveStatus {
  /// On its way to the goal.
  #[archived(tag = 0)]
  Moving,
  /// Within the request's acceptance radius of the goal.
  #[archived(tag = 1)]
  Reached,
  /// The goal cannot be reached: the object has no place, is dead, or no link leads on along its way.
  #[archived(tag = 2)]
  Failed,
}
