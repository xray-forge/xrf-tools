use xrf_game_config::ConfigFile;
use xrf_game_contract::Difficulty;
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::loot::death_loot_config::DeathLootConfig;

/// What a dead stalker's loot is decided from: the registry, the rules, the body, its community and level, the
/// difficulty and its custom data.
#[derive(Clone, Copy, Debug)]
pub struct DeathLootScene<'a> {
  pub objects: &'a ObjectRegistry,
  pub config: &'a DeathLootConfig,
  pub body: ObjectId,
  /// The community whose drops the body gets; `None` drops nothing.
  pub community: Option<&'a str>,
  /// The name of the level the body lies on, choosing the drop multipliers.
  pub level: &'a str,
  /// The game's difficulty, choosing the `item_count_<index>` section by its index.
  pub difficulty: Difficulty,
  /// The body's custom data, as `CSE_ALifeObject::spawn_ini` gives it: `[keep_items]` there keeps its inventory as it
  /// was, `[dont_spawn_loot]` drops nothing beside it. `None` for a body having none.
  pub custom_data: Option<&'a ConfigFile>,
}
