use xrf_game_archive::Archived;

/// How an object's move request stands after navigation's last step (Unreal `EPathFollowingStatus`).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Archived)]
pub enum MoveStatus {
  /// On its way to the goal.
  #[archived(tag = 0)]
  Moving,
  /// Within the request's acceptance radius of the goal.
  #[archived(tag = 1)]
  Reached,
  /// The goal cannot be reached, such as for an object with no place.
  #[archived(tag = 2)]
  Failed,
}
