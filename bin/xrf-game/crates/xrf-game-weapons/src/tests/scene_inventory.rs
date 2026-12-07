use std::sync::Arc;

use xrf_game_inventory::{Inventory, InventoryConfig, InventoryMut, InventoryStores, ItemConfigs};

/// The scene's inventory rows with the configs they read, as the game keeps them in its stores and static data.
pub(crate) struct SceneInventory {
  pub(crate) config: InventoryConfig,
  pub(crate) items: Arc<ItemConfigs>,
  pub(crate) stores: InventoryStores,
}

impl SceneInventory {
  /// A read of the rows.
  pub(crate) fn get(&self) -> Inventory<'_> {
    Inventory {
      config: &self.config,
      items: &self.items,
      stores: &self.stores,
    }
  }

  /// A change of the rows at `tick`.
  pub(crate) fn edit(&mut self, tick: u64) -> InventoryMut<'_> {
    InventoryMut {
      config: &self.config,
      items: &self.items,
      stores: &mut self.stores,
      tick,
    }
  }
}
