use xrf_game_archive::Archived;
use xrf_game_objects::ObjectId;

use crate::goal::move_goal::MoveGoal;

/// A creature making way for another: a goal source, which outranks what else sends it anywhere until it ends.
#[derive(Clone, Copy, Debug, PartialEq, Archived)]
pub struct GiveWay {
  /// Where it stands aside.
  #[archived(required)]
  pub goal: MoveGoal,
  /// Tick at which it goes back to what it did.
  #[archived(required)]
  pub until: u64,
  /// The creature whose place in the order of who gives way it has meanwhile, so it may ask whoever that one may: the
  /// first in that order of those who asked one another, itself where it comes before them.
  #[archived(required)]
  pub rank: ObjectId,
}
