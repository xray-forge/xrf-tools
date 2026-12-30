use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::item::item_usage::ItemUsage;

impl<'a> Inventory<'a> {
  /// Returns the usage of `item` if `owner` may use it now (`CInventory::Eat`). The owner must be alive and carry the
  /// item, in a bag or not, and the item must be eatable with a use left.
  ///
  /// # Errors
  ///
  /// Refuses an object that is missing, is no item, is not carried by the owner, is not eatable or is spent, and an
  /// owner that is dead or keeps no inventory.
  pub fn check_use(
    self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    item: ObjectId,
  ) -> Result<&'a ItemUsage, InventoryRefusal> {
    let usage: Option<&'a ItemUsage> = self
      .find_definition(registry, item)
      .ok_or(InventoryRefusal::NoItem)?
      .usage
      .as_ref();

    self.require_inventory(registry, owner)?;

    if !registry.is_carrying(owner, item) {
      return Err(match registry.get_parent(item) {
        Some(_) => InventoryRefusal::HeldElsewhere,
        None => InventoryRefusal::NotHeld,
      });
    }

    match usage {
      Some(usage)
        if registry.is_alive(owner) && registry.is_online(owner) && self.get_uses_left(registry, item) > 0 =>
      {
        Ok(usage)
      }
      _ => Err(InventoryRefusal::CannotUse),
    }
  }

  /// Returns the uses `item` has left by its condition, or 0 for an item that is not eatable.
  pub fn get_uses_left(self, registry: &ObjectRegistry, item: ObjectId) -> u8 {
    let condition: f32 = registry.get_items().get(item).map_or(1.0, |row| row.condition);

    self
      .find_definition(registry, item)
      .and_then(|definition| definition.usage.as_ref())
      .map_or(0, |usage| usage.get_left(condition))
  }
}
