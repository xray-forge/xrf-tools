use xrf_game_objects::{StateDigest, StateHasher};

use crate::time::game_time::GameTime;

/// Game time, kept across levels beside the game world.
#[derive(Clone, Debug, PartialEq)]
pub struct GameProgress {
  pub time: GameTime,
}

impl StateDigest for GameProgress {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { time } = self;

    time.digest(hasher);
  }
}
