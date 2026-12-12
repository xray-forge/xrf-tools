use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::item::item_usage::ItemUsage;

impl<'a> Inventory<'a> {
  /// Returns how `owner` may use `item`, as `CInventory::Eat` checks it: the owner keeps an inventory, is alive and
  /// holds the item, and the item is eatable with a use left.
  ///
  /// # Errors
  ///
  /// Refuses a missing item or one of no item section, an owner keeping no inventory, an item another holds or none
  /// does, and a dead owner, an item not eatable or one spent.
  pub fn check_use(
    self,
    registry: &ObjectRegistry,
    (owner, item): (ObjectId, ObjectId),
  ) -> Result<&'a ItemUsage, InventoryRefusal> {
    let usage: Option<&'a ItemUsage> = self
      .find_config(registry, item)
      .ok_or(InventoryRefusal::NoItem)?
      .usage
      .as_ref();

    Self::find_owner(registry, owner).ok_or(InventoryRefusal::NoOwner)?;

    match registry.get_parent(item) {
      Some(holder) if holder == owner => {}
      Some(_) => return Err(InventoryRefusal::HeldElsewhere),
      None => return Err(InventoryRefusal::NotHeld),
    }

    let is_alive: bool = registry
      .get_creatures()
      .get(owner)
      .is_some_and(|creature| creature.health > 0.0);

    match usage {
      Some(usage) if is_alive && self.get_uses_left(registry, item) > 0 => Ok(usage),
      _ => Err(InventoryRefusal::CannotUse),
    }
  }

  /// Returns the uses `item` has left by its condition; 0 for an item that is not eatable.
  pub fn get_uses_left(self, registry: &ObjectRegistry, item: ObjectId) -> u8 {
    let condition: f32 = registry.get_items().get(item).map_or(1.0, |row| row.condition);

    self
      .find_config(registry, item)
      .and_then(|config| config.usage.as_ref())
      .map_or(0, |usage| usage.get_left(condition))
  }
}
