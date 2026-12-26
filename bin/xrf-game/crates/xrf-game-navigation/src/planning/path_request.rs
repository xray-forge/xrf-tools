use xrf_game_objects::ObjectId;

use crate::goal::move_goal::MoveGoal;
use crate::goal::move_source::MoveSource;

/// Creature that walks to a goal this tick, and the source that sends it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PathRequest {
  pub id: ObjectId,
  pub source: MoveSource,
  pub goal: MoveGoal,
}
