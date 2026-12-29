use xray_spawn::ClsId;
use xrf_game_objects::{ObjectAmmo, ObjectId, ObjectLifecycle, ObjectPlace, ObjectRegistry, TeleportCause};
use xrf_math::glam::Vec3;

use crate::creature::creature_inventory_definition::CreatureInventoryDefinition;
use crate::hooks::inventory_drop::InventoryDrop;
use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_command::InventoryCommand;
use crate::inventory::inventory_config::InventoryConfig;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::inventory::inventory_stores::InventoryStores;
use crate::item::item_definition::ItemDefinition;
use crate::item::item_definitions::ItemDefinitions;
use crate::item::item_entry::ItemEntry;
use crate::item::item_gear::ItemGear;
use crate::item::item_place::ItemPlace;
use crate::item::item_use_ask::ItemUseAsk;
use crate::quick::quick_slot_change::QuickSlotChange;
use crate::scene::inventory_scene::InventoryScene;
use crate::scene::inventory_scene_mut::InventorySceneMut;
use crate::search::holder_search::HolderSearch;

/// Change of the owners' inventories at `tick`, by the rules of X-Ray's `CInventory`: taking, giving, moving, dropping
/// and activating items, and placing the items of owners brought online. [`Self::get`] gives read access.
#[derive(Debug)]
pub struct InventoryMut<'a> {
  pub config: &'a InventoryConfig,
  pub items: &'a ItemDefinitions,
  pub stores: &'a mut InventoryStores,
  pub tick: u64,
}

impl<'a> InventoryMut<'a> {
  /// Greatest distance from an owner's eye to an item it takes, in metres. X-Ray uses it for the pickup ray and the
  /// call-of-duty pickup (`Actor.cpp`, `Actor_Feel.cpp`).
  pub const PICKUP_REACH: f32 = 2.0;

  /// Distance ahead of an owner's eye at which it drops an item, in metres. The item then lies on the ground below,
  /// because items have no physics bodies to throw.
  pub const DROP_AHEAD: f32 = 0.5;

  /// Height above its feet from which an owner without an eye drops an item, in metres. It clears a floor that the feet
  /// stand slightly under.
  const DROP_HEIGHT: f32 = 1.0;

