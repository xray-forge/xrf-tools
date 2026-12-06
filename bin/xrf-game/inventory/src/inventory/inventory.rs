use std::sync::Arc;

use xrf_game_objects::{
  ObjectAmmo, ObjectId, ObjectItem, ObjectLifecycle, ObjectPlace, ObjectRecord, ObjectRegistry, ObjectSwitching,
  ObjectTable, ObjectWeapon, StateDigest, StateHasher,
};
use xrf_spawn::{AlifeClass, ClsId};

use crate::inventory::inventory_config::InventoryConfig;
use crate::inventory::inventory_owner::InventoryOwner;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::item::item_config::ItemConfig;
use crate::item::item_configs::ItemConfigs;
use crate::item::item_entry::ItemEntry;
use crate::item::item_place::ItemPlace;

/// Every owner's inventory as monolith's `CInventory` keeps it: where each held item stands (a slot, the belt or the
/// ruck) and each owner's slot in hand. Who holds an item is the registry's parent relation; this keeps only places, so
/// an item the registry gives an owner stands nowhere until placed, as a spawned child does until its owner takes it.
///
/// Places live while their item is online: an item taken offline with its owner loses its place, as monolith clears its
/// client data, and is placed again when it comes back ([`Self::place_online`]).
#[derive(Clone, Debug)]
pub struct Inventory {
  config: InventoryConfig,
  items: Arc<ItemConfigs>,
  places: ObjectTable<ItemEntry>,
  /// Each owner's slot in hand, absent for none.
  active: ObjectTable<u8>,
  /// Placements made, ordering the belt and the ruck.
  placements: u64,
}

impl Inventory {
  pub fn new(config: InventoryConfig, items: Arc<ItemConfigs>) -> Self {
    Self {
      config,
      items,
      places: ObjectTable::default(),
      active: ObjectTable::default(),
      placements: 0,
    }
  }

  pub fn get_config(&self) -> &InventoryConfig {
    &self.config
  }

  pub fn get_items(&self) -> &ItemConfigs {
    &self.items
  }

  /// Where `item` stands in its owner's inventory; `None` for one not held by an owner or not placed yet.
  pub fn get_place(&self, item: ObjectId) -> Option<ItemPlace> {
    self.places.get(item).map(|entry| entry.place)
  }

  /// The slot `owner` holds in hand; 0 for none.
  pub fn get_active_slot(&self, owner: ObjectId) -> u8 {
    self.active.get(owner).copied().unwrap_or(0)
  }

  /// The item in `owner`'s `slot`.
  pub fn get_slot_item(&self, registry: &ObjectRegistry, owner: ObjectId, slot: u8) -> Option<ObjectId> {
    registry
      .get_children(owner)
      .iter()
      .copied()
      .find(|child| self.get_place(*child) == Some(ItemPlace::Slot(slot)))
  }

  /// The item `owner` holds in hand, its active slot's; `None` with empty hands.
  pub fn get_active_item(&self, registry: &ObjectRegistry, owner: ObjectId) -> Option<ObjectId> {
    self.get_slot_item(registry, owner, self.get_active_slot(owner))
  }

  /// Every placed item `owner` holds: its slots by number, then the belt and the ruck, each in the order filled.
  pub fn list(&self, registry: &ObjectRegistry, owner: ObjectId) -> Vec<(ObjectId, ItemPlace)> {
    let mut items: Vec<(ObjectId, ItemEntry)> = registry
      .get_children(owner)
      .iter()
      .filter_map(|child| Some((*child, *self.places.get(*child)?)))
      .collect();

    items.sort_by_key(|(_, entry)| match entry.place {
      ItemPlace::Slot(slot) => (0, u64::from(slot)),
      ItemPlace::Belt => (1, entry.order),
      ItemPlace::Ruck => (2, entry.order),
    });

    items.into_iter().map(|(item, entry)| (item, entry.place)).collect()
  }

  /// The kilograms `owner` carries, `CInventory::CalcTotalWeight`: every item it holds, an ammo box by the rounds left.
  pub fn get_weight(&self, registry: &ObjectRegistry, owner: ObjectId) -> f32 {
    registry
      .get_children(owner)
      .iter()
      .map(|child| self.get_item_weight(registry, *child))
      .fold(0.0, |total, weight| total + weight)
  }

