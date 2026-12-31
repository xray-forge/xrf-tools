use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_config::InventoryConfig;
use crate::inventory::inventory_stores::InventoryStores;
use crate::item::item_definitions::ItemDefinitions;

/// Change of the owners' inventories at `tick`, by the rules of X-Ray's `CInventory`: taking, giving, moving, dropping
/// and activating items, and placing the items of owners brought online. [`Self::get`] gives read access.
#[derive(Debug)]
pub struct InventoryMut<'a> {
  pub config: &'a InventoryConfig,
  pub items: &'a ItemDefinitions,
  pub stores: &'a mut InventoryStores,
  pub tick: u64,
}

impl InventoryMut<'_> {
  /// Returns read access to the current rows.
  pub fn get(&self) -> Inventory<'_> {
    Inventory {
      config: self.config,
      items: self.items,
      stores: self.stores,
    }
  }

  /// Returns the same change borrowed for a shorter time.
  pub fn reborrow(&mut self) -> InventoryMut<'_> {
    InventoryMut {
      config: self.config,
      items: self.items,
      stores: self.stores,
      tick: self.tick,
    }
  }
}
