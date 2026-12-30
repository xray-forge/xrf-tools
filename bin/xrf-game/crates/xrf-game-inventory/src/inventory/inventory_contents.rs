use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::item::item_container::ItemContainer;
use crate::item::item_definition::ItemDefinition;
use crate::item::item_place::ItemPlace;

impl Inventory<'_> {
  /// Returns whether `item` is an item that can hold others, in its slots or loose ([`ItemDefinition::is_holder`]), or
  /// that holds some already. Definitions that take the room of an item away so leave what is in it within reach.
  pub fn is_holder(self, registry: &ObjectRegistry, item: ObjectId) -> bool {
    self
      .find_definition(registry, item)
      .is_some_and(|definition| definition.is_holder() || !registry.get_children(item).is_empty())
  }

  /// Returns the place of `item` once it is put into the item `holder`: the first of the holder's slots that takes it
  /// and has a place left, else `None`, loose in its container.
  ///
  /// # Errors
  ///
  /// Refuses an item that is or carries `holder`, one that neither a slot nor a container takes, and one too heavy for
  /// the container or for any that `holder` lies in.
  pub(crate) fn find_place_inside(
    self,
    registry: &ObjectRegistry,
    holder: ObjectId,
    item: ObjectId,
  ) -> Result<Option<ItemPlace>, InventoryRefusal> {
    if item == holder || registry.is_carrying(item, holder) {
      return Err(InventoryRefusal::InsideItself);
    }

    let definition: &ItemDefinition = self.find_definition(registry, item).ok_or(InventoryRefusal::NoItem)?;
    let place: Option<ItemPlace> = self
      .config
      .slots
      .iter()
      .filter(|(_, slot)| slot.is_taking(definition))
      .map(|(id, _)| id)
      .find(|id| self.has_room(registry, holder, *id, item))
      .map(ItemPlace::Slot);

    if place.is_none() && self.find_container(registry, holder).is_none() {
      return Err(InventoryRefusal::SlotRefused);
    }

    self.check_containers(registry, holder, place, item)?;

    Ok(place)
  }

  /// Checks that each container that `item` would lie in, at `place` in `holder`, has room for its weight: that of
  /// `holder`, and those that `holder` lies in itself. One that it lies in already has.
  ///
  /// # Errors
  ///
  /// Refuses an item too heavy for one of them.
  fn check_containers(
    self,
    registry: &ObjectRegistry,
    holder: ObjectId,
    place: Option<ItemPlace>,
    item: ObjectId,
  ) -> Result<(), InventoryRefusal> {
    let weight: f32 = self.get_item_weight(registry, item);
    let mut place: Option<ItemPlace> = place;
    let mut current: Option<ObjectId> = Some(holder);

    while let Some(outer) = current {
      if place.is_none()
        && let Some(container) = self.find_container(registry, outer)
        && !self
          .iter_loose(registry, outer)
          .any(|loose| loose == item || registry.is_carrying(loose, item))
        && Self::is_too_heavy(self.get_loose_weight(registry, outer) + weight, container.max_weight)
      {
        return Err(InventoryRefusal::TooHeavy);
      }

      place = self.get_place(outer);
      current = registry.get_parent(outer);
    }

    Ok(())
  }

  /// Returns the weight of what lies loose in `holder`, with what those items carry, in kilograms.
  pub fn get_loose_weight(self, registry: &ObjectRegistry, holder: ObjectId) -> f32 {
    self
      .iter_loose(registry, holder)
      .map(|item| self.get_item_weight(registry, item))
      .fold(0.0, |total, weight| total + weight)
  }

  /// Returns the items that `holder` holds in no place.
  fn iter_loose(self, registry: &ObjectRegistry, holder: ObjectId) -> impl Iterator<Item = ObjectId> {
    self
      .iter_held(registry, holder)
      .filter(move |item| self.get_place(*item).is_none())
  }

  /// Returns the container of the item `holder`, or `None` for anything without one.
  pub fn find_container(&self, registry: &ObjectRegistry, holder: ObjectId) -> Option<&ItemContainer> {
    self.find_definition(registry, holder)?.container.as_ref()
  }
}
