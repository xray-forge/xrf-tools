use std::time::Duration;

use xrf_game_archive::Archived;
use xrf_game_objects::ObjectId;

use crate::formation::formation_type::FormationType;
use crate::navigation::move_goal::MoveGoal;

/// A follower's place in its commander's formation, where it is sent and when it is next sent there.
#[derive(Clone, Copy, Debug, PartialEq, Archived)]
pub struct FormationSlot {
  /// Creature it follows, its squad's first member.
  #[archived(required)]
  pub commander: ObjectId,
  /// Index of its offset in the formation's table.
  pub index: u8,
  pub formation_type: FormationType,
  /// Where the slot stood when it was last sent there; `None` before it first is.
  pub goal: Option<MoveGoal>,
  /// Time left before it is sent to its slot again. xray16: `time_to_update`.
  pub time_to_aim: Duration,
}
