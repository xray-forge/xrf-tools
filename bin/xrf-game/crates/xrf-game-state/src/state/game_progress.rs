use xrf_game_archive::Archived;

use crate::time::game_time::GameTime;

/// Game time, kept across levels beside the game world.
#[derive(Clone, Debug, PartialEq, Archived)]
pub struct GameProgress {
  #[archived(required)]
  pub time: GameTime,
}
