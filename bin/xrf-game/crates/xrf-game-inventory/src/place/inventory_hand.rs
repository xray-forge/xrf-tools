use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::item::item_definition::ItemDefinition;
use crate::place::item_place::ItemPlace;
use crate::slot::slot_definition::SlotDefinition;
use crate::slot::slot_id::SlotId;

impl<'a> Inventory<'a> {
  /// Returns the slot that `owner` holds in hand, or `None` for empty hands.
  pub fn get_active_slot(self, owner: ObjectId) -> Option<SlotId> {
    self.stores.active.get(owner).copied()
  }

  /// Returns the name of the slot that `owner` holds in hand, or `None` for empty hands.
  pub fn get_active_slot_name(self, owner: ObjectId) -> Option<&'a str> {
    self.config.slots.get_name(self.get_active_slot(owner)?)
  }

  /// Returns the item in the hand of `owner`, or `None` for empty hands.
  pub fn get_active_item(self, registry: &ObjectRegistry, owner: ObjectId) -> Option<ObjectId> {
    self.get_slot_item(registry, owner, self.get_active_slot(owner)?)
  }

  /// Returns the definition of the slot in the hand of `owner`, or `None` for empty hands.
  pub(crate) fn find_active(self, owner: ObjectId) -> Option<&'a SlotDefinition> {
    self.config.slots.get(self.get_active_slot(owner)?)
  }

  /// Returns whether the items of `place` can be taken in hand.
  pub(crate) fn is_drawn(self, place: ItemPlace) -> bool {
    match place {
      ItemPlace::Slot(slot) => self.config.slots.get(slot).is_some_and(|slot| slot.is_drawn),
      ItemPlace::Pack => false,
    }
  }

  /// Returns the slot from which `owner` takes `item`, which it holds, in hand: the one that `item` is in, else the
  /// first of those it fills, one with a place left before one where it takes the place of another.
  ///
  /// # Errors
  ///
  /// Refuses an owner without an inventory, an item `owner` does not hold, and one that no drawn slot has a place for.
  pub fn find_drawn_slot(
    self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    item: ObjectId,
  ) -> Result<SlotId, InventoryRefusal> {
    self.require_inventory(registry, owner)?;

    if registry.get_parent(item) != Some(owner) {
      return Err(InventoryRefusal::NotHeld);
    }

    if let Some(place @ ItemPlace::Slot(slot)) = self.get_place(item)
      && self.is_drawn(place)
    {
      return Ok(slot);
    }

    let definition: &ItemDefinition = self.require_definition(registry, item)?;

    self
      .config
      .slots
      .iter()
      .filter(|(_, slot)| slot.is_drawn && slot.is_filled_by(definition))
      .filter_map(|(slot, _)| {
        self
          .find_replaced(registry, owner, slot, item)
          .ok()
          .map(|replaced| (slot, replaced.is_some()))
      })
      .min_by_key(|(_, is_replacing)| *is_replacing)
      .map(|(slot, _)| slot)
      .ok_or(InventoryRefusal::SlotRefused)
  }
}
