use xrf_game_archive::Archived;
use xrf_game_objects::ObjectId;

use crate::goal::move_goal::MoveGoal;

/// Creature making way for another. As a goal source it outranks every other until it ends.
#[derive(Clone, Copy, Debug, PartialEq, Archived)]
pub struct GiveWay {
  /// Place where the creature stands aside.
  #[archived(required)]
  pub goal: MoveGoal,
  /// Tick at which it goes back to what it did.
  #[archived(required)]
  pub until: u64,
  /// Creature whose id ranks this one meanwhile: the lowest among itself and those that asked one another. So it may
  /// ask any creature that one may.
  #[archived(required)]
  pub rank: ObjectId,
}
