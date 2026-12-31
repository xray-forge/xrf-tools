use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_mut::InventoryMut;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::place::item_place::ItemPlace;
use crate::slot::slot_id::SlotId;

impl InventoryMut<'_> {
  /// Takes in hand the item of the next of `slots` that holds one it can take in hand (`is_drawn`), after the slot in
  /// hand. The item of one of them is put away when no other does (`CInventory::ActiveWeapon`), and any item in hand
  /// when `slots` is empty. Returns the slot in hand afterwards.
  ///
  /// # Errors
  ///
  /// Refuses an owner without an inventory, and slots that have no item to take in hand or to put away.
  pub fn activate(
    &mut self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    slots: &[SlotId],
  ) -> Result<Option<SlotId>, InventoryRefusal> {
    let read: Inventory<'_> = self.get();

    read.require_inventory(registry, owner)?;

    let active: Option<SlotId> = read.get_active_slot(owner);
    let held: Option<usize> = slots.iter().position(|slot| Some(*slot) == active);
    let next: Option<SlotId> = slots
      .iter()
      .cycle()
      .skip(held.map_or(0, |held| held + 1))
      .take(slots.len())
      .copied()
      .find(|slot| {
        Some(*slot) != active
          && read.is_drawn(ItemPlace::Slot(*slot))
          && read.get_slot_item(registry, owner, *slot).is_some()
      });

    match next {
      Some(next) => self.set_active(owner, next),
      None if slots.is_empty() || held.is_some() => {
        if let Some(former) = self.stores.active.remove(owner) {
          self.stores.previous.insert(owner, former, self.tick);
        }
      }
      None => return Err(InventoryRefusal::CannotActivate),
    }

    Ok(next)
  }

  /// Takes `item`, which `owner` holds, in hand, from the slot of [`Inventory::find_drawn_slot`]. An item that is not
  /// in the slot yet goes there as by [`Self::move_to`], and the slot's one item to the pack (`CObjectActionShow`).
  ///
  /// # Errors
  ///
  /// Refuses what [`Inventory::find_drawn_slot`] refuses, and an item that loses its place as it is put there.
  pub fn equip(&mut self, registry: &ObjectRegistry, owner: ObjectId, item: ObjectId) -> Result<(), InventoryRefusal> {
    let slot: SlotId = self.get().find_drawn_slot(registry, owner, item)?;
    let place: ItemPlace = ItemPlace::Slot(slot);

    if self.get().get_place(item) != Some(place) {
      self.move_held(registry, owner, item, place)?;
    }

    let read: Inventory<'_> = self.get();
    let first: ObjectId = read
      .get_slot_item(registry, owner, slot)
      .filter(|_| read.get_place(item) == Some(place))
      .ok_or(InventoryRefusal::SlotRefused)?;

    // The hand holds the first item of its slot.
    if first != item {
      self.swap_order(first, item);
    }

    self.set_active(owner, slot);

    Ok(())
  }

  /// Takes the item of `slot` into an empty hand, where the slot allows it.
  pub(crate) fn take_in_hand(&mut self, owner: ObjectId, slot: SlotId) {
    if self.get().is_drawn(ItemPlace::Slot(slot)) && !self.stores.active.contains(owner) {
      self.set_active(owner, slot);
    }
  }

  /// Empties the hand of `owner` when it held the slot `place` and an item just left it empty. With more items in the
  /// slot, the next is in hand.
  pub(crate) fn leave_hand(&mut self, registry: &ObjectRegistry, owner: ObjectId, place: Option<ItemPlace>) {
    let Some(ItemPlace::Slot(slot)) = place else {
      return;
    };
    let read: Inventory<'_> = self.get();

    if read.get_active_slot(owner) == Some(slot) && read.get_slot_item(registry, owner, slot).is_none() {
      self.stores.active.remove(owner);
    }
  }

  fn set_active(&mut self, owner: ObjectId, slot: SlotId) {
    if let Some(former) = self.stores.active.insert(owner, slot, self.tick)
      && former != slot
    {
      self.stores.previous.insert(owner, former, self.tick);
    }
  }
}
