use xrf_game_config::ConfigFile;
use xrf_game_contract::ItemTypes;
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::loot::death_loot_config::DeathLootConfig;
use crate::loot::loot_counts_definitions::LootCountsDefinitions;

/// Data that decides the loot of a dead stalker.
#[derive(Clone, Copy, Debug)]
pub struct DeathLootScene<'a> {
  pub objects: &'a ObjectRegistry,
  pub config: &'a DeathLootConfig,
  pub loot_counts: &'a LootCountsDefinitions,
  /// Name of the ones of `loot_counts` that count the drops.
  pub counts_name: &'a str,
  /// Type of each item, by entity.
  pub item_types: &'a ItemTypes,
  pub body: ObjectId,
  /// Community whose drops the body gets. `None` drops nothing.
  pub community: Option<&'a str>,
  /// Name of the body's level, which selects the drop multipliers.
  pub level: &'a str,
  /// Custom data of the body, as `CSE_ALifeObject::spawn_ini` gives it. `[keep_items]` keeps its inventory unchanged,
  /// and `[dont_spawn_loot]` prevents its drops.
  pub custom_data: Option<&'a ConfigFile>,
}
