use xrf_game_objects::{EntityName, ObjectId, ObjectItem, ObjectRegistry};

use crate::hooks::inventory_hooks::InventoryHooks;
use crate::inventory::inventory_error::InventoryError;
use crate::inventory::inventory_mut::InventoryMut;
use crate::usage::item_usage::ItemUsage;
use crate::usage::item_use::ItemUse;

impl InventoryMut<'_> {
  /// Takes one use of `item` by `owner`, if the `inventory.use` guard allows it (`CEatableItem::UseBy`).
  ///
  /// The condition of the item falls to the uses left. A spent item that its definition removes is released
  /// (`CInventory::Eat`). The caller applies the effects of the entity returned.
  ///
  /// # Errors
  ///
  /// Refuses everything that `Inventory::check_use` refuses, and a use the guard refuses. The item then stays
  /// unchanged.
  pub fn use_item(
    &mut self,
    registry: &mut ObjectRegistry,
    hooks: &InventoryHooks,
    owner: ObjectId,
    item: ObjectId,
  ) -> Result<ItemUse, InventoryError> {
    let usage: ItemUsage = self.get().check_use(registry, owner, item)?.clone();

    if !(hooks.before_use.get())(registry, owner, item) {
      return Err(InventoryError::UseRefused);
    }

    let left: u8 = usage.take_use(self.get().get_uses_left(registry, item));
    let entity: EntityName = registry.get_entity(item).cloned().ok_or(InventoryError::NoObject)?;
    let is_spent: bool = left == 0;

    if is_spent && usage.is_removed_when_spent {
      self.release_item(registry, item);
    } else {
      registry.set_item(
        item,
        ObjectItem {
          condition: usage.get_condition(left),
        },
      );
    }

    Ok(ItemUse {
      owner,
      item,
      entity,
      sound: usage.sound,
      is_spent,
    })
  }
}