  /// Returns read access to the current rows.
  pub fn get(&self) -> Inventory<'_> {
    Inventory {
      config: self.config,
      items: self.items,
      stores: self.stores,
    }
  }

  /// Returns the inventory of `owner`, which stays readable while the rows change.
  ///
  /// # Errors
  ///
  /// Refuses an object that keeps none.
  pub(crate) fn require_inventory(
    &self,
    registry: &ObjectRegistry,
    owner: ObjectId,
  ) -> Result<&'a CreatureInventoryDefinition, InventoryRefusal> {
    let config: &'a InventoryConfig = self.config;

    config.creatures.find(registry, owner).ok_or(InventoryRefusal::NoOwner)
  }

  /// Returns the same change borrowed for a shorter time.
  pub fn reborrow(&mut self) -> InventoryMut<'_> {
    InventoryMut {
      config: self.config,
      items: self.items,
      stores: self.stores,
      tick: self.tick,
    }
  }

  /// Applies `command` of `owner` to the rows and the registry of `scene`. For a `Use` or `UseQuick` that is possible
  /// now, it returns the use, which the game makes at its next tick.
  ///
  /// An owner with an eye takes items only within [`Self::PICKUP_REACH`], and searches only within
  /// [`Inventory::SEARCH_REACH`] and where the hooks allow. A dropped item lands on the ground ahead of the eye, or at
  /// the feet of an owner without one.
  ///
  /// # Errors
  ///
  /// Refuses an id that names no object, an item out of reach, and everything the command's own rule refuses.
  pub fn apply(
    &mut self,
    owner: ObjectId,
    command: InventoryCommand,
    scene: InventorySceneMut<'_>,
  ) -> Result<Option<ItemUseAsk>, InventoryRefusal> {
    let find_id = |raw: u64| ObjectId::of_raw(raw).ok_or(InventoryRefusal::NoItem);
    let ask = |item: ObjectId| Some(ItemUseAsk { owner, item });

    match command {
      InventoryCommand::Take { item } => {
        let item: ObjectId = find_id(item)?;

        // The item is in another holder, which the owner must be able to search.
        if let Some(holder) = scene.registry.get_parent(item).filter(|holder| *holder != owner) {
          return self
            .take_from(scene, HolderSearch { owner, holder }, item)
            .map(|_| None);
        }

        let position: Vec3 = scene
          .registry
          .get_records()
          .get(item)
          .ok_or(InventoryRefusal::NoItem)?
          .position;

        if scene
          .world
          .get_eye(owner)
          .is_some_and(|(eye, _)| position.distance(eye) > Self::PICKUP_REACH)
        {
          return Err(InventoryRefusal::OutOfReach);
        }

        self.take(scene.registry, owner, item).map(|_| None)
      }
      InventoryCommand::TakeAll { holder } => {
        let search: HolderSearch = HolderSearch {
          owner,
          holder: find_id(holder)?,
        };

        self.take_all_from(scene, search).map(|()| None)
      }
      InventoryCommand::Put { holder, item } => {
        let search: HolderSearch = HolderSearch {
          owner,
          holder: find_id(holder)?,
        };

        self.put_into(scene, search, find_id(item)?).map(|()| None)
      }
      InventoryCommand::Move { item, place } => self
        .move_to(scene.registry, owner, find_id(item)?, place)
        .map(|()| None),
      InventoryCommand::Drop { item } => self.drop_ahead(scene, owner, find_id(item)?, false).map(|()| None),
      InventoryCommand::DropActive => {
        let item: ObjectId = self
          .get()
          .get_active_item(scene.registry, owner)
          .ok_or(InventoryRefusal::HandEmpty)?;

        self.drop_ahead(scene, owner, item, true).map(|()| None)
      }
      InventoryCommand::Activate { slot } => self.activate(scene.registry, owner, slot).map(|_| None),
      // The game applies the item's effects, so the use is only checked here. `use_item` makes it at the next tick.
      InventoryCommand::Use { item } => {
        let item: ObjectId = find_id(item)?;

        self.get().check_use(scene.registry, owner, item).map(|_| ask(item))
      }
      InventoryCommand::SetQuick { slot, section } => self
        .set_quick(scene.registry, owner, QuickSlotChange { slot, section })
        .map(|()| None),
      InventoryCommand::UseQuick { slot } => {
        let item: ObjectId = self.get().find_quick_item(scene.registry, owner, slot)?;

        self.get().check_use(scene.registry, owner, item).map(|_| ask(item))
      }
    }
  }

  /// Gives `item` from the world to `owner` and returns its place (`CInventory::Take`, `CanTakeItem`).
  ///
  /// An online item is placed by its rules, and an owner that wields what it takes has a slotted item in an empty hand.
  /// The result is `None` for an offline owner, whose items have no place until it comes online.
  ///
  /// # Errors
  ///
  /// Refuses an item held by another or forbidden by its section, an owner without an inventory, and an item too heavy
  /// for an owner limited by weight.
  pub fn take(
    &mut self,
    registry: &mut ObjectRegistry,
    owner: ObjectId,
    item: ObjectId,
  ) -> Result<Option<ItemPlace>, InventoryRefusal> {
    let read: Inventory<'_> = self.get();
    let inventory: &CreatureInventoryDefinition = self.require_inventory(registry, owner)?;

    // An object without an item section is refused before its holder is checked.
    read.find_definition(registry, item).ok_or(InventoryRefusal::NoItem)?;

    match registry.get_parent(item) {
      Some(holder) if holder == owner && self.stores.places.contains(item) => {
        return Err(InventoryRefusal::AlreadyThere);
      }
      Some(holder) if holder != owner => return Err(InventoryRefusal::HeldElsewhere),
      _ => {}
    }

    read.check_take(registry, owner, item)?;

    if !registry.transfer(item, Some(owner), self.tick) {
      return Err(InventoryRefusal::NoItem);
    }

    Ok(
      registry
        .is_online(item)
        .then(|| self.place(registry, owner, inventory, item)),
    )
  }

  /// Creates a new item of `section` in the hands of `owner` and returns it, as `alife():create` with a parent does.
  ///
  /// [`ItemDefinitions::fill_made`] fills its rows. The item of an online owner is online and placed as by
  /// [`Self::take`], and that of an offline owner has no place until the owner comes online.
  ///
  /// # Errors
  ///
  /// Refuses a section that makes no inventory item, an owner without an inventory, and a registry out of ids.
  pub fn give(
    &mut self,
    registry: &mut ObjectRegistry,
    owner: ObjectId,
    section: &str,
  ) -> Result<ObjectId, InventoryRefusal> {
    let inventory: &CreatureInventoryDefinition = self.require_inventory(registry, owner)?;
    let class: &ClsId = self.items.get_class(section).ok_or(InventoryRefusal::NoItem)?;
    let place: ObjectPlace = registry.get_place(owner).ok_or(InventoryRefusal::NoOwner)?;
    let item: ObjectId = registry
      .create_in_play(section, class, place)
      .ok_or(InventoryRefusal::NoItem)?;

    self.items.fill_made(registry, item);
    registry.transfer(item, Some(owner), self.tick);

    if registry.is_online(item) {
      self.place(registry, owner, inventory, item);
    }

    Ok(item)
  }

  /// Creates `rounds` rounds of ammo `section` in the hands of `owner` and returns the boxes, as X-Ray's
  /// `spawnAmmoForObject`. The boxes hold `box_size` rounds each, and the last one the rest.
  ///
  /// # Errors
  ///
  /// Refuses as [`Self::give`] does, and a section without a box size.
  pub fn give_rounds(
    &mut self,
    registry: &mut ObjectRegistry,
    owner: ObjectId,
    section: &str,
    rounds: u16,
  ) -> Result<Vec<ObjectId>, InventoryRefusal> {
    let box_size: u16 = self
      .items
      .get(section)
      .and_then(|definition| definition.box_size)
      .filter(|size| *size > 0)
      .ok_or(InventoryRefusal::NoItem)?;
    let mut boxes: Vec<ObjectId> = Vec::new();
    let mut left: u16 = rounds;

    while left > 0 {
      let held: u16 = left.min(box_size);
      let item: ObjectId = self.give(registry, owner, section)?;

      registry.set_ammo(item, ObjectAmmo { rounds: held });
      boxes.push(item);
      left -= held;
    }

    Ok(boxes)
  }

  /// Places every item of `owner` that has no place yet, in the registry's order, and returns how many it placed. An
  /// owner that wields what it takes has the first slotted one in hand.
  pub fn place_held(&mut self, registry: &ObjectRegistry, owner: ObjectId) -> usize {
    let Ok(inventory) = self.require_inventory(registry, owner) else {
      return 0;
    };
    let read: Inventory<'_> = self.get();
    let unplaced: Vec<ObjectId> = read
      .get_held_items(registry, owner)
      .filter(|item| !read.stores.places.contains(*item))
      .collect();

    for item in &unplaced {
      self.place(registry, owner, inventory, *item);
    }

    unplaced.len()
  }

  /// Places the items of every owner that came online, in the order of `lifecycle`, and returns how many it placed.
  pub fn place_online(&mut self, registry: &ObjectRegistry, lifecycle: &ObjectLifecycle) -> usize {
    lifecycle
      .get_online()
      .iter()
      .map(|owner| self.place_held(registry, *owner))
      .sum()
  }

  /// Moves `item`, which `owner` holds, to `place` (`CInventory::Slot`, `Belt`, `Ruck`).
  ///
  /// An item fits only its own slot. A slotted item is taken into an empty hand, and moving the item in hand empties
  /// it.
  ///
  /// # Errors
  ///
  /// Refuses an item `owner` does not hold, one already at `place`, and a slot or belt that does not take it.
  pub fn move_to(
    &mut self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    item: ObjectId,
    place: ItemPlace,
  ) -> Result<(), InventoryRefusal> {
    let inventory: &CreatureInventoryDefinition = self.require_inventory(registry, owner)?;

    if registry.get_parent(item) != Some(owner) {
      return Err(InventoryRefusal::NotHeld);
    }

    let read: Inventory<'_> = self.get();
    let definition: &ItemDefinition = read.find_definition(registry, item).ok_or(InventoryRefusal::NoItem)?;
    let current: Option<ItemPlace> = read.get_place(item);

    if current == Some(place) {
      return Err(InventoryRefusal::AlreadyThere);
    }

    match place {
      ItemPlace::Slot(slot)
        if definition.slot != Some(slot) || !read.can_put_in_slot(registry, owner, inventory, slot) =>
      {
        return Err(InventoryRefusal::SlotRefused);
      }
      ItemPlace::Belt if !read.can_put_in_belt(registry, owner, inventory, definition) => {
        return Err(InventoryRefusal::BeltRefused);
      }
      _ => {}
    }

    self.leave_hand(owner, current);
    self.set_place(item, place);

    if let ItemPlace::Slot(slot) = place {
      self.take_in_hand(owner, slot);
      self.ruck_forbidden(registry, owner, slot);
    }

    Ok(())
  }

  /// Drops `item` of `owner` at `place`, out of its inventory place and the hand (`CInventory::DropItem`). No guard
  /// runs, and the rules for an owner's own command are those of [`Self::apply`].
  ///
  /// # Errors
  ///
  /// Refuses an item `owner` does not hold.
  pub fn drop_item(
    &mut self,
    registry: &mut ObjectRegistry,
    owner: ObjectId,
    item: ObjectId,
    place: ObjectPlace,
  ) -> Result<(), InventoryRefusal> {
    if registry.get_parent(item) != Some(owner) {
      return Err(InventoryRefusal::NotHeld);
    }

    let current: Option<ItemPlace> = self.stores.places.remove(item).map(|entry| entry.place);

    self.leave_hand(owner, current);
    registry.transfer(item, None, self.tick);
    registry.teleport_to(item, place, TeleportCause::Drop);

    Ok(())
  }

  /// Takes the item of `slot` in hand, or puts it away if it is in hand already (`CInventory::ActiveWeapon`). Slot 0
  /// puts away any item. Returns the slot in hand afterwards.
  ///
  /// # Errors
  ///
  /// Refuses an owner without an inventory, an empty slot, and a slot whose item cannot be taken in hand
  /// (`slot_active_N`).
  pub fn activate(&mut self, registry: &ObjectRegistry, owner: ObjectId, slot: u8) -> Result<u8, InventoryRefusal> {
    self.require_inventory(registry, owner)?;

    if slot == 0 || self.get().get_active_slot(owner) == slot {
      self.stores.active.remove(owner);

      return Ok(0);
    }

    let is_active: bool = self.config.get_slot(slot).is_some_and(|it| it.is_active);

    if !is_active || self.get().get_slot_item(registry, owner, slot).is_none() {
      return Err(InventoryRefusal::CannotActivate);
    }

    self.set_active(owner, slot);

    Ok(slot)
  }

  /// Drops `item` at the place of [`Self::find_drop_place`] by the owner's command. `is_from_hand` marks a command that
  /// names only the hand.
  ///
  /// The `inventory.drop` guard gets the decision of the game's rule once, and its own result replaces it.
  fn drop_ahead(
    &mut self,
    scene: InventorySceneMut<'_>,
    owner: ObjectId,
    item: ObjectId,
    is_from_hand: bool,
  ) -> Result<(), InventoryRefusal> {
    if scene.registry.get_parent(item) != Some(owner) {
      return Err(InventoryRefusal::NotHeld);
    }

    let place: ObjectPlace = Self::find_drop_place(scene.get(), owner)?;
    let refusal: Option<InventoryRefusal> = self.find_drop_refusal(scene.registry, owner, item, is_from_hand);
    let drop: InventoryDrop = InventoryDrop {
      owner,
      item,
      is_allowed: refusal.is_none(),
    };

    if !(scene.hooks.before_drop.get())(scene.registry, drop) {
      return Err(refusal.unwrap_or(InventoryRefusal::DropRefused));
    }

    self.drop_item(scene.registry, owner, item, place)
  }

  /// Returns the reason why the game's rule refuses a drop by command, or `None` for an allowed one
  /// (`CActor::g_PerformDrop`, the actor menu). It refuses quest items, and the item in hand from a persistent slot.
  fn find_drop_refusal(
    &self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    item: ObjectId,
    is_from_hand: bool,
  ) -> Option<InventoryRefusal> {
    let read: Inventory<'_> = self.get();

    if read.is_kept(registry, item) {
      return Some(InventoryRefusal::QuestItem);
    }

    let is_persistent: bool = self
      .config
      .get_slot(read.get_active_slot(owner))
      .is_some_and(|slot| slot.is_persistent);

    (is_from_hand && is_persistent).then_some(InventoryRefusal::SlotPersistent)
  }

  /// Returns the place where an item dropped by `owner` lands.
  ///
  /// It is the first solid face below a point [`Self::DROP_AHEAD`] ahead of the eye, measured level. An owner without
  /// an eye or facing a wall drops at its feet, so the item never lands behind the wall. Without ground below, the item
  /// stays at the height of the feet.
  ///
  /// The item takes the owner's level and graph vertex.
  fn find_drop_place(scene: InventoryScene<'_>, owner: ObjectId) -> Result<ObjectPlace, InventoryRefusal> {
    let InventoryScene { registry, world, .. } = scene;
    let standing: ObjectPlace = registry.get_place(owner).ok_or(InventoryRefusal::NoOwner)?;
    let hand: Vec3 = match world.get_eye(owner) {
      Some((eye, forward)) => {
        let over: Vec3 = standing.position.with_y(eye.y);
        let ahead: Vec3 = over + forward.with_y(0.0).normalize_or_zero() * Self::DROP_AHEAD;

        if world.is_way_clear(over, ahead) { ahead } else { over }
      }
      None => standing.position + Vec3::Y * Self::DROP_HEIGHT,
    };

    Ok(ObjectPlace {
      position: world
        .find_ground(hand)
        .unwrap_or_else(|| hand.with_y(standing.position.y)),
      ..standing
    })
  }

  /// Places a newly held `item` in its slot, else on the belt, else in the ruck. An item that goes to the ruck first
  /// skips the slot and the belt. An owner that wields what it takes has a slotted item in an empty hand.
  pub(crate) fn place(
    &mut self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    inventory: &CreatureInventoryDefinition,
    item: ObjectId,
  ) -> ItemPlace {
    let read: Inventory<'_> = self.get();
    let place: ItemPlace = match read.find_definition(registry, item) {
      Some(definition) if !definition.is_ruck_default => match definition.slot {
        Some(slot) if read.can_put_in_slot(registry, owner, inventory, slot) => ItemPlace::Slot(slot),
        _ if read.can_put_in_belt(registry, owner, inventory, definition) => ItemPlace::Belt,
        _ => ItemPlace::Ruck,
      },
      _ => ItemPlace::Ruck,
    };

    self.set_place(item, place);

    if let ItemPlace::Slot(slot) = place {
      if inventory.is_auto_wield {
        self.take_in_hand(owner, slot);
      }

      self.ruck_forbidden(registry, owner, slot);
    }

    place
  }

  /// Moves the helmet and backpack to the ruck when `owner` puts on an outfit without room for them
  /// (`CCustomOutfit::OnMoveToSlot`).
  fn ruck_forbidden(&mut self, registry: &ObjectRegistry, owner: ObjectId, slot: u8) {
    if slot != InventoryConfig::OUTFIT_SLOT {
      return;
    }

    let Some(gear): Option<ItemGear> = self
      .get()
      .find_worn(registry, owner, InventoryConfig::OUTFIT_SLOT)
      .map(|outfit| outfit.gear)
    else {
      return;
    };
    let forbidden: [(u8, bool); 2] = [
      (InventoryConfig::HELMET_SLOT, gear.is_helmet_allowed),
      (InventoryConfig::BACKPACK_SLOT, gear.is_backpack_allowed),
    ];

    for (slot, is_allowed) in forbidden {
      if !is_allowed && let Some(item) = self.get().get_slot_item(registry, owner, slot) {
        self.leave_hand(owner, Some(ItemPlace::Slot(slot)));
        self.set_place(item, ItemPlace::Ruck);
      }
    }
  }

  pub(crate) fn set_place(&mut self, item: ObjectId, place: ItemPlace) {
    self.stores.placements += 1;

    let entry: ItemEntry = ItemEntry {
      place,
      order: self.stores.placements,
    };

    self.stores.places.insert(item, entry, self.tick);
  }

  fn set_active(&mut self, owner: ObjectId, slot: u8) {
    self.stores.active.insert(owner, slot, self.tick);
  }

  /// Takes the item of `slot` into an empty hand, where the slot allows it. The PDA is never taken.
  fn take_in_hand(&mut self, owner: ObjectId, slot: u8) {
    let is_active: bool = self.config.get_slot(slot).is_some_and(|it| it.is_active);

    if is_active && slot != InventoryConfig::PDA_SLOT && !self.stores.active.contains(owner) {
      self.set_active(owner, slot);
    }
  }

  /// Empties the hand of `owner` when the item leaving `place` was in it.
  pub(crate) fn leave_hand(&mut self, owner: ObjectId, place: Option<ItemPlace>) {
    if let Some(ItemPlace::Slot(slot)) = place
      && self.get().get_active_slot(owner) == slot
    {
      self.stores.active.remove(owner);
    }
  }
}
