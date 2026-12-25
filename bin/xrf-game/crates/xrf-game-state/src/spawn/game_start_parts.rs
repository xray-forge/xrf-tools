use xrf_engine_target::XrayEngine;
use xrf_game_config::ConfigSource;

use crate::spawn::game_definitions::GameDefinitions;
use crate::spawn::game_spawn_start::GameSpawnStart;
use crate::spawn::game_start_characters::GameStartCharacters;

/// What a new game's start is made from: the spawn as it places the game, the run's configs and definitions, the
/// characters already read, the engine whose rules they are picked by, and the seed every draw is keyed by.
pub struct GameStartParts<'a> {
  pub spawn: GameSpawnStart,
  pub configs: &'a dyn ConfigSource,
  pub definitions: &'a GameDefinitions,
  pub characters: GameStartCharacters,
  pub engine: XrayEngine,
  pub seed: u64,
}
