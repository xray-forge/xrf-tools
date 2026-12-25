use xrf_game_objects::{ObjectAmmo, ObjectId, ObjectLifecycle, ObjectPlace, ObjectRegistry, TeleportCause};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::hooks::inventory_drop::InventoryDrop;
use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_command::InventoryCommand;
use crate::inventory::inventory_config::InventoryConfig;
use crate::inventory::inventory_owner::InventoryOwner;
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

/// A change of every owner's inventory at `tick`, X-Ray's `CInventory` rules writing the world's `InventoryStores`
/// with the tree's configs: taking, giving, moving, dropping and activating items, and placing what owners brought
/// online hold. Reads go through [`Self::get`].
#[derive(Debug)]
pub struct InventoryMut<'a> {
  pub config: &'a InventoryConfig,
  pub items: &'a ItemDefinitions,
  pub stores: &'a mut InventoryStores,
  pub tick: u64,
}

impl<'a> InventoryMut<'a> {
  /// How far an owner's eye reaches an item it takes, in metres: the engine's pickup ray range and its call-of-duty
  /// pickup's distance (`Actor.cpp`, `Actor_Feel.cpp`).
  pub const PICKUP_REACH: f32 = 2.0;

  /// How far ahead of an owner's eye it lets a dropped item go, in metres, to lie under there while items have no
  /// bodies to throw (owner's call).
  pub const DROP_AHEAD: f32 = 0.5;

  /// Metres over its feet an owner without an eye lets an item go, clear of a floor the feet stand a little under.
  const DROP_HEIGHT: f32 = 1.0;

