use xrf_game_objects::{EntityName, ObjectAmmo, ObjectId, ObjectLifecycle, ObjectPlace, ObjectRegistry, TeleportCause};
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
use crate::item::item_place::ItemPlace;
use crate::item::item_use_ask::ItemUseAsk;
use crate::quick::quick_slot_change::QuickSlotChange;
use crate::scene::inventory_scene::InventoryScene;
use crate::scene::inventory_scene_mut::InventorySceneMut;
use crate::search::holder_search::HolderSearch;
use crate::slot::slot_id::SlotId;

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

  /// Distance ahead of an owner's eye at which it lets go of an item, in metres.
  pub const DROP_AHEAD: f32 = 0.5;

  /// Depth below an owner's eye at which it lets go of an item, in metres: about the height of a hand.
  const DROP_BELOW_EYE: f32 = 0.35;

  /// Least height above its feet at which an owner lets go of an item, in metres, as when it crawls.
  const LEAST_DROP_HEIGHT: f32 = 0.2;

  /// Height above its feet from which an owner without an eye drops an item, in metres.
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

  /// Returns the definition for the entity of `item`, which stays readable while the rows change, or `None` for an
  /// object that is no item.
  fn find_definition(&self, registry: &ObjectRegistry, item: ObjectId) -> Option<&'a ItemDefinition> {
    self.items.get(&registry.get_records().get(item)?.entity)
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
  /// [`Inventory::SEARCH_REACH`] and where the hooks allow. A dropped item leaves the hand ahead of the eye, or over
  /// the feet of an owner without one, and lies where it falls to.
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

        // What the owner carries is within its reach, whatever place the item was last recorded at.
        if scene.registry.is_carrying(owner, item) {
          return self.take(scene.registry, owner, item).map(|_| None);
        }

        // The item is in another holder, which the owner must be able to search.
        if let Some(holder) = scene.registry.get_parent(item) {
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
      InventoryCommand::Move { item, slot } => {
        let place: ItemPlace = match slot {
          Some(name) => ItemPlace::Slot(self.find_slot(&name)?),
          None => ItemPlace::Pack,
        };

        self
          .move_to(scene.registry, owner, find_id(item)?, place)
          .map(|()| None)
      }
      InventoryCommand::Drop { item } => self.drop_ahead(scene, owner, find_id(item)?, false).map(|()| None),
      InventoryCommand::DropActive => {
        let item: ObjectId = self
          .get()
          .get_active_item(scene.registry, owner)
          .ok_or(InventoryRefusal::HandEmpty)?;

        self.drop_ahead(scene, owner, item, true).map(|()| None)
      }
      InventoryCommand::Activate { slots } => {
        let slots: Vec<SlotId> = slots
          .iter()
          .map(|name| self.find_slot(name))
          .collect::<Result<Vec<SlotId>, InventoryRefusal>>()?;

        self.activate(scene.registry, owner, &slots).map(|_| None)
      }
      // The game applies the item's effects, so the use is only checked here. `use_item` makes it at the next tick.
      InventoryCommand::Use { item } => {
        let item: ObjectId = find_id(item)?;

        self.get().check_use(scene.registry, owner, item).map(|_| ask(item))
      }
      InventoryCommand::SetQuick { slot, entity } => self
        .set_quick(scene.registry, owner, QuickSlotChange { slot, entity })
        .map(|()| None),
      InventoryCommand::UseQuick { slot } => {
        let item: ObjectId = self.get().find_quick_item(scene.registry, owner, slot)?;

        self.get().check_use(scene.registry, owner, item).map(|_| ask(item))
      }
    }
  }

  /// Gives `item` from the world, or from a bag that `owner` carries, to `owner` and returns its place
  /// (`CInventory::Take`, `CanTakeItem`).
  ///
  /// An online item is placed by its rules, and an owner that wields what it takes has a slotted item in an empty hand.
  /// The result is `None` for an offline owner, which places the item when it comes online.
  ///
  /// # Errors
  ///
  /// Refuses an item held by another or forbidden by its entity, an owner without an inventory, and an item too heavy
  /// for an owner limited by weight.
  pub fn take(
    &mut self,
    registry: &mut ObjectRegistry,
    owner: ObjectId,
    item: ObjectId,
  ) -> Result<Option<ItemPlace>, InventoryRefusal> {
    let read: Inventory<'_> = self.get();
    let inventory: &CreatureInventoryDefinition = self.require_inventory(registry, owner)?;

    // An object that is no item is refused before its holder is checked.
    read.find_definition(registry, item).ok_or(InventoryRefusal::NoItem)?;

    match registry.get_parent(item) {
      Some(holder) if holder == owner && self.stores.places.contains(item) => {
        return Err(InventoryRefusal::AlreadyThere);
      }
      Some(_) if !registry.is_carrying(owner, item) => return Err(InventoryRefusal::HeldElsewhere),
      _ => {}
    }

    read.check_take(registry, owner, item)?;

    self.leave_place(registry, item);

    if !registry.transfer(item, Some(owner), self.tick) {
      return Err(InventoryRefusal::NoItem);
    }

    Ok(
      registry
        .is_online(item)
        .then(|| self.place(registry, owner, inventory, item)),
    )
  }

  /// Creates a new item of `entity` in the hands of `owner` and returns it, as `alife():create` with a parent does.
  ///
  /// [`ItemDefinitions::fill_made`] fills its rows. The item of an online owner is online and placed as by
  /// [`Self::take`], and that of an offline owner is placed when the owner comes online.
  ///
  /// # Errors
  ///
  /// Refuses an entity that makes no inventory item, an owner without an inventory, and a registry out of ids.
  pub fn give(
    &mut self,
    registry: &mut ObjectRegistry,
    owner: ObjectId,
    entity: &EntityName,
  ) -> Result<ObjectId, InventoryRefusal> {
    let inventory: &CreatureInventoryDefinition = self.require_inventory(registry, owner)?;

    if self.items.get(entity).is_none() {
      return Err(InventoryRefusal::NoItem);
    }

    let place: ObjectPlace = registry.get_place(owner).ok_or(InventoryRefusal::NoOwner)?;
    let item: ObjectId = registry.create_in_play(entity, place).ok_or(InventoryRefusal::NoItem)?;

    self.items.fill_made(registry, item);
    registry.transfer(item, Some(owner), self.tick);

    if registry.is_online(item) {
      self.place(registry, owner, inventory, item);
    }

    Ok(item)
  }

  /// Creates `rounds` rounds of ammo `entity` in the hands of `owner` and returns the boxes, as X-Ray's
  /// `spawnAmmoForObject`. The boxes hold `box_size` rounds each, and the last one the rest.
  ///
  /// # Errors
  ///
  /// Refuses as [`Self::give`] does, and an entity without a box size.
  pub fn give_rounds(
    &mut self,
    registry: &mut ObjectRegistry,
    owner: ObjectId,
    entity: &EntityName,
    rounds: u16,
  ) -> Result<Vec<ObjectId>, InventoryRefusal> {
    let box_size: u16 = self
      .items
      .get(entity)
      .and_then(|definition| definition.box_size)
      .filter(|size| *size > 0)
      .ok_or(InventoryRefusal::NoItem)?;
    let mut boxes: Vec<ObjectId> = Vec::new();
    let mut left: u16 = rounds;

    while left > 0 {
      let held: u16 = left.min(box_size);
      let item: ObjectId = self.give(registry, owner, entity)?;

      registry.set_ammo(item, ObjectAmmo { rounds: held });
      boxes.push(item);
      left -= held;
    }

    Ok(boxes)
  }

  /// Places every item of `owner` that has no place yet, in the registry's order, and settles the owner. Returns how
  /// many items it placed. An owner that wields what it takes has the first slotted one in hand.
  pub fn place_held(&mut self, registry: &ObjectRegistry, owner: ObjectId) -> usize {
    self.fit_held(registry, owner).0
  }

  /// Places what `owner` holds without a place, then settles it once, so that nothing leaves a place granted by an item
  /// that is itself still to be placed. Returns how many items it placed, and how many went to the pack for want of
  /// one.
  fn fit_held(&mut self, registry: &ObjectRegistry, owner: ObjectId) -> (usize, usize) {
    let Ok(inventory) = self.require_inventory(registry, owner) else {
      return (0, 0);
    };
    let read: Inventory<'_> = self.get();
    let unplaced: Vec<ObjectId> = read
      .iter_held(registry, owner)
      .filter(|item| !read.stores.places.contains(*item))
      .collect();

    for item in &unplaced {
      self.put(registry, owner, inventory, *item);
    }

    (unplaced.len(), self.settle(registry, owner))
  }

  /// Settles every owner that an item left, by the changes of holders in `lifecycle`, and empties a hand whose slot the
  /// item left empty. What lies loose in an item takes the place that opened in it, as a load would put it. Whatever
  /// releases an item need not know that it was worn or in hand. Runs after [`InventoryStores::forget`].
  pub fn settle_released(&mut self, registry: &ObjectRegistry, lifecycle: &ObjectLifecycle) {
    let mut owners: Vec<ObjectId> = lifecycle
      .get_transfers()
      .iter()
      .filter_map(|transfer| transfer.from)
      .collect();

    // What a bag carries leaves who carried it along with it.
    owners.dedup();

    for owner in owners {
      let in_hand: Option<ItemPlace> = self.get().get_active_slot(owner).map(ItemPlace::Slot);

      self.leave_hand(registry, owner, in_hand);
      self.settle(registry, owner);

      // An offline one waits until it comes online.
      if registry.is_online(owner) {
        self.fit_inside(registry, owner);
      }
    }
  }

  /// Places the items of every owner that came online, and those in an item that did, in the order of `lifecycle`, and
  /// returns how many it placed.
  pub fn place_online(&mut self, registry: &ObjectRegistry, lifecycle: &ObjectLifecycle) -> usize {
    lifecycle
      .get_online()
      .iter()
      .map(|holder| self.place_held(registry, *holder) + self.fit_inside(registry, *holder).0)
      .sum()
  }

  /// Fits loaded rows to definitions that changed since, and returns a line for each kind of change. An online owner's
  /// items whose slot is gone are placed again, and what a slot has no place for any more goes to the pack. The same
  /// happens to an offline owner as it comes online. What an item has no place for stays in it, in none of its slots.
  pub fn reconcile(&mut self, registry: &ObjectRegistry) -> Vec<String> {
    let mut placed: usize = 0;
    let mut settled: usize = 0;
    let mut unfitted: usize = 0;

    for (holder, _) in registry.get_online().iter() {
      let owned: (usize, usize) = self.fit_held(registry, holder);
      let inside: (usize, usize) = self.fit_inside(registry, holder);

      placed += owned.0 + inside.0;
      settled += owned.1;
      unfitted += inside.1;
    }

    [
      (placed, "are placed again, as nothing declares the slots they were in"),
      (settled, "go to the pack, as their slots have no place for them"),
      (
        unfitted,
        "are loose in the item that holds them, as its slots have no place for them",
      ),
    ]
    .into_iter()
    .filter(|(count, _)| *count > 0)
    .map(|(count, change)| format!("{count} held items {change}"))
    .collect()
  }

  /// Fits what the item `holder` holds to its slots: takes out of them what they have no place for, and puts in what
  /// lies in none, unless the item has a container for it. Returns how many items it placed, and how many it took out
  /// for good. It does nothing to a creature.
  fn fit_inside(&mut self, registry: &ObjectRegistry, holder: ObjectId) -> (usize, usize) {
    let Some(definition) = self
      .find_definition(registry, holder)
      .filter(|_| !registry.get_children(holder).is_empty())
    else {
      return (0, 0);
    };
    let config: &InventoryConfig = self.config;
    let mut taken_out: Vec<ObjectId> = Vec::new();
    let mut placed: usize = 0;

    for (slot, _) in config.slots.iter() {
      for item in self.get().list_overfull(registry, holder, slot) {
        self.leave_place(registry, item);
        taken_out.push(item);
      }
    }

    if definition.container.is_some() {
      return (placed, taken_out.len());
    }

    for item in registry.get_children(holder) {
      if !self.stores.places.contains(*item)
        && let Ok(Some(place)) = self.get().find_place_inside(registry, holder, *item)
      {
        self.set_place(*item, place);
        self.settle_worn(registry, holder, [Some(place), None]);
        placed += 1;
        taken_out.retain(|taken| taken != item);
      }
    }

    (placed, taken_out.len())
  }

  /// Moves `item`, which `owner` carries, to `place` (`CInventory::Slot`, `Belt`, `Ruck`). One in a bag leaves the bag.
  ///
  /// An item fits the slots that take one of its equip types. In a full slot of one place it takes the place of the
  /// item there, which goes to the pack (`CUIActorMenu::ToSlot`). An item of a drawn slot is taken into an empty hand.
  /// The hand empties when its slot does.
  ///
  /// When what `owner` wears changes, the items it has no place for any more go to the pack.
  ///
  /// # Errors
  ///
  /// Refuses an item `owner` does not carry, one already at `place`, a slot that does not take it, one without places,
  /// and a full one of several.
  pub fn move_to(
    &mut self,
    registry: &mut ObjectRegistry,
    owner: ObjectId,
    item: ObjectId,
    place: ItemPlace,
  ) -> Result<(), InventoryRefusal> {
    if !registry.is_carrying(owner, item) {
      return Err(InventoryRefusal::NotHeld);
    }

    if registry.get_parent(item) == Some(owner) {
      return self.move_held(registry, owner, item, place);
    }

    // Nothing is refused from here on. An item worn in what it leaves may take the place it goes to with it, so what is
    // over then goes to the pack, the item too.
    let replaced: Option<ObjectId> = self.find_move_replaced(registry, owner, item, place)?;

    self.leave_place(registry, item);
    registry.transfer(item, Some(owner), self.tick);
    self.apply_move(registry, owner, item, None, place, replaced);
    self.settle(registry, owner);

    Ok(())
  }

  /// Moves `item`, which `owner` holds itself, as [`Self::move_to`] does.
  fn move_held(
    &mut self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    item: ObjectId,
    place: ItemPlace,
  ) -> Result<(), InventoryRefusal> {
    let current: Option<ItemPlace> = self.get().get_place(item);

    if current == Some(place) {
      return Err(InventoryRefusal::AlreadyThere);
    }

    let replaced: Option<ObjectId> = self.find_move_replaced(registry, owner, item, place)?;

    self.apply_move(registry, owner, item, current, place, replaced);
    self.settle_worn(registry, owner, [current, Some(place)]);

    Ok(())
  }

  /// Puts `item`, which `owner` holds itself, from `current` into `place`, and `replaced` into the pack. The hand
  /// empties or fills with their slots.
  fn apply_move(
    &mut self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    item: ObjectId,
    current: Option<ItemPlace>,
    place: ItemPlace,
    replaced: Option<ObjectId>,
  ) {
    if let Some(replaced) = replaced {
      self.set_place(replaced, ItemPlace::Pack);
    }

    self.set_place(item, place);
    self.leave_hand(registry, owner, current);

    if let ItemPlace::Slot(slot) = place {
      self.take_in_hand(owner, slot);
    }
  }

  /// Returns the item that `item` takes the place of when `owner` moves it to `place`, or `None` where none has to go.
  ///
  /// # Errors
  ///
  /// Refuses an owner without an inventory, an object that is no item, a slot that does not take it, and what
  /// [`Inventory::find_replaced`] refuses.
  fn find_move_replaced(
    &self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    item: ObjectId,
    place: ItemPlace,
  ) -> Result<Option<ObjectId>, InventoryRefusal> {
    self.require_inventory(registry, owner)?;

    let definition: &ItemDefinition = self.find_definition(registry, item).ok_or(InventoryRefusal::NoItem)?;
    let ItemPlace::Slot(slot) = place else {
      return Ok(None);
    };
    let is_taken: bool = self
      .config
      .slots
      .get(slot)
      .is_some_and(|slot| slot.is_taking(definition));

    if !is_taken {
      return Err(InventoryRefusal::SlotRefused);
    }

    self.get().find_replaced(registry, owner, slot, item)
  }

  /// Drops `item`, which `owner` carries, at `place`, out of its inventory place and the hand (`CInventory::DropItem`).
  /// No guard runs, and the rules for an owner's own command are those of [`Self::apply`].
  ///
  /// # Errors
  ///
  /// Refuses an item `owner` does not carry.
  pub fn drop_item(
    &mut self,
    registry: &mut ObjectRegistry,
    owner: ObjectId,
    item: ObjectId,
    place: ObjectPlace,
  ) -> Result<(), InventoryRefusal> {
    if !registry.is_carrying(owner, item) {
      return Err(InventoryRefusal::NotHeld);
    }

    self.leave_place(registry, item);
    registry.transfer(item, None, self.tick);
    registry.teleport_to(item, place, TeleportCause::Drop);

    Ok(())
  }

  /// Releases `item` alone, as when it is used up or taken away. What it holds goes to the pack of its holder, into the
  /// box or bag that held it, or to the ground where it lay.
  ///
  /// `ObjectRegistry::release` instead releases an object with everything it carries, as a body goes.
  pub fn release_item(&mut self, registry: &mut ObjectRegistry, item: ObjectId) {
    let holder: Option<ObjectId> = registry.get_parent(item);
    let place: Option<ObjectPlace> = registry.get_place(item);
    let contents: Vec<ObjectId> = registry.get_children(item).to_vec();

    self.leave_place(registry, item);

    for content in contents {
      self.leave_place(registry, content);
      registry.transfer(content, holder, self.tick);

      match (holder, place) {
        (Some(holder), _)
          if self.require_inventory(registry, holder).is_ok() && self.find_definition(registry, content).is_some() =>
        {
          self.set_place(content, ItemPlace::Pack);
        }
        (None, Some(place)) => {
          registry.teleport_to(content, place, TeleportCause::Drop);
        }
        _ => {}
      }
    }

    registry.release(item);
  }

  /// Releases `item` as [`Self::release_item`] does, once its owner used it up in hand. An owner whose hand is empty
  /// then takes in it what it held before, as after its last grenade.
  pub fn use_up(&mut self, registry: &mut ObjectRegistry, item: ObjectId) {
    let read: Inventory<'_> = self.get();
    let owner: Option<ObjectId> = registry
      .get_parent(item)
      .filter(|owner| registry.is_alive(*owner) && read.get_active_item(registry, *owner) == Some(item));

    self.release_item(registry, item);

    if let Some(owner) = owner
      && let Some(former) = self.stores.previous.get(owner).copied()
      && self.get().get_slot_item(registry, owner, former).is_some()
    {
      self.take_in_hand(owner, former);
    }
  }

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
    self.require_inventory(registry, owner)?;

    let read: Inventory<'_> = self.get();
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

  /// Returns the slot `name`.
  ///
  /// # Errors
  ///
  /// Refuses a name that no definition declares.
  fn find_slot(&self, name: &str) -> Result<SlotId, InventoryRefusal> {
    self.config.slots.find(name).ok_or(InventoryRefusal::NoSlot)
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
    if !scene.registry.is_carrying(owner, item) {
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
  /// (`CActor::g_PerformDrop`, the actor menu). It refuses quest items and what carries one, and the item in hand from
  /// a slot that keeps it.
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

    let is_kept_there: bool = read.find_active(owner).is_some_and(|slot| slot.is_kept_on_drop);

    (is_from_hand && is_kept_there).then_some(InventoryRefusal::KeptOnDrop)
  }

  /// Returns the place where `owner` lets go of an item, from which the item falls.
  ///
  /// It is a point [`Self::DROP_AHEAD`] ahead of the eye, measured level, at the height of the hand. An owner without
  /// an eye or facing a wall drops from right over its feet, so the item never starts behind the wall.
  ///
  /// The item takes the owner's level and graph vertex.
  fn find_drop_place(scene: InventoryScene<'_>, owner: ObjectId) -> Result<ObjectPlace, InventoryRefusal> {
    let InventoryScene { registry, world, .. } = scene;
    let standing: ObjectPlace = registry.get_place(owner).ok_or(InventoryRefusal::NoOwner)?;
    let position: Vec3 = match world.get_eye(owner) {
      Some((eye, forward)) => {
        let height: f32 = (eye.y - Self::DROP_BELOW_EYE).max(standing.position.y + Self::LEAST_DROP_HEIGHT);
        let over: Vec3 = standing.position.with_y(height);
        let ahead: Vec3 = over + forward.with_y(0.0).normalize_or_zero() * Self::DROP_AHEAD;

        if world.is_way_clear(over, ahead) { ahead } else { over }
      }
      None => standing.position + Vec3::Y * Self::DROP_HEIGHT,
    };

    Ok(ObjectPlace { position, ..standing })
  }

  /// Places a newly held `item` in the first slot that fills with it and has a place left, else in the pack, and
  /// returns where it is once `owner` is settled. An owner that wields what it takes has an item of a drawn slot in an
  /// empty hand.
  pub(crate) fn place(
    &mut self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    inventory: &CreatureInventoryDefinition,
    item: ObjectId,
  ) -> ItemPlace {
    let place: ItemPlace = self.put(registry, owner, inventory, item);

    self.settle_worn(registry, owner, [Some(place), None]);

    self.get().get_place(item).unwrap_or(place)
  }

  /// Puts a newly held `item` where [`Self::place`] says, and leaves `owner` to be settled.
  fn put(
    &mut self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    inventory: &CreatureInventoryDefinition,
    item: ObjectId,
  ) -> ItemPlace {
    let read: Inventory<'_> = self.get();
    let Some(slot) = read.find_free_slot(registry, owner, item) else {
      self.set_place(item, ItemPlace::Pack);

      return ItemPlace::Pack;
    };

    let place: ItemPlace = ItemPlace::Slot(slot);

    self.set_place(item, place);

    if inventory.is_auto_wield {
      self.take_in_hand(owner, slot);
    }

    place
  }

  /// Settles who carries `holder`, or `holder` itself, when an item was put in, or left, a place of `holder` among
  /// `changed` whose items are worn.
  pub(crate) fn settle_worn(&mut self, registry: &ObjectRegistry, holder: ObjectId, changed: [Option<ItemPlace>; 2]) {
    let is_worn = |place: ItemPlace| match place {
      ItemPlace::Slot(slot) => self
        .config
        .slots
        .get(slot)
        .is_some_and(|slot| slot.worn_share.is_some()),
      ItemPlace::Pack => false,
    };

    if changed.into_iter().flatten().any(is_worn) {
      self.settle(registry, registry.find_carrier(holder).unwrap_or(holder));
    }
  }

  /// Moves to the pack what `owner` has no place for in its slots, the newest first to go, and returns how many items
  /// it moved. What an owner wears grants places and closes slots, so an item that goes may cost others their place. It
  /// does nothing to what keeps no inventory, as a box or a bag.
  fn settle(&mut self, registry: &ObjectRegistry, owner: ObjectId) -> usize {
    if self.require_inventory(registry, owner).is_err() {
      return 0;
    }

    let config: &InventoryConfig = self.config;
    let mut moved: usize = 0;

    // Each round that repeats moved an item to the pack, where it stays, so the rounds end.
    loop {
      let before: usize = moved;

      for (slot, _) in config.slots.iter() {
        for item in self.get().list_overfull(registry, owner, slot) {
          self.set_place(item, ItemPlace::Pack);
          self.leave_hand(registry, owner, Some(ItemPlace::Slot(slot)));
          moved += 1;
        }
      }

      if moved == before {
        return moved;
      }
    }
  }

  /// Takes `item`, which its holder lets go of, out of its place and out of the hand. In a slot that is refilled, the
  /// next item takes its place among the slot's items, and so in hand. An item that nothing holds has no place.
  pub(crate) fn leave_place(&mut self, registry: &ObjectRegistry, item: ObjectId) {
    let Some(owner) = registry.get_parent(item) else {
      return;
    };
    let entry: Option<ItemEntry> = self.stores.places.remove(item);
    let left: Option<ItemPlace> = entry.map(|entry| entry.place);

    if let Some(entry) = entry
      && let ItemPlace::Slot(slot) = entry.place
      && let Some(next) = self.get().find_refill(registry, owner, slot, item)
    {
      self.stores.places.insert(next, entry, self.tick);
    }

    self.leave_hand(registry, owner, left);
    self.settle_worn(registry, owner, [left, None]);
  }

  pub(crate) fn set_place(&mut self, item: ObjectId, place: ItemPlace) {
    self.stores.placements += 1;

    let entry: ItemEntry = ItemEntry {
      place,
      order: self.stores.placements,
    };

    self.stores.places.insert(item, entry, self.tick);
  }

  /// Swaps the order in which two items of one slot were placed.
  fn swap_order(&mut self, first: ObjectId, second: ObjectId) {
    if let (Some(former), Some(latter)) = (
      self.stores.places.get(first).copied(),
      self.stores.places.get(second).copied(),
    ) {
      self.stores.places.insert(first, latter, self.tick);
      self.stores.places.insert(second, former, self.tick);
    }
  }

  fn set_active(&mut self, owner: ObjectId, slot: SlotId) {
    if let Some(former) = self.stores.active.insert(owner, slot, self.tick)
      && former != slot
    {
      self.stores.previous.insert(owner, former, self.tick);
    }
  }

  /// Takes the item of `slot` into an empty hand, where the slot allows it.
  fn take_in_hand(&mut self, owner: ObjectId, slot: SlotId) {
    if self.get().is_drawn(ItemPlace::Slot(slot)) && !self.stores.active.contains(owner) {
      self.set_active(owner, slot);
    }
  }

  /// Empties the hand of `owner` when it held the slot `place` and an item just left it empty. With more items in the
  /// slot, the next is in hand.
  fn leave_hand(&mut self, registry: &ObjectRegistry, owner: ObjectId, place: Option<ItemPlace>) {
    let Some(ItemPlace::Slot(slot)) = place else {
      return;
    };
    let read: Inventory<'_> = self.get();

    if read.get_active_slot(owner) == Some(slot) && read.get_slot_item(registry, owner, slot).is_none() {
      self.stores.active.remove(owner);
    }
  }
}
