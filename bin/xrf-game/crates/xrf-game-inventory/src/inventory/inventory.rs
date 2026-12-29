use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::inventory::inventory_config::InventoryConfig;
use crate::inventory::inventory_owner::InventoryOwner;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::inventory::inventory_stores::InventoryStores;
use crate::item::item_definition::ItemDefinition;
use crate::item::item_definitions::ItemDefinitions;
use crate::item::item_entry::ItemEntry;
use crate::item::item_place::ItemPlace;

/// Read access to every owner's inventory, as the queries of X-Ray's `CInventory`: item places, the item in hand, and
/// carried and allowed weight. [`InventoryMut`](crate::InventoryMut) changes the rows by the same rules.
#[derive(Clone, Copy, Debug)]
pub struct Inventory<'a> {
  pub config: &'a InventoryConfig,
  pub items: &'a ItemDefinitions,
  pub stores: &'a InventoryStores,
}

impl<'a> Inventory<'a> {
  /// Returns the place of `item` in its owner's inventory, or `None` for an item without an owner or not placed yet.
  pub fn get_place(self, item: ObjectId) -> Option<ItemPlace> {
    self.stores.places.get(item).map(|entry| entry.place)
  }

  /// Returns the slot that `owner` holds in hand, or 0 for none.
  pub fn get_active_slot(self, owner: ObjectId) -> u8 {
    self.stores.active.get(owner).copied().unwrap_or(0)
  }

  /// Returns the item in `slot` of `owner`.
  pub fn get_slot_item(self, registry: &ObjectRegistry, owner: ObjectId, slot: u8) -> Option<ObjectId> {
    registry
      .get_children(owner)
      .iter()
      .copied()
      .find(|child| self.get_place(*child) == Some(ItemPlace::Slot(slot)))
  }

  /// Returns the item in the hand of `owner`, or `None` for empty hands.
  pub fn get_active_item(self, registry: &ObjectRegistry, owner: ObjectId) -> Option<ObjectId> {
    self.get_slot_item(registry, owner, self.get_active_slot(owner))
  }

  /// Returns the items `holder` holds, placed or not, in the registry's order. A search of the holder shows and takes
  /// these. Objects without an item section are left out.
  pub fn get_held_items(self, registry: &ObjectRegistry, holder: ObjectId) -> impl Iterator<Item = ObjectId> {
    registry
      .get_children(holder)
      .iter()
      .copied()
      .filter(move |child| self.find_definition(registry, *child).is_some())
  }

  /// Returns whether the game's rule keeps `item` with its owner, as a quest item (`CInventoryItem::IsQuestItem`).
  ///
  /// Such an item is neither dropped nor put into a box or a body by command. No guard runs, so a window may use this
  /// to decide what to offer.
  pub fn is_kept(self, registry: &ObjectRegistry, item: ObjectId) -> bool {
    self
      .find_definition(registry, item)
      .is_some_and(|definition| definition.is_quest)
  }

  /// Returns every placed item of `owner`: the slots by number, then the belt and the ruck in the order they were
  /// filled.
  pub fn list(self, registry: &ObjectRegistry, owner: ObjectId) -> Vec<(ObjectId, ItemPlace)> {
    let mut items: Vec<(ObjectId, ItemEntry)> = registry
      .get_children(owner)
      .iter()
      .filter_map(|child| Some((*child, *self.stores.places.get(*child)?)))
      .collect();

    items.sort_by_key(|(_, entry)| match entry.place {
      ItemPlace::Slot(slot) => (0, u64::from(slot)),
      ItemPlace::Belt => (1, entry.order),
      ItemPlace::Ruck => (2, entry.order),
    });

    items.into_iter().map(|(item, entry)| (item, entry.place)).collect()
  }

  /// Returns the weight `owner` carries, in kilograms (`CInventory::CalcTotalWeight`). An ammo box counts by its rounds
  /// left.
  pub fn get_weight(self, registry: &ObjectRegistry, owner: ObjectId) -> f32 {
    registry
      .get_children(owner)
      .iter()
      .map(|child| self.get_item_weight(registry, *child))
      .fold(0.0, |total, weight| total + weight)
  }

