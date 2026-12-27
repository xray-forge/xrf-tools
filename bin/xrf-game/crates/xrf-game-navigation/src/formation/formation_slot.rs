use std::time::Duration;

use xrf_game_objects::ObjectId;
use xrf_game_serialization::StateSerialize;

use crate::formation::formation_type::FormationType;
use crate::goal::move_goal::MoveGoal;

/// Place of a follower in its commander's formation, and the goal it is sent to.
#[derive(Clone, Copy, Debug, PartialEq, StateSerialize)]
pub struct FormationSlot {
  /// Creature it follows, the first member of its squad.
  #[state(required)]
  pub commander: ObjectId,
  /// Index of the slot's offset in the formation.
  pub index: u8,
  pub formation_type: FormationType,
  /// Place of the slot when the follower was last sent there; `None` before that.
  pub goal: Option<MoveGoal>,
  /// Time left before the follower is sent to its slot again (`time_to_update` in X-Ray).
  pub time_to_aim: Duration,
}