  /// A read of the inventory as it stands.
  pub fn get(&self) -> Inventory<'_> {
    Inventory {
      config: self.config,
      items: self.items,
      stores: self.stores,
    }
  }

  /// The same change, lent on for a shorter while.
  pub fn reborrow(&mut self) -> InventoryMut<'_> {
    InventoryMut {
      config: self.config,
      items: self.items,
      stores: self.stores,
      tick: self.tick,
    }
  }

  /// Applies `owner`'s inventory `command` to the rows and `scene`'s registry: an owner with an eye in its world takes
  /// only within its reach, and searches a box or a body only within `Inventory::SEARCH_REACH` its hooks let; a dropped
  /// item lands on the ground ahead of the eye, or at an owner's feet without one. Returns the use a `Use` or
  /// `UseQuick` found usable now, which the game makes at its next tick, as the item's effects are its own; `None` for
  /// other commands.
  ///
  /// # Errors
  ///
  /// Refuses an id naming no object, an item out of reach, and what the command's own rule refuses.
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

        // Out of another holder, which the owner must be able to search.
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
      // The item's effects are the game's, so a use is only checked here and made by `use_item` at the next tick.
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

  /// `owner` takes `item` from the world, `CInventory::Take` after `CanTakeItem`: the registry hands it to the owner,
  /// online or offline with it, and an online one is placed by the item's rules, the actor taking a slotted item in
  /// hand when none is. Answers where it stands; `None` for an offline owner, whose items stand nowhere until it
  /// comes online.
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
  ) -> Result<Option<ItemPlace>, InventoryRefusal> {
    let read: Inventory<'_> = self.get();
    let kind: InventoryOwner = Inventory::find_owner(registry, owner).ok_or(InventoryRefusal::NoOwner)?;

    // An object of no item section is refused before who holds it is asked.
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
        .then(|| self.place(registry, owner, kind, item)),
    )
  }

  /// Makes a new item of `section` in `owner`'s hands, as `alife():create` with a parent spawns one: made where its
  /// owner stands and filled as every made item is ([`ItemDefinitions::fill_made`]), held, and with an online owner
  /// online and placed by `Take`'s rules; an offline owner's item stands nowhere until its owner comes online. Answers
  /// the new item.
  ///
  /// # Errors
  ///
  /// Refuses a section that makes no inventory item, an owner that keeps no inventory, and a registry out of ids.
  pub fn give(
    &mut self,
    registry: &mut ObjectRegistry,
    owner: ObjectId,
    section: &str,
  ) -> Result<ObjectId, InventoryRefusal> {
    let kind: InventoryOwner = Inventory::find_owner(registry, owner).ok_or(InventoryRefusal::NoOwner)?;
    let class: &ClsId = self.items.get_class(section).ok_or(InventoryRefusal::NoItem)?;
    let place: ObjectPlace = registry.get_place(owner).ok_or(InventoryRefusal::NoOwner)?;
    let item: ObjectId = registry
      .create_in_play(section, class, place)
      .ok_or(InventoryRefusal::NoItem)?;

    self.items.fill_made(registry, item);
    registry.transfer(item, Some(owner), self.tick);

    if registry.is_online(item) {
      self.place(registry, owner, kind, item);
    }

    Ok(item)
  }

  /// Makes `rounds` rounds of ammo `section` in `owner`'s hands as [`Self::give`] makes items, boxed as
  /// `spawnAmmoForObject` boxes them: full boxes of the section's `box_size`, then one holding the rest. Answers the
  /// boxes made, none for no rounds.
  ///
  /// # Errors
  ///
  /// Refuses as [`Self::give`] does, and a section boxing no rounds.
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

  /// Places every item `owner` holds that stands nowhere yet, in the order the registry gives them, as an owner coming
  /// online takes its children; the actor takes the first slotted one in hand. Answers how many it placed.
  pub fn place_held(&mut self, registry: &ObjectRegistry, owner: ObjectId) -> usize {
    let Some(kind): Option<InventoryOwner> = Inventory::find_owner(registry, owner) else {
      return 0;
    };
    let read: Inventory<'_> = self.get();
    let unplaced: Vec<ObjectId> = read
      .get_held_items(registry, owner)
      .filter(|item| !read.stores.places.contains(*item))
      .collect();

    for item in &unplaced {
      self.place(registry, owner, kind, *item);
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
  /// only to its own slot. A slotted item reaching an empty hand is taken in hand; one leaving the hand leaves it
  /// empty.
  ///
  /// # Errors
  ///
  /// Refuses an item `owner` does not hold, one already there, and a slot or belt that does not take it.
  pub fn move_to(
    &mut self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    item: ObjectId,
    place: ItemPlace,
  ) -> Result<(), InventoryRefusal> {
    let kind: InventoryOwner = Inventory::find_owner(registry, owner).ok_or(InventoryRefusal::NoOwner)?;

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
      ItemPlace::Slot(slot) if definition.slot != Some(slot) || !read.can_put_in_slot(registry, owner, kind, slot) => {
        return Err(InventoryRefusal::SlotRefused);
      }
      ItemPlace::Belt if !read.can_put_in_belt(registry, owner, kind, definition) => {
        return Err(InventoryRefusal::BeltRefused);
      }
      _ => {}
    }

    self.leave_hand(owner, current);
    self.set_place(item, place);

    if let ItemPlace::Slot(slot) = place {
      self.take_in_hand(owner, slot);
      self.ruck_forbidden(registry, owner, kind, slot);
    }

    Ok(())
  }

  /// `owner` drops `item` where `place` stands it, `CInventory::DropItem`: it leaves its place and the hand, and the
  /// registry lets it go there.
  ///
  /// # Errors
  ///
  /// Refuses an item `owner` does not hold. What an owner's own command may not drop is the command's to refuse
  /// ([`Self::apply`]), and no guard is asked.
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

  /// `owner` takes `slot`'s item in hand, or puts it away when it is in hand already, as `CInventory::ActiveWeapon`
  /// toggles it; slot 0 puts away whatever is. Answers the slot in hand after.
  ///
  /// # Errors
  ///
  /// Refuses an empty slot and one whose item cannot be taken in hand (`slot_active_N`).
  pub fn activate(&mut self, registry: &ObjectRegistry, owner: ObjectId, slot: u8) -> Result<u8, InventoryRefusal> {
    Inventory::find_owner(registry, owner).ok_or(InventoryRefusal::NoOwner)?;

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

  /// `owner` drops `item` where its drops land ([`Self::find_drop_place`]), as its own command asks, `is_from_hand`
  /// where the command names only the hand: the scene's `inventory.drop` guard is told the rule's answer once and its
  /// own stands.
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

  /// Why the game's rule keeps `owner`'s command from dropping `item`, as `CActor::g_PerformDrop` and the actor menu
  /// refuse it: a quest item, or from the hand one in a persistent slot; `None` for one it lets go.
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

  /// Where an item `owner` drops lands: on the first solid face under the point [`Self::DROP_AHEAD`] ahead of its eye
  /// along the level's plane, or at its feet without an eye or against a wall, which would else put the item past it.
  /// The item keeps its owner's level and graph vertex, and its node too where the map does not cover the face; over
  /// nothing it stays at the height of the feet.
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

    Ok(match world.find_ground(hand) {
      Some(ground) => ObjectPlace {
        position: ground.position,
        level_vertex: ground.level_vertex.or(standing.level_vertex),
        ..standing
      },
      None => ObjectPlace {
        position: hand.with_y(standing.position.y),
        ..standing
      },
    })
  }

  /// Places a newly held `item` by `Take`'s rules for a place not given: its slot where free and allowed, unless it
  /// goes to the ruck first, else the belt, else the ruck. The actor takes a slotted item in hand when none is.
  pub(crate) fn place(
    &mut self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    kind: InventoryOwner,
    item: ObjectId,
  ) -> ItemPlace {
    let read: Inventory<'_> = self.get();
    let place: ItemPlace = match read.find_definition(registry, item) {
      Some(definition) if !definition.is_ruck_default => match definition.slot {
        Some(slot) if read.can_put_in_slot(registry, owner, kind, slot) => ItemPlace::Slot(slot),
        _ if read.can_put_in_belt(registry, owner, kind, definition) => ItemPlace::Belt,
        _ => ItemPlace::Ruck,
      },
      _ => ItemPlace::Ruck,
    };

    self.set_place(item, place);

    if let (ItemPlace::Slot(slot), InventoryOwner::Actor) = (place, kind) {
      self.take_in_hand(owner, slot);
      self.ruck_forbidden(registry, owner, kind, slot);
    }

    place
  }

  /// `CCustomOutfit::OnMoveToSlot`: an outfit the actor puts on in `slot` moves to the ruck the helmet and backpack it
  /// leaves no room for.
  fn ruck_forbidden(&mut self, registry: &ObjectRegistry, owner: ObjectId, kind: InventoryOwner, slot: u8) {
    if kind != InventoryOwner::Actor || slot != InventoryConfig::OUTFIT_SLOT {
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

  /// Takes `slot`'s item in hand when the hand is empty and the slot's item may be, as `Slot` activates: never the PDA.
  fn take_in_hand(&mut self, owner: ObjectId, slot: u8) {
    let is_active: bool = self.config.get_slot(slot).is_some_and(|it| it.is_active);

    if is_active && slot != InventoryConfig::PDA_SLOT && !self.stores.active.contains(owner) {
      self.set_active(owner, slot);
    }
  }

  /// Empties `owner`'s hand when an item leaves the slot in it from `place`.
  pub(crate) fn leave_hand(&mut self, owner: ObjectId, place: Option<ItemPlace>) {
    if let Some(ItemPlace::Slot(slot)) = place
      && self.get().get_active_slot(owner) == slot
    {
      self.stores.active.remove(owner);
    }
  }
}
