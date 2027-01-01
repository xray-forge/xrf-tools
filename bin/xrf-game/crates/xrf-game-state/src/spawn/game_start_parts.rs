use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_engine_target::XrayEngine;
use xrf_game_config::ConfigSource;
use xrf_game_inventory::LoadoutChoice;

use crate::spawn::game_definitions::GameDefinitions;
use crate::spawn::game_start_characters::GameStartCharacters;
use crate::spawn::game_world_start::GameWorldStart;

/// Inputs of a new game's start: the world with what is placed there, the run's configs and definitions, the
/// characters, the engine whose rules pick them, the seed of every random draw, the player's loadout and the first
/// facts.
pub struct GameStartParts<'a> {
  pub world: GameWorldStart,
  pub configs: &'a dyn ConfigSource,
  /// Definitions of the tree, which the start shares.
  pub definitions: Arc<GameDefinitions>,
  pub characters: GameStartCharacters,
  pub engine: XrayEngine,
  pub seed: u64,
  /// Items the player starts with; `None` for the loadout its creature definition names.
  pub loadout: Option<LoadoutChoice>,
  /// Values of facts by name, in place of their defaults.
  pub facts: BTreeMap<String, String>,
}
