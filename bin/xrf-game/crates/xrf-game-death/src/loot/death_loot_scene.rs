use xrf_game_config::ConfigFile;
use xrf_game_contract::{Difficulty, ItemTypes};
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::loot::death_loot_config::DeathLootConfig;

/// Data that decides the loot of a dead stalker.
#[derive(Clone, Copy, Debug)]
pub struct DeathLootScene<'a> {
  pub objects: &'a ObjectRegistry,
  pub config: &'a DeathLootConfig,
  /// Type of each item, by section.
  pub item_types: &'a ItemTypes,
  pub body: ObjectId,
  /// Community whose drops the body gets. `None` drops nothing.
  pub community: Option<&'a str>,
  /// Name of the body's level, which selects the drop multipliers.
  pub level: &'a str,
  /// Difficulty of the game, whose index selects the `item_count_<index>` section.
  pub difficulty: Difficulty,
  /// Custom data of the body, as `CSE_ALifeObject::spawn_ini` gives it. `[keep_items]` keeps its inventory unchanged,
  /// and `[dont_spawn_loot]` prevents its drops.
  pub custom_data: Option<&'a ConfigFile>,
}
