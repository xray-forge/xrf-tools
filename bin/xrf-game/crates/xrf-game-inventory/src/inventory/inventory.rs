use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};
use xrf_spawn::AlifeClass;

use crate::inventory::inventory_config::InventoryConfig;
use crate::inventory::inventory_owner::InventoryOwner;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::inventory::inventory_stores::InventoryStores;
use crate::item::item_config::ItemConfig;
use crate::item::item_configs::ItemConfigs;
use crate::item::item_entry::ItemEntry;
use crate::item::item_place::ItemPlace;

/// A read of every owner's inventory, monolith's `CInventory` queries over the world's `InventoryStores` with the
/// tree's configs: where each item stands, what is in hand, and what an owner carries and may carry. `InventoryMut`
/// changes the rows by the same rules.
#[derive(Clone, Copy, Debug)]
pub struct Inventory<'a> {
  pub config: &'a InventoryConfig,
  pub items: &'a ItemConfigs,
  pub stores: &'a InventoryStores,
}

impl<'a> Inventory<'a> {
  /// Where `item` stands in its owner's inventory; `None` for one not held by an owner or not placed yet.
  pub fn get_place(self, item: ObjectId) -> Option<ItemPlace> {
    self.stores.places.get(item).map(|entry| entry.place)
  }

  /// The slot `owner` holds in hand; 0 for none.
  pub fn get_active_slot(self, owner: ObjectId) -> u8 {
    self.stores.active.get(owner).copied().unwrap_or(0)
  }

  /// The item in `owner`'s `slot`.
  pub fn get_slot_item(self, registry: &ObjectRegistry, owner: ObjectId, slot: u8) -> Option<ObjectId> {
    registry
      .get_children(owner)
      .iter()
      .copied()
      .find(|child| self.get_place(*child) == Some(ItemPlace::Slot(slot)))
  }

  /// The item `owner` holds in hand, its active slot's; `None` with empty hands.
  pub fn get_active_item(self, registry: &ObjectRegistry, owner: ObjectId) -> Option<ObjectId> {
    self.get_slot_item(registry, owner, self.get_active_slot(owner))
  }

  /// The items `holder` holds, placed or not, in the registry's order: what a search of it shows and takes. An object
  /// of no item section is none.
  pub fn get_held_items(self, registry: &ObjectRegistry, holder: ObjectId) -> impl Iterator<Item = ObjectId> {
    registry
      .get_children(holder)
      .iter()
      .copied()
      .filter(move |child| self.find_config(registry, *child).is_some())
  }

  /// Whether the game's rule leaves `item` with its owner, neither dropped nor put into a box or a body by its command:
  /// a quest item (`CInventoryItem::IsQuestItem`). The rule alone, for what a window may offer: no guard is asked.
  pub fn is_kept(self, registry: &ObjectRegistry, item: ObjectId) -> bool {
    self.find_config(registry, item).is_some_and(|config| config.is_quest)
  }

  /// Every placed item `owner` holds: its slots by number, then the belt and the ruck, each in the order filled.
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

  /// The kilograms `owner` carries, `CInventory::CalcTotalWeight`: every item it holds, an ammo box by the rounds left.
  pub fn get_weight(self, registry: &ObjectRegistry, owner: ObjectId) -> f32 {
    registry
      .get_children(owner)
      .iter()
      .map(|child| self.get_item_weight(registry, *child))
      .fold(0.0, |total, weight| total + weight)
  }

  /// The kilograms `item` weighs, `CInventoryItem::Weight` and `CWeaponAmmo::Weight`; nothing for one no item section.
  pub fn get_item_weight(self, registry: &ObjectRegistry, item: ObjectId) -> f32 {
    let Some(config): Option<&ItemConfig> = self.find_config(registry, item) else {
      return 0.0;
    };

    match config.box_size {
      Some(0) => 0.0,
      Some(size) => {
        let rounds: u16 = registry.get_ammo().get(item).map_or(size, |ammo| ammo.rounds);

        config.weight * f32::from(rounds) / f32::from(size)
      }
      None => config.weight,
    }
  }

  /// The kilograms `owner`'s equipment adds to what it may carry (`CActor::get_additional_weight`): the actor's outfit
  /// and backpack in full and belt artefacts by their condition, a stalker's outfit alone by its own key.
  pub fn get_extra_weight(self, registry: &ObjectRegistry, owner: ObjectId) -> f32 {
    match Self::find_owner(registry, owner) {
      Some(InventoryOwner::Actor) => registry
        .get_children(owner)
        .iter()
        .filter_map(|child| {
          let share: f32 = match self.get_place(*child)? {
            // `CArtefact::AdditionalInventoryWeight` times `GetCondition`.
            ItemPlace::Belt => registry.get_items().get(*child).map_or(1.0, |row| row.condition),
            ItemPlace::Slot(InventoryConfig::OUTFIT_SLOT | InventoryConfig::BACKPACK_SLOT) => 1.0,
            _ => return None,
          };

          Some(self.find_config(registry, *child)?.extra_weight * share)
        })
        .fold(0.0, |total, weight| total + weight),
      Some(InventoryOwner::Stalker) => self
        .find_worn(registry, (owner, InventoryConfig::OUTFIT_SLOT))
        .map_or(0.0, |config| config.extra_weight_npc),
      None => 0.0,
    }
  }

