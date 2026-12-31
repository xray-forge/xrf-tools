use std::sync::Arc;

use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::loadout::loadout_choice::LoadoutChoice;
use crate::supply::supply_list::SupplyList;

impl Inventory<'_> {
  /// Returns the items that `owner` would get of `choice`.
  ///
  /// # Errors
  ///
  /// Refuses an owner without an inventory, a loadout nothing declares, and one with an entity that makes no item.
  pub fn check_loadout(
    self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    choice: &LoadoutChoice,
  ) -> Result<Arc<SupplyList>, InventoryRefusal> {
    self.require_inventory(registry, owner)?;

    let loadout: Arc<SupplyList> = self
      .config
      .loadouts
      .resolve(choice)
      .ok_or(InventoryRefusal::NoLoadout)?;

    if loadout.items.iter().any(|item| self.items.get(&item.entity).is_none()) {
      return Err(InventoryRefusal::NoLoadoutItem);
    }

    Ok(loadout)
  }
}
