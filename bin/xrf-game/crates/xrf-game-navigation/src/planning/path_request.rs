use xrf_game_objects::ObjectId;

use crate::goal::move_goal::MoveGoal;
use crate::goal::move_source::MoveSource;

/// A creature that goes somewhere this tick, and what sends it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PathRequest {
  pub id: ObjectId,
  pub source: MoveSource,
  pub goal: MoveGoal,
}
