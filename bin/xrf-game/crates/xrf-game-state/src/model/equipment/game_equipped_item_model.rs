use std::sync::Arc;

use xrf_game_inventory::ItemAppearance;
use xrf_game_objects::EntityName;

/// Item in a slot: its entity and what its model shows by what is fitted to it.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct GameEquippedItemModel {
  pub entity: EntityName,
  /// `None` for an item whose model always looks the same.
  pub appearance: Option<Arc<ItemAppearance>>,
}
