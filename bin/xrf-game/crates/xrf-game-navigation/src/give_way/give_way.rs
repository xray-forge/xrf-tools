use xrf_game_objects::ObjectId;
use xrf_game_serialization::StateSerialize;

use crate::goal::move_goal::MoveGoal;

/// Creature making way for another. As a goal source it outranks every other until it ends.
#[derive(Clone, Copy, Debug, PartialEq, StateSerialize)]
pub struct GiveWay {
  /// Place where the creature stands aside.
  #[state(required)]
  pub goal: MoveGoal,
  /// Tick at which it goes back to what it did.
  #[state(required)]
  pub until: u64,
  /// Creature whose id ranks this one meanwhile: the lowest among itself and those that asked one another. So it may
  /// ask any creature that one may.
  #[state(required)]
  pub rank: ObjectId,
}
