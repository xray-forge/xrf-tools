use xrf_collections::BTreeMap;
use xrf_game_definition::Definition;

use crate::loot::loot_count_definition::LootCountDefinition;
use crate::loot::loot_counts_kind::LootCountsKind;

/// Counts of each item that the dead drop, before the multipliers of the level.
///
/// The one named `default` counts what the others leave out, so another lists only the items it counts otherwise.
#[derive(Clone, Debug, Definition, Eq, PartialEq)]
#[definition(kind = LootCountsKind)]
pub struct LootCountsDefinition {
  /// Count of each item, under the name of its entity. An item with no count, here or in the `default` ones, never
  /// drops.
  pub counts: BTreeMap<String, LootCountDefinition>,
}