  /// The kilograms `owner` may carry, `MaxCarryWeight`: its section's own or `[inventory]`'s, plus what its equipment
  /// adds.
  pub fn get_max_weight(self, registry: &ObjectRegistry, owner: ObjectId) -> f32 {
    let base: f32 = registry
      .get_records()
      .get(owner)
      .map_or(self.config.max_weight, |record| {
        self.config.get_owner_weight(&record.section)
      });

    base + self.get_extra_weight(registry, owner)
  }

  /// Artefacts `owner`'s belt holds, `BeltWidth`: its outfit's count for the actor, none for anyone else.
  pub fn get_belt_width(self, registry: &ObjectRegistry, owner: ObjectId) -> u32 {
    if Self::find_owner(registry, owner) != Some(InventoryOwner::Actor) {
      return 0;
    }

    self
      .find_worn(registry, (owner, InventoryConfig::OUTFIT_SLOT))
      .map_or(0, |config| config.belt_width)
  }

  /// `CInventory::CanPutInSlot`: a slot that exists and is empty, not an outfit or PDA for a stalker, and a helmet or
  /// backpack only where the outfit worn leaves room.
  pub(crate) fn can_put_in_slot(
    self,
    registry: &ObjectRegistry,
    (owner, kind): (ObjectId, InventoryOwner),
    slot: u8,
  ) -> bool {
    if self.config.get_slot(slot).is_none() || self.get_slot_item(registry, owner, slot).is_some() {
      return false;
    }

    if kind == InventoryOwner::Stalker && matches!(slot, InventoryConfig::OUTFIT_SLOT | InventoryConfig::PDA_SLOT) {
      return false;
    }

    let outfit: Option<&ItemConfig> = self.find_worn(registry, (owner, InventoryConfig::OUTFIT_SLOT));

    match slot {
      InventoryConfig::HELMET_SLOT => outfit.is_none_or(|outfit| outfit.is_helmet_allowed),
      InventoryConfig::BACKPACK_SLOT => outfit.is_none_or(|outfit| outfit.is_backpack_allowed),
      _ => true,
    }
  }

  /// `CInventory::CanPutInBelt`, without the free-room check Anomaly removed: the actor's belt, an item that hangs
  /// there, and room left of its outfit's count.
  pub(crate) fn can_put_in_belt(
    self,
    registry: &ObjectRegistry,
    (owner, kind): (ObjectId, InventoryOwner),
    config: &ItemConfig,
  ) -> bool {
    if kind != InventoryOwner::Actor || !config.is_belt {
      return false;
    }

    let on_belt: usize = registry
      .get_children(owner)
      .iter()
      .filter(|child| self.get_place(**child) == Some(ItemPlace::Belt))
      .count();

    (on_belt as u64) < u64::from(self.get_belt_width(registry, owner))
  }

  /// The config of the item in `owner`'s `slot`; `None` for an empty slot.
  pub fn find_worn(self, registry: &ObjectRegistry, (owner, slot): (ObjectId, u8)) -> Option<&'a ItemConfig> {
    self
      .get_slot_item(registry, owner, slot)
      .and_then(|item| self.find_config(registry, item))
  }

  /// The config of `item`'s section; `None` for an object of no item section.
  pub fn find_config(self, registry: &ObjectRegistry, item: ObjectId) -> Option<&'a ItemConfig> {
    self.items.get(&registry.get_records().get(item)?.section)
  }

  /// Returns what kind of owner `owner` is when it may take `item` beside what it holds, as `CInventory::CanTakeItem`
  /// checks a take: the item's section allows taking it, and a stalker stays within its weight.
  ///
  /// # Errors
  ///
  /// Refuses an owner keeping no inventory, an object of no item section, an item its section forbids taking, and a
  /// stalker past its weight.
  pub(crate) fn check_take(
    self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    item: ObjectId,
  ) -> Result<InventoryOwner, InventoryRefusal> {
    let kind: InventoryOwner = Self::find_owner(registry, owner).ok_or(InventoryRefusal::NoOwner)?;
    let config: &ItemConfig = self.find_config(registry, item).ok_or(InventoryRefusal::NoItem)?;

    if !config.can_take {
      return Err(InventoryRefusal::CannotTake);
    }

    if kind == InventoryOwner::Stalker
      && self.get_weight(registry, owner) + self.get_item_weight(registry, item) > self.get_max_weight(registry, owner)
    {
      return Err(InventoryRefusal::TooHeavy);
    }

    Ok(kind)
  }

  /// What kind of owner `owner` is by its class; `None` for an object that keeps no inventory.
  pub fn find_owner(registry: &ObjectRegistry, owner: ObjectId) -> Option<InventoryOwner> {
    let record: &ObjectRecord = registry.get_records().get(owner)?;

    InventoryOwner::of_class(AlifeClass::from_cls_id(&record.class))
  }
}
