use xrf_engine_target::XrayEngine;
use xrf_game_config::ConfigSource;
use xrf_game_inventory::LoadoutChoice;

use crate::spawn::game_definitions::GameDefinitions;
use crate::spawn::game_spawn_start::GameSpawnStart;
use crate::spawn::game_start_characters::GameStartCharacters;

/// Inputs of a new game's start: the placed spawn, the run's configs and definitions, the characters, the engine whose
/// rules pick them, the seed of every random draw, and the player's loadout.
pub struct GameStartParts<'a> {
  pub spawn: GameSpawnStart,
  pub configs: &'a dyn ConfigSource,
  pub definitions: &'a GameDefinitions,
  pub characters: GameStartCharacters,
  pub engine: XrayEngine,
  pub seed: u64,
  /// Items the player starts with; `None` for the loadout its creature definition names.
  pub loadout: Option<LoadoutChoice>,
}