  /// Returns the weight of `item` in kilograms (`CInventoryItem::Weight`, `CWeaponAmmo::Weight`), or 0 for an object
  /// without an item section.
  pub fn get_item_weight(self, registry: &ObjectRegistry, item: ObjectId) -> f32 {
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

  /// Returns the carry weight, in kilograms, that the equipment of `owner` adds (`CActor::get_additional_weight`).
  ///
  /// For the actor, the outfit and backpack count in full and belt artefacts by their condition. For a stalker only the
  /// outfit counts, by its own key.
  pub fn get_extra_weight(self, registry: &ObjectRegistry, owner: ObjectId) -> f32 {
    match self.find_owner(registry, owner) {
      Some(InventoryOwner::Actor) => registry
        .get_children(owner)
        .iter()
        .filter_map(|child| {
          let share: f32 = match self.get_place(*child)? {
            // X-Ray multiplies `CArtefact::AdditionalInventoryWeight` by `GetCondition`.
            ItemPlace::Belt => registry.get_items().get(*child).map_or(1.0, |row| row.condition),
            ItemPlace::Slot(InventoryConfig::OUTFIT_SLOT | InventoryConfig::BACKPACK_SLOT) => 1.0,
            _ => return None,
          };

          Some(self.find_definition(registry, *child)?.gear.carry_weight * share)
        })
        .fold(0.0, |total, weight| total + weight),
      Some(InventoryOwner::Stalker) => self
        .find_worn(registry, owner, InventoryConfig::OUTFIT_SLOT)
        .map_or(0.0, |outfit| outfit.gear.npc_carry_weight),
      None => 0.0,
    }
  }

  /// Returns the weight `owner` may carry, in kilograms (`MaxCarryWeight`). It is the weight of its section or of
  /// `[inventory]`, plus the weight its equipment adds.
  pub fn get_max_weight(self, registry: &ObjectRegistry, owner: ObjectId) -> f32 {
    let base: f32 = registry
      .get_records()
      .get(owner)
      .map_or(self.config.max_weight, |record| {
        self.config.get_owner_weight(&record.section)
      });

    base + self.get_extra_weight(registry, owner)
  }

  /// Returns the number of artefacts the belt of `owner` holds (`BeltWidth`). The outfit gives it for the actor, and it
  /// is 0 for everyone else.
  pub fn get_belt_width(self, registry: &ObjectRegistry, owner: ObjectId) -> u32 {
    if self.find_owner(registry, owner) != Some(InventoryOwner::Actor) {
      return 0;
    }

    self
      .find_worn(registry, owner, InventoryConfig::OUTFIT_SLOT)
      .map_or(0, |outfit| outfit.gear.belt_width)
  }

  /// Returns whether an item may go into `slot` (`CInventory::CanPutInSlot`).
  ///
  /// The slot must exist and be empty. A stalker's outfit and PDA slots refuse items, and the helmet and backpack slots
  /// do while the worn outfit leaves no room.
  pub(crate) fn can_put_in_slot(
    self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    kind: InventoryOwner,
    slot: u8,
  ) -> bool {
    if self.config.get_slot(slot).is_none() || self.get_slot_item(registry, owner, slot).is_some() {
      return false;
    }

    if kind == InventoryOwner::Stalker && matches!(slot, InventoryConfig::OUTFIT_SLOT | InventoryConfig::PDA_SLOT) {
      return false;
    }

    let outfit: Option<&ItemDefinition> = self.find_worn(registry, owner, InventoryConfig::OUTFIT_SLOT);

    match slot {
      InventoryConfig::HELMET_SLOT => outfit.is_none_or(|outfit| outfit.gear.is_helmet_allowed),
      InventoryConfig::BACKPACK_SLOT => outfit.is_none_or(|outfit| outfit.gear.is_backpack_allowed),
      _ => true,
    }
  }

  /// Returns whether an item may go on the belt (`CInventory::CanPutInBelt`, without its free-room check).
  ///
  /// It takes the actor's belt, an item that fits a belt, and room within the outfit's count.
  pub(crate) fn can_put_in_belt(
    self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    kind: InventoryOwner,
    definition: &ItemDefinition,
  ) -> bool {
    if kind != InventoryOwner::Actor || !definition.is_belt {
      return false;
    }

    let on_belt: usize = registry
      .get_children(owner)
      .iter()
      .filter(|child| self.get_place(**child) == Some(ItemPlace::Belt))
      .count();

    (on_belt as u64) < u64::from(self.get_belt_width(registry, owner))
  }

  /// Returns the definition of the item in `slot` of `owner`, or `None` for an empty slot.
  pub fn find_worn(self, registry: &ObjectRegistry, owner: ObjectId, slot: u8) -> Option<&'a ItemDefinition> {
    self
      .get_slot_item(registry, owner, slot)
      .and_then(|item| self.find_definition(registry, item))
  }

  /// Returns the definition for the section of `item`, or `None` for an object without an item section.
  pub fn find_definition(self, registry: &ObjectRegistry, item: ObjectId) -> Option<&'a ItemDefinition> {
    self.items.get(&registry.get_records().get(item)?.section)
  }

  /// Returns the kind of `owner` if it may take `item` (`CInventory::CanTakeItem`). The item's section must allow the
  /// take, and a stalker must stay within its weight.
  ///
  /// # Errors
  ///
  /// Refuses an owner without an inventory, an object without an item section, an item its section forbids taking, and
  /// a stalker over its weight.
  pub(crate) fn check_take(
    self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    item: ObjectId,
  ) -> Result<InventoryOwner, InventoryRefusal> {
    let kind: InventoryOwner = self.require_owner(registry, owner)?;
    let definition: &ItemDefinition = self.find_definition(registry, item).ok_or(InventoryRefusal::NoItem)?;

    if !definition.can_take {
      return Err(InventoryRefusal::CannotTake);
    }

    if kind == InventoryOwner::Stalker
      && self.get_weight(registry, owner) + self.get_item_weight(registry, item) > self.get_max_weight(registry, owner)
    {
      return Err(InventoryRefusal::TooHeavy);
    }

    Ok(kind)
  }

  /// Returns the kind of `owner`, which must keep an inventory.
  ///
  /// # Errors
  ///
  /// Refuses an object that keeps none.
  pub(crate) fn require_owner(
    self,
    registry: &ObjectRegistry,
    owner: ObjectId,
  ) -> Result<InventoryOwner, InventoryRefusal> {
    self.find_owner(registry, owner).ok_or(InventoryRefusal::NoOwner)
  }

  /// Returns the kind of `owner` by its creature type, or `None` for an object that keeps no inventory.
  pub fn find_owner(self, registry: &ObjectRegistry, owner: ObjectId) -> Option<InventoryOwner> {
    self
      .config
      .creature_types
      .find(registry, owner)
      .and_then(InventoryOwner::of_type)
  }
}
