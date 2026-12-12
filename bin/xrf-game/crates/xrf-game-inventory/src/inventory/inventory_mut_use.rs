use xrf_game_objects::{ObjectId, ObjectItem, ObjectRegistry};

use crate::hooks::inventory_hooks::InventoryHooks;
use crate::inventory::inventory_mut::InventoryMut;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::item::item_place::ItemPlace;
use crate::item::item_usage::ItemUsage;
use crate::item::item_use::ItemUse;

impl InventoryMut<'_> {
  /// `owner` takes one use of `item` once `hooks`' `inventory.use` guard lets it, as `CEatableItem::UseBy` counts it
  /// down: the item's condition falls to the uses
  /// left, and a spent item whose section removes it leaves its place and the hand and is released, as `CInventory::Eat`
  /// drops it to be destroyed. What the use does to the owner is the caller's to apply, by the section answered.
  ///
  /// # Errors
  ///
  /// Refuses what `Inventory::check_use` refuses, and a use the guard refuses, leaving the item as it was.
  pub fn use_item(
    &mut self,
    (registry, hooks): (&mut ObjectRegistry, &InventoryHooks),
    (owner, item): (ObjectId, ObjectId),
  ) -> Result<ItemUse, InventoryRefusal> {
    let usage: ItemUsage = self.get().check_use(registry, (owner, item))?.clone();

    if !(hooks.before_use.get())(registry, owner, item) {
      return Err(InventoryRefusal::UseRefused);
    }

    let left: u8 = self.get().get_uses_left(registry, item);
    let section: String = registry
      .get_records()
      .get(item)
      .map(|record| record.section.clone())
      .ok_or(InventoryRefusal::NoItem)?;
    let left: u8 = if usage.uses == ItemUsage::UNLIMITED {
      left
    } else {
      left.saturating_sub(1)
    };
    let is_spent: bool = left == 0;

    if is_spent && usage.is_removed_when_spent {
      let place: Option<ItemPlace> = self.stores.places.remove(item).map(|entry| entry.place);

      self.leave_hand(owner, place);
      registry.release(item);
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
      section,
      sound: usage.sound,
      is_spent,
    })
  }
}
