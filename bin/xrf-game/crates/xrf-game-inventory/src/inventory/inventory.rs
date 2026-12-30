use xrf_game_attributes::{AttributeId, AttributeSource};
use xrf_game_definition::DefinitionReferenceMap;
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};

use crate::creature::creature_inventory_definition::CreatureInventoryDefinition;
use crate::inventory::inventory_config::InventoryConfig;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::inventory::inventory_stores::InventoryStores;
use crate::item::item_definition::ItemDefinition;
use crate::item::item_definitions::ItemDefinitions;
use crate::item::item_entry::ItemEntry;
use crate::item::item_place::ItemPlace;
use crate::slot::slot_definition::SlotDefinition;
use crate::slot::slot_id::SlotId;
use crate::slot::slot_kind::SlotKind;

/// Read access to every owner's inventory, as the queries of X-Ray's `CInventory`: item places, the item in hand, and
/// carried and allowed weight. [`InventoryMut`](crate::InventoryMut) changes the rows by the same rules.
#[derive(Clone, Copy, Debug)]
pub struct Inventory<'a> {
  pub config: &'a InventoryConfig,
  pub items: &'a ItemDefinitions,
  pub stores: &'a InventoryStores,
}

impl<'a> Inventory<'a> {
  /// Returns the place of `item` in its holder, or `None` for one that lies in a box or loose in a bag, that nothing
  /// holds, or that is not placed yet.
  pub fn get_place(self, item: ObjectId) -> Option<ItemPlace> {
    self.stores.places.get(item).map(|entry| entry.place)
  }

  /// Returns the slot that `owner` holds in hand, or `None` for empty hands.
  pub fn get_active_slot(self, owner: ObjectId) -> Option<SlotId> {
    self.stores.active.get(owner).copied()
  }

