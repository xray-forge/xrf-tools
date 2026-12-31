use xrf_game_definition::DefinitionReferenceMap;
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};

use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::item::item_definition::ItemDefinition;
use crate::place::item_entry::ItemEntry;
use crate::place::item_place::ItemPlace;
use crate::slot::slot_definition::SlotDefinition;
use crate::slot::slot_id::SlotId;
use crate::slot::slot_kind::SlotKind;

impl<'a> Inventory<'a> {
  /// Returns the place of `item` in its holder, or `None` for one that lies in a box or loose in a bag, that nothing
  /// holds, or that is not placed yet.
  pub fn get_place(self, item: ObjectId) -> Option<ItemPlace> {
    self.stores.places.get(item).map(|entry| entry.place)
  }

  /// Returns the name of the place of `item` ([`ItemPlace::get_name`]), or `None` for an item with no place.
  pub fn get_place_name(self, item: ObjectId) -> Option<&'a str> {
    self.get_place(item).map(|place| place.get_name(&self.config.slots))
  }

  /// Returns the item in `slot` of `owner` itself, the first put there where it holds several.
  pub fn get_slot_item(self, registry: &ObjectRegistry, owner: ObjectId, slot: SlotId) -> Option<ObjectId> {
    self
      .iter_slot(registry, owner, slot)
      .min_by_key(|(_, order)| *order)
      .map(|(item, _)| item)
  }

  /// Returns every item in `slot` of `owner` with the order it was placed in, in the registry's order.
  fn iter_slot(
    self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    slot: SlotId,
  ) -> impl Iterator<Item = (ObjectId, u64)> {
    registry.get_children(owner).iter().filter_map(move |child| {
      let entry: &ItemEntry = self.stores.places.get(*child)?;

      (entry.place == ItemPlace::Slot(slot)).then_some((*child, entry.order))
    })
  }

  /// Returns the places that `holder` has of its own in each of its slots, by the creature's inventory or the item's
  /// definition. It is `None` for anything else.
  pub fn find_slots(
    self,
    registry: &ObjectRegistry,
    holder: ObjectId,
  ) -> Option<&'a DefinitionReferenceMap<SlotKind, u32>> {
    self
      .find_inventory(registry, holder)
      .map(|inventory| &inventory.slots)
      .or_else(|| self.find_definition(registry, holder).map(|item| &item.slots))
  }

  /// Returns the places that `holder` has in `slot`: its own, and those that what a creature wears grants. It has none
  /// in a slot that its definition leaves out, or that something it wears closes.
  pub fn count_places(self, registry: &ObjectRegistry, holder: ObjectId, slot: SlotId) -> u32 {
    self.count_places_without(registry, holder, slot, None)
  }

  /// Returns the places that `holder` has in `slot` once `item`, and with it what it carries, is not worn.
  fn count_places_without(
    self,
    registry: &ObjectRegistry,
    holder: ObjectId,
    slot: SlotId,
    item: Option<ObjectId>,
  ) -> u32 {
    let Some(name): Option<&str> = self.config.slots.get_name(slot) else {
      return 0;
    };
    let Some(own): Option<&u32> = self.find_slots(registry, holder).and_then(|slots| slots.get(name)) else {
      return 0;
    };
    let mut places: u32 = *own;

    // Only a creature wears anything. What is in the slots of an item changes the one who wears the item.
    if self.find_inventory(registry, holder).is_none() {
      return places;
    }

    for worn in self.list_worn(registry, holder) {
      if item.is_some_and(|item| worn.item == item || registry.is_carrying(item, worn.item)) {
        continue;
      }

      let Some(definition) = self.find_definition(registry, worn.item) else {
        continue;
      };

      if definition.closes.iter().any(|closed| closed.get_name() == name) {
        return 0;
      }

      places = places.saturating_add(definition.grants.get(name).copied().unwrap_or(0));
    }

    places
  }

  /// Returns whether `slot` of `holder` has a place left for `item`. What the item grants or closes where it is now
  /// does not count, as it leaves that place.
  pub(crate) fn has_room(self, registry: &ObjectRegistry, holder: ObjectId, slot: SlotId, item: ObjectId) -> bool {
    let filled: usize = self.iter_slot(registry, holder, slot).count();

    (filled as u64) < u64::from(self.count_places_without(registry, holder, slot, Some(item)))
  }

  /// Returns the item that `item` takes the place of when `owner` moves it to `slot`: `None` where a place is left, and
  /// the only item of a full slot of one place.
  ///
  /// # Errors
  ///
  /// Refuses a slot without places, and a full one of several, where nothing says which item is to go.
  pub(crate) fn find_replaced(
    self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    slot: SlotId,
    item: ObjectId,
  ) -> Result<Option<ObjectId>, InventoryRefusal> {
    let places: u32 = self.count_places_without(registry, owner, slot, Some(item));
    let held: Vec<(ObjectId, u64)> = self.iter_slot(registry, owner, slot).collect();

    match (places, held.as_slice()) {
      (places, held) if (held.len() as u64) < u64::from(places) => Ok(None),
      (1, [(replaced, _)]) => Ok(Some(*replaced)),
      _ => Err(InventoryRefusal::SlotRefused),
    }
  }

  /// Returns the items of `slot` that `owner` has no place for, in the order they were placed: the newest ones, beyond
  /// as many as it has places.
  pub(super) fn list_overfull(self, registry: &ObjectRegistry, owner: ObjectId, slot: SlotId) -> Vec<ObjectId> {
    let mut held: Vec<(ObjectId, u64)> = self.iter_slot(registry, owner, slot).collect();

    // Most slots are empty, and their places need no counting.
    if held.is_empty() {
      return Vec::new();
    }

    let places: usize = usize::try_from(self.count_places(registry, owner, slot)).unwrap_or(usize::MAX);

    held.sort_by_key(|(_, order)| *order);
    held.into_iter().skip(places).map(|(item, _)| item).collect()
  }

  /// Returns the slot that `item` goes to when `owner` takes it: the first in their order that fills with such items
  /// and has a place left. Without one, the item goes to the pack.
  pub(super) fn find_free_slot(self, registry: &ObjectRegistry, owner: ObjectId, item: ObjectId) -> Option<SlotId> {
    let definition: &ItemDefinition = self.find_definition(registry, item)?;

    self
      .config
      .slots
      .iter()
      .filter(|(_, slot)| slot.is_filled_by(definition))
      .map(|(id, _)| id)
      .find(|id| self.has_room(registry, owner, *id, item))
  }

  /// Returns the item that moves up from the pack of `owner` to `slot` when `owner` lets go of `item`, which was there:
  /// the first of the same entity, else the first that fills the slot (`CGrenade::PutNextToSlot`). It is `None` for a
  /// slot that is not refilled or has no place left, and for a dead owner.
  pub(super) fn find_refill(
    self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    slot: SlotId,
    item: ObjectId,
  ) -> Option<ObjectId> {
    let definition: &SlotDefinition = self.config.slots.get(slot).filter(|slot| slot.is_refilled)?;
    let entity: &EntityName = registry.get_entity(item)?;

    if self.find_inventory(registry, owner).is_none()
      || !registry.is_alive(owner)
      || !self.has_room(registry, owner, slot, item)
    {
      return None;
    }

    registry
      .get_children(owner)
      .iter()
      .filter_map(|child| Some((*child, self.stores.places.get(*child)?)))
      .filter(|(child, entry)| {
        entry.place == ItemPlace::Pack
          && self
            .find_definition(registry, *child)
            .is_some_and(|item| definition.is_filled_by(item))
      })
      .min_by_key(|(child, entry)| (registry.get_entity(*child) != Some(entity), entry.order))
      .map(|(child, _)| child)
  }
}
