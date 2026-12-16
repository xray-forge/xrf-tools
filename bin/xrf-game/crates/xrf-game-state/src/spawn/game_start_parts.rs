use xrf_engine_target::XrayEngine;
use xrf_game_config::ConfigSource;

use crate::spawn::game_spawn_start::GameSpawnStart;
use crate::spawn::game_start_characters::GameStartCharacters;

/// What a new game's start is made from: the spawn as it places the game, the run's configs, the characters already
/// read, the engine whose rules they are picked by, and the seed every draw is keyed by.
pub(crate) struct GameStartParts<'a> {
  pub(crate) spawn: GameSpawnStart,
  pub(crate) configs: &'a dyn ConfigSource,
  pub(crate) characters: GameStartCharacters,
  pub(crate) engine: XrayEngine,
  pub(crate) seed: u64,
}
