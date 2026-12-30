use std::sync::Arc;

use serde::Serialize;

use crate::creature::creature_inventories::CreatureInventories;
use crate::loadout::loadouts::Loadouts;
use crate::slot::slot_definitions::SlotDefinitions;

/// Inventories of a game as its definitions give them: the slots, the inventory of each creature, and the loadouts.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct InventoryConfig {
  pub slots: Arc<SlotDefinitions>,
  /// Inventory of each creature that has one, by entity. No other creature keeps items.
  pub creatures: Arc<CreatureInventories>,
  pub loadouts: Arc<Loadouts>,
}
