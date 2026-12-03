use std::time::Duration;

use xrf_game_objects::{ObjectId, StateDigest, StateHasher};

use crate::formation::formation_type::FormationType;

/// A follower's place in its commander's formation and when it is next sent there.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FormationSlot {
  /// Creature it follows, its squad's first member.
  pub commander: ObjectId,
  /// Index of its offset in the formation's table.
  pub index: u8,
  pub formation_type: FormationType,
  /// Time left before it is sent to its slot again. xray16: `time_to_update`.
  pub time_to_aim: Duration,
}

impl StateDigest for FormationSlot {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      commander,
      index,
      formation_type,
      time_to_aim,
    } = self;

    commander.digest(hasher);
    index.digest(hasher);
    formation_type.digest(hasher);
    time_to_aim.digest(hasher);
  }
}
