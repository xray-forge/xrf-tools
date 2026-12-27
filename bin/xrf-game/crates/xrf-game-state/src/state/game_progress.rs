use xrf_game_archive::Archived;
use xrf_game_facts::WorldFacts;

use crate::time::game_time::GameTime;

/// Game time and the facts of the world, kept across levels beside the game world.
#[derive(Clone, Debug, PartialEq, Archived)]
pub struct GameProgress {
  #[archived(required)]
  pub time: GameTime,
  /// Values of the facts the game has set.
  pub facts: WorldFacts,
}