  /// Returns the name of the slot that `owner` holds in hand, or `None` for empty hands.
  pub fn get_active_slot_name(self, owner: ObjectId) -> Option<&'a str> {
    self.config.slots.get_name(self.get_active_slot(owner)?)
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
  pub(crate) fn iter_slot(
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

  /// Returns the item in the hand of `owner`, or `None` for empty hands.
  pub fn get_active_item(self, registry: &ObjectRegistry, owner: ObjectId) -> Option<ObjectId> {
    self.get_slot_item(registry, owner, self.get_active_slot(owner)?)
  }

  /// Returns the items `holder` holds itself, placed or not, in the registry's order: a bag, and not what is in it. A
  /// search of the holder shows and takes these. Objects that are no item are left out.
  pub fn iter_held(self, registry: &ObjectRegistry, holder: ObjectId) -> impl Iterator<Item = ObjectId> {
    registry
      .get_children(holder)
      .iter()
      .copied()
      .filter(move |child| self.find_definition(registry, *child).is_some())
  }

  /// Returns what is fitted in `item`: the items in its slots, then those in the slots of each. What lies loose in one
  /// of them is not fitted.
  pub fn list_fitted(self, registry: &ObjectRegistry, item: ObjectId) -> Vec<ObjectId> {
    let list_slotted = |holder: ObjectId| {
      registry.get_children(holder).iter().copied().filter(move |child| {
        self
          .stores
          .places
          .get(*child)
          .is_some_and(|entry| matches!(entry.place, ItemPlace::Slot(_)))
      })
    };
    let mut fitted: Vec<ObjectId> = list_slotted(item).collect();
    let mut next: usize = 0;

    // The list grows by what is fitted in each item on it.
    while let Some(holder) = fitted.get(next).copied() {
      fitted.extend(list_slotted(holder));
      next += 1;
    }

    fitted
  }

  /// Returns whether the game's rule keeps `item` with its owner, as a quest item (`CInventoryItem::IsQuestItem`) or
  /// something that carries one.
  ///
  /// Such an item is neither dropped nor put into a box or a body by command. No guard runs, so a window may use this
  /// to decide what to offer.
  pub fn is_kept(self, registry: &ObjectRegistry, item: ObjectId) -> bool {
    std::iter::once(item)
      .chain(registry.iter_carried(item))
      .any(|item| self.is_quest_item(registry, item))
  }

  /// Returns whether `item` is a quest item itself.
  pub(crate) fn is_quest_item(self, registry: &ObjectRegistry, item: ObjectId) -> bool {
    self
      .find_definition(registry, item)
      .is_some_and(|definition| definition.is_quest)
  }

  /// Returns the items `owner` has ready to use: those in the slots, in the order of the slots, then those in the pack,
  /// each place in the order it was filled. What a ready item has in a slot of its own that `is_quick_access` is ready
  /// too. What else is in a bag is not, as the bag must be opened first.
  pub fn list_ready(self, registry: &ObjectRegistry, owner: ObjectId) -> Vec<(ObjectId, ItemPlace)> {
    let mut items: Vec<(ObjectId, ItemEntry)> = registry
      .get_children(owner)
      .iter()
      .filter_map(|child| Some((*child, *self.stores.places.get(*child)?)))
      .collect();
    let mut next: usize = 0;

    // The list grows by what each item on it has at hand.
    while let Some((holder, _)) = items.get(next).copied() {
      items.extend(registry.get_children(holder).iter().filter_map(|child| {
        let entry: ItemEntry = *self.stores.places.get(*child)?;
        let ItemPlace::Slot(slot) = entry.place else {
          return None;
        };

        self.config.slots.get(slot)?.is_quick_access.then_some((*child, entry))
      }));
      next += 1;
    }

    items.sort_by_key(|(_, entry)| (entry.place, entry.order));

    items.into_iter().map(|(item, entry)| (item, entry.place)).collect()
  }

  /// Returns the weight of all that `holder` carries, in kilograms (`CInventory::CalcTotalWeight`), what is in its bags
  /// included. An ammo box counts by its rounds left.
  pub fn get_weight(self, registry: &ObjectRegistry, holder: ObjectId) -> f32 {
    registry
      .iter_carried(holder)
      .map(|item| self.get_own_weight(registry, item))
      .fold(0.0, |total, weight| total + weight)
  }

  /// Returns the weight of `item` with all it carries, in kilograms.
  pub fn get_item_weight(self, registry: &ObjectRegistry, item: ObjectId) -> f32 {
    self.get_own_weight(registry, item) + self.get_weight(registry, item)
  }

  /// Returns the weight of `item` alone in kilograms (`CInventoryItem::Weight`, `CWeaponAmmo::Weight`), or 0 for an
  /// object that is no item.
  fn get_own_weight(self, registry: &ObjectRegistry, item: ObjectId) -> f32 {
    let Some(definition): Option<&ItemDefinition> = self.find_definition(registry, item) else {
      return 0.0;
    };

    match definition.box_size {
      Some(0) => 0.0,
      Some(size) => {
        let rounds: u16 = registry.get_ammo().get(item).map_or(size, |ammo| ammo.rounds);

        definition.weight * f32::from(rounds) / f32::from(size)
      }
      None => definition.weight,
    }
  }

  /// Returns the weight `owner` may carry, in kilograms (`MaxCarryWeight`): that of its inventory, with what it wears
  /// and without the effects on it. It is 0 for an owner without an inventory.
  pub fn get_max_weight(self, registry: &ObjectRegistry, owner: ObjectId) -> f32 {
    self.find_inventory(registry, owner).map_or(0.0, |inventory| {
      self
        .sum_modifiers(registry, owner, AttributeId::CARRY_WEIGHT)
        .apply(inventory.max_weight)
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
    if self.has_room(registry, owner, slot, item) {
      return Ok(None);
    }

    let places: u32 = self.count_places_without(registry, owner, slot, Some(item));
    let mut held = self.iter_slot(registry, owner, slot).map(|(held, _)| held);

    match (places, held.next(), held.next()) {
      (1, Some(replaced), None) => Ok(Some(replaced)),
      _ => Err(InventoryRefusal::SlotRefused),
    }
  }

  /// Returns the items of `slot` that `owner` has no place for, in the order they were placed: the newest ones, beyond
  /// as many as it has places.
  pub(crate) fn list_overfull(self, registry: &ObjectRegistry, owner: ObjectId, slot: SlotId) -> Vec<ObjectId> {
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
  pub(crate) fn find_free_slot(self, registry: &ObjectRegistry, owner: ObjectId, item: ObjectId) -> Option<SlotId> {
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
  pub(crate) fn find_refill(
    self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    slot: SlotId,
    item: ObjectId,
  ) -> Option<ObjectId> {
    let definition: &SlotDefinition = self.config.slots.get(slot).filter(|slot| slot.is_refilled)?;
    let entity: &EntityName = &registry.get_records().get(item)?.entity;

    if self.find_inventory(registry, owner).is_none() || !registry.is_alive(owner) {
      return None;
    }

    registry
      .get_children(owner)
      .iter()
      .filter_map(|child| Some((*child, self.stores.places.get(*child)?)))
      .filter(|(_, entry)| entry.place == ItemPlace::Pack)
      .filter(|(child, _)| {
        self
          .find_definition(registry, *child)
          .is_some_and(|item| definition.is_filled_by(item))
          && self.has_room(registry, owner, slot, *child)
      })
      .min_by_key(|(child, entry)| {
        let is_other: bool = registry
          .get_records()
          .get(*child)
          .is_none_or(|record| record.entity != *entity);

        (is_other, entry.order)
      })
      .map(|(child, _)| child)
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

    let definition: &ItemDefinition = self.find_definition(registry, item).ok_or(InventoryRefusal::NoItem)?;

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

  /// Returns whether the items of `place` can be taken in hand.
  pub(crate) fn is_drawn(self, place: ItemPlace) -> bool {
    match place {
      ItemPlace::Slot(slot) => self.config.slots.get(slot).is_some_and(|slot| slot.is_drawn),
      ItemPlace::Pack => false,
    }
  }

  /// Returns the slot in the hand of `owner`, or `None` for empty hands.
  pub(crate) fn find_active(self, owner: ObjectId) -> Option<&'a SlotDefinition> {
    self.config.slots.get(self.get_active_slot(owner)?)
  }

  /// Returns the definition for the entity of `item`, or `None` for an object that is no item.
  pub fn find_definition(self, registry: &ObjectRegistry, item: ObjectId) -> Option<&'a ItemDefinition> {
    self.items.get(&registry.get_records().get(item)?.entity)
  }

  /// Checks that `owner` may take `item` (`CInventory::CanTakeItem`). The entity of the item, and of each that it
  /// carries, must allow the take, and an owner limited by weight must stay within it. What the owner carries already
  /// is its own, and may always be taken.
  ///
  /// # Errors
  ///
  /// Refuses an owner without an inventory, an object that is no item, an item that its entity forbids taking or that
  /// carries such a one, and one too heavy for an owner limited by weight.
  pub(crate) fn check_take(
    self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    item: ObjectId,
  ) -> Result<(), InventoryRefusal> {
    let inventory: &CreatureInventoryDefinition = self.require_inventory(registry, owner)?;

    self.find_definition(registry, item).ok_or(InventoryRefusal::NoItem)?;

    if registry.is_carrying(owner, item) {
      return Ok(());
    }

    let is_fixed: bool = std::iter::once(item)
      .chain(registry.iter_carried(item))
      .filter_map(|item| self.find_definition(registry, item))
      .any(|definition| !definition.can_take);

    if is_fixed {
      return Err(InventoryRefusal::CannotTake);
    }

    let weight: f32 = self.get_weight(registry, owner) + self.get_item_weight(registry, item);

    if inventory.is_weight_limited && Self::is_too_heavy(weight, self.get_max_weight(registry, owner)) {
      return Err(InventoryRefusal::TooHeavy);
    }

    Ok(())
  }

  /// Returns whether `weight` passes `limit`, both in kilograms. A gram over it does not, as a sum of many weights is
  /// that inexact: twenty items of 0.1 kg fit 2 kg.
  pub(crate) fn is_too_heavy(weight: f32, limit: f32) -> bool {
    weight > limit + 0.001
  }

  /// Returns the inventory of `owner`, which must have one.
  ///
  /// # Errors
  ///
  /// Refuses an object that keeps none.
  pub(crate) fn require_inventory(
    self,
    registry: &ObjectRegistry,
    owner: ObjectId,
  ) -> Result<&'a CreatureInventoryDefinition, InventoryRefusal> {
    self.find_inventory(registry, owner).ok_or(InventoryRefusal::NoOwner)
  }

  /// Returns the inventory of `owner` by its entity, or `None` for an object that keeps none.
  pub fn find_inventory(self, registry: &ObjectRegistry, owner: ObjectId) -> Option<&'a CreatureInventoryDefinition> {
    self.config.creatures.find(registry, owner)
  }
}
