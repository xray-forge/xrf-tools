use std::time::Duration;

use xrf_game_archive::Archived;
use xrf_game_objects::ObjectId;

use crate::formation::formation_type::FormationType;

/// A follower's place in its commander's formation and when it is next sent there.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Archived)]
pub struct FormationSlot {
  /// Creature it follows, its squad's first member.
  #[archived(required)]
  pub commander: ObjectId,
  /// Index of its offset in the formation's table.
  pub index: u8,
  pub formation_type: FormationType,
  /// Time left before it is sent to its slot again. xray16: `time_to_update`.
  pub time_to_aim: Duration,
}
