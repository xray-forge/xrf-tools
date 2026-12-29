use xrf_collections::OrderedMap;
use xrf_game_definition::Definition;

use crate::loadout::loadout_item_definition::LoadoutItemDefinition;
use crate::loadout::loadout_kind::LoadoutKind;

/// Set of items given together. A creature's definition names the one it starts with, the player's included; a new game
/// may choose another for the player, and an action or a command gives one in play.
#[derive(Clone, Debug, Definition, PartialEq)]
#[definition(kind = LoadoutKind)]
pub struct LoadoutDefinition {
  /// Items given, in the order they are written.
  pub items: OrderedMap<String, LoadoutItemDefinition>,
}
