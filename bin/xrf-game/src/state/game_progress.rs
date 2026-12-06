use xrf_game_alife::Alife;
use xrf_game_objects::{StateDigest, StateHasher};

use crate::time::game_time::GameTime;

/// Game time and A-Life, kept across levels beside the game world.
#[derive(Clone, Debug, PartialEq)]
pub struct GameProgress {
  pub time: GameTime,
  pub alife: Alife,
}

impl StateDigest for GameProgress {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { time, alife } = self;

    time.digest(hasher);
    alife.digest(hasher);
  }
}