  /// The kilograms `item` weighs, `CInventoryItem::Weight` and `CWeaponAmmo::Weight`; nothing for one no item section.
  pub fn get_item_weight(&self, registry: &ObjectRegistry, item: ObjectId) -> f32 {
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
  pub fn get_extra_weight(&self, registry: &ObjectRegistry, owner: ObjectId) -> f32 {
    match self.find_owner(registry, owner) {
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
        .get_slot_item(registry, owner, InventoryConfig::OUTFIT_SLOT)
        .and_then(|outfit| self.find_config(registry, outfit))
        .map_or(0.0, |config| config.extra_weight_npc),
      None => 0.0,
    }
  }

  /// The kilograms `owner` may carry, `MaxCarryWeight`: its section's own or `[inventory]`'s, plus what its equipment
  /// adds.
  pub fn get_max_weight(&self, registry: &ObjectRegistry, owner: ObjectId) -> f32 {
    let base: f32 = registry
      .get_records()
      .get(owner)
      .map_or(self.config.max_weight, |record| {
        self.config.get_owner_weight(&record.section)
      });

    base + self.get_extra_weight(registry, owner)
  }

  /// Artefacts `owner`'s belt holds, `BeltWidth`: its outfit's count for the actor, none for anyone else.
  pub fn get_belt_width(&self, registry: &ObjectRegistry, owner: ObjectId) -> u32 {
    if self.find_owner(registry, owner) != Some(InventoryOwner::Actor) {
      return 0;
    }

    self
      .get_slot_item(registry, owner, InventoryConfig::OUTFIT_SLOT)
      .and_then(|outfit| self.find_config(registry, outfit))
      .map_or(0, |config| config.belt_width)
  }

  /// `owner` takes `item` from the world, `CInventory::Take` after `CanTakeItem`: the registry gives it to the owner and
  /// it is placed by the item's rules, the actor taking a slotted item in hand when none is. Answers where it stands.
  ///
  /// # Errors
  ///
  /// Refuses an item another holds or the section forbids, an owner that keeps no inventory, and a stalker past its
  /// weight.
  pub fn take(
    &mut self,
    registry: &mut ObjectRegistry,
    owner: ObjectId,
    item: ObjectId,
  ) -> Result<ItemPlace, InventoryRefusal> {
    let kind: InventoryOwner = self.find_owner(registry, owner).ok_or(InventoryRefusal::NoOwner)?;
    let config: &ItemConfig = self.find_config(registry, item).ok_or(InventoryRefusal::NoItem)?;

    match registry.get_parent(item) {
      Some(holder) if holder == owner && self.places.contains(item) => return Err(InventoryRefusal::AlreadyThere),
      Some(holder) if holder != owner => return Err(InventoryRefusal::HeldElsewhere),
      _ => {}
    }

    if !config.can_take {
      return Err(InventoryRefusal::CannotTake);
    }

    if kind == InventoryOwner::Stalker
      && self.get_weight(registry, owner) + self.get_item_weight(registry, item) > self.get_max_weight(registry, owner)
    {
      return Err(InventoryRefusal::TooHeavy);
    }

    if !registry.set_parent(item, Some(owner)) {
      return Err(InventoryRefusal::NoItem);
    }

    Ok(self.place(registry, (owner, kind), item))
  }

  /// Makes a new item of `section` in `owner`'s hands at `tick`, as `alife():create` with a parent spawns one: made where
  /// its owner stands, an ammo box full, held, and with an online owner online and placed by `Take`'s rules; an offline
  /// owner's item stands nowhere until its owner comes online. Answers the new item.
  ///
  /// # Errors
  ///
  /// Refuses a section that makes no inventory item, an owner that keeps no inventory, and a registry out of ids.
  pub fn give(
    &mut self,
    registry: &mut ObjectRegistry,
    (owner, section): (ObjectId, &str),
    tick: u64,
  ) -> Result<ObjectId, InventoryRefusal> {
    let kind: InventoryOwner = self.find_owner(registry, owner).ok_or(InventoryRefusal::NoOwner)?;
    let class: ClsId = self.items.get_class(section).ok_or(InventoryRefusal::NoItem)?.clone();
    let box_size: Option<u16> = self.items.get(section).and_then(|config| config.box_size);
    let place: ObjectPlace = registry.get_place(owner).ok_or(InventoryRefusal::NoOwner)?;
    let item: ObjectId = registry
      .create(
        ObjectRecord {
          section: String::from(section),
          name: String::new(),
          class: class.clone(),
          position: place.position,
          direction: place.direction,
          game_vertex: place.game_vertex,
          level_vertex: place.level_vertex,
          story_id: None,
          spawn_id: ObjectRecord::NO_SPAWN_ID,
          switching: ObjectSwitching::of_class(AlifeClass::from_cls_id(&class), ObjectSwitching::CREATED_FLAGS),
        },
        place.level,
      )
      .ok_or(InventoryRefusal::NoItem)?;

    registry.set_name(item, ObjectRecord::name_created(section, item));
    registry.set_parent(item, Some(owner));

    registry.set_item(
      item,
      ObjectItem {
        condition: ObjectItem::NEW_CONDITION,
      },
    );

    if let Some(rounds) = box_size {
      registry.set_ammo(item, ObjectAmmo { rounds });
    }

    // `CSE_ALifeItemWeapon`'s constructor loads nothing and attaches nothing.
    if AlifeClass::from_cls_id(&class).is_weapon() {
      registry.set_weapon(
        item,
        ObjectWeapon {
          rounds: 0,
          ammo_type: 0,
          addon_flags: 0,
        },
      );
    }

    if registry.is_online(owner) {
      registry.bring_online(owner, tick);
      self.place(registry, (owner, kind), item);
    }

    Ok(item)
  }

  /// Places every item `owner` holds that stands nowhere yet, in the order the registry gives them, as an owner coming
  /// online takes its children; the actor takes the first slotted one in hand. Answers how many it placed.
  pub fn place_held(&mut self, registry: &ObjectRegistry, owner: ObjectId) -> usize {
    let Some(kind): Option<InventoryOwner> = self.find_owner(registry, owner) else {
      return 0;
    };
    let unplaced: Vec<ObjectId> = registry
      .get_children(owner)
      .iter()
      .copied()
      .filter(|child| !self.places.contains(*child) && self.find_config(registry, *child).is_some())
      .collect();

    for item in &unplaced {
      self.place(registry, (owner, kind), *item);
    }

    unplaced.len()
  }

  /// Places what every owner the registry brought online holds, in `lifecycle`'s order.
  pub fn place_online(&mut self, registry: &ObjectRegistry, lifecycle: &ObjectLifecycle) -> usize {
    lifecycle
      .get_online()
      .iter()
      .map(|owner| self.place_held(registry, *owner))
      .sum()
  }

  /// Moves `item`, which `owner` holds, to `place`: `CInventory::Slot`, `Belt` or `Ruck` as the UI asks them, the item
  /// only to its own slot. A slotted item reaching an empty hand is taken in hand; one leaving the hand leaves it empty.
  ///
  /// # Errors
  ///
  /// Refuses an item `owner` does not hold, one already there, and a slot or belt that does not take it.
  pub fn move_to(
    &mut self,
    registry: &ObjectRegistry,
    (owner, item): (ObjectId, ObjectId),
    place: ItemPlace,
  ) -> Result<(), InventoryRefusal> {
    let kind: InventoryOwner = self.find_owner(registry, owner).ok_or(InventoryRefusal::NoOwner)?;

    if registry.get_parent(item) != Some(owner) {
      return Err(InventoryRefusal::NotHeld);
    }

    let config: &ItemConfig = self.find_config(registry, item).ok_or(InventoryRefusal::NoItem)?;
    let current: Option<ItemPlace> = self.get_place(item);

    if current == Some(place) {
      return Err(InventoryRefusal::AlreadyThere);
    }

    match place {
      ItemPlace::Slot(slot) if config.slot != Some(slot) || !self.can_put_in_slot(registry, (owner, kind), slot) => {
        return Err(InventoryRefusal::SlotRefused);
      }
      ItemPlace::Belt if !self.can_put_in_belt(registry, (owner, kind), config) => {
        return Err(InventoryRefusal::BeltRefused);
      }
      _ => {}
    }

    self.leave_hand(owner, current);
    self.set_place(item, place);

    if let ItemPlace::Slot(slot) = place {
      self.take_in_hand(owner, slot);
      self.ruck_forbidden((registry, owner), (kind, slot));
    }

    Ok(())
  }

  /// `owner` drops `item` where `place` stands it, `CInventory::DropItem`: it leaves its place and the hand, and the
  /// registry lets it go there.
  ///
  /// # Errors
  ///
  /// Refuses an item `owner` does not hold.
  pub fn drop_item(
    &mut self,
    registry: &mut ObjectRegistry,
    (owner, item): (ObjectId, ObjectId),
    place: ObjectPlace,
  ) -> Result<(), InventoryRefusal> {
    if registry.get_parent(item) != Some(owner) {
      return Err(InventoryRefusal::NotHeld);
    }

    let current: Option<ItemPlace> = self.places.remove(item).map(|entry| entry.place);

    self.leave_hand(owner, current);
    registry.set_parent(item, None);
    registry.teleport_to(item, place);

    Ok(())
  }

  /// `owner` takes `slot`'s item in hand, or puts it away when it is in hand already, as `CInventory::ActiveWeapon`
  /// toggles it; slot 0 puts away whatever is. Answers the slot in hand after.
  ///
  /// # Errors
  ///
  /// Refuses an empty slot and one whose item cannot be taken in hand (`slot_active_N`).
  pub fn activate(&mut self, registry: &ObjectRegistry, owner: ObjectId, slot: u8) -> Result<u8, InventoryRefusal> {
    self.find_owner(registry, owner).ok_or(InventoryRefusal::NoOwner)?;

    if slot == 0 || self.get_active_slot(owner) == slot {
      self.active.remove(owner);

      return Ok(0);
    }

    let is_active: bool = self.config.get_slot(slot).is_some_and(|it| it.is_active);

    if !is_active || self.get_slot_item(registry, owner, slot).is_none() {
      return Err(InventoryRefusal::CannotActivate);
    }

    self.active.insert(owner, slot);

    Ok(slot)
  }

  /// Drops the places of items released or taken offline, and the hands of owners released or taken offline.
  pub fn forget(&mut self, lifecycle: &ObjectLifecycle) {
    self.places.forget(lifecycle);
    self.places.forget_offline(lifecycle);
    self.active.forget(lifecycle);
    self.active.forget_offline(lifecycle);
  }

  /// Places a newly held `item` by `Take`'s rules for a place not given: its slot where free and allowed, unless it goes
  /// to the ruck first, else the belt, else the ruck. The actor takes a slotted item in hand when none is.
  fn place(
    &mut self,
    registry: &ObjectRegistry,
    (owner, kind): (ObjectId, InventoryOwner),
    item: ObjectId,
  ) -> ItemPlace {
    let place: ItemPlace = match self.find_config(registry, item) {
      Some(config) if !config.is_ruck_default => match config.slot {
        Some(slot) if self.can_put_in_slot(registry, (owner, kind), slot) => ItemPlace::Slot(slot),
        _ if self.can_put_in_belt(registry, (owner, kind), config) => ItemPlace::Belt,
        _ => ItemPlace::Ruck,
      },
      _ => ItemPlace::Ruck,
    };

    self.set_place(item, place);

    if let (ItemPlace::Slot(slot), InventoryOwner::Actor) = (place, kind) {
      self.take_in_hand(owner, slot);
      self.ruck_forbidden((registry, owner), (kind, slot));
    }

    place
  }

  /// `CCustomOutfit::OnMoveToSlot`: an outfit the actor puts on in `slot` moves to the ruck the helmet and backpack it
  /// leaves no room for.
  fn ruck_forbidden(&mut self, (registry, owner): (&ObjectRegistry, ObjectId), (kind, slot): (InventoryOwner, u8)) {
    if kind != InventoryOwner::Actor || slot != InventoryConfig::OUTFIT_SLOT {
      return;
    }

    let Some(outfit) = self
      .get_slot_item(registry, owner, InventoryConfig::OUTFIT_SLOT)
      .and_then(|outfit| self.find_config(registry, outfit))
    else {
      return;
    };
    let forbidden: [(u8, bool); 2] = [
      (InventoryConfig::HELMET_SLOT, outfit.is_helmet_allowed),
      (InventoryConfig::BACKPACK_SLOT, outfit.is_backpack_allowed),
    ];

    for (slot, is_allowed) in forbidden {
      if !is_allowed && let Some(item) = self.get_slot_item(registry, owner, slot) {
        self.leave_hand(owner, Some(ItemPlace::Slot(slot)));
        self.set_place(item, ItemPlace::Ruck);
      }
    }
  }

  /// `CInventory::CanPutInSlot`: a slot that exists and is empty, not an outfit or PDA for a stalker, and a helmet or
  /// backpack only where the outfit worn leaves room.
  fn can_put_in_slot(&self, registry: &ObjectRegistry, (owner, kind): (ObjectId, InventoryOwner), slot: u8) -> bool {
    if self.config.get_slot(slot).is_none() || self.get_slot_item(registry, owner, slot).is_some() {
      return false;
    }

    if kind == InventoryOwner::Stalker && matches!(slot, InventoryConfig::OUTFIT_SLOT | InventoryConfig::PDA_SLOT) {
      return false;
    }

    let outfit: Option<&ItemConfig> = self
      .get_slot_item(registry, owner, InventoryConfig::OUTFIT_SLOT)
      .and_then(|outfit| self.find_config(registry, outfit));

    match slot {
      InventoryConfig::HELMET_SLOT => outfit.is_none_or(|outfit| outfit.is_helmet_allowed),
      InventoryConfig::BACKPACK_SLOT => outfit.is_none_or(|outfit| outfit.is_backpack_allowed),
      _ => true,
    }
  }

  /// `CInventory::CanPutInBelt`, without the free-room check Anomaly removed: the actor's belt, an item that hangs there,
  /// and room left of its outfit's count.
  fn can_put_in_belt(
    &self,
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

  fn set_place(&mut self, item: ObjectId, place: ItemPlace) {
    self.placements += 1;
    self.places.insert(
      item,
      ItemEntry {
        place,
        order: self.placements,
      },
    );
  }

  /// Takes `slot`'s item in hand when the hand is empty and the slot's item may be, as `Slot` activates: never the PDA.
  fn take_in_hand(&mut self, owner: ObjectId, slot: u8) {
    let is_active: bool = self.config.get_slot(slot).is_some_and(|it| it.is_active);

    if is_active && slot != InventoryConfig::PDA_SLOT && !self.active.contains(owner) {
      self.active.insert(owner, slot);
    }
  }

  /// Empties `owner`'s hand when an item leaves the slot in it from `place`.
  fn leave_hand(&mut self, owner: ObjectId, place: Option<ItemPlace>) {
    if let Some(ItemPlace::Slot(slot)) = place
      && self.get_active_slot(owner) == slot
    {
      self.active.remove(owner);
    }
  }

  fn find_owner(&self, registry: &ObjectRegistry, owner: ObjectId) -> Option<InventoryOwner> {
    let record: &ObjectRecord = registry.get_records().get(owner)?;

    InventoryOwner::of_class(AlifeClass::from_cls_id(&record.class))
  }

  fn find_config(&self, registry: &ObjectRegistry, item: ObjectId) -> Option<&ItemConfig> {
    self.items.get(&registry.get_records().get(item)?.section)
  }
}

impl StateDigest for Inventory {
  /// Digests the places, hands and placement count; the configs are the tree's and digest nothing.
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      config: _,
      items: _,
      places,
      active,
      placements,
    } = self;

    places.digest(hasher);
    active.digest(hasher);
    placements.digest(hasher);
  }
}
