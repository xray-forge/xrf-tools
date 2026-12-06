use xrf_game_objects::{StateDigest, StateHasher};

/// How an object's move request stands after navigation's last step (Unreal `EPathFollowingStatus`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MoveStatus {
  /// On its way to the goal.
  Moving,
  /// Within the request's acceptance radius of the goal.
  Reached,
  /// The goal cannot be reached, such as for an object with no place.
  Failed,
}

impl StateDigest for MoveStatus {
  fn digest(&self, hasher: &mut StateHasher) {
    hasher.write_tag(match self {
      Self::Moving => 0,
      Self::Reached => 1,
      Self::Failed => 2,
    });
  }
}
