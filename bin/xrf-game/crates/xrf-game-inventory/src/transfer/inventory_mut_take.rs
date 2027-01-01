use xrf_game_objects::{EntityName, ObjectAmmo, ObjectId, ObjectPlace, ObjectRegistry};
use xrf_math::glam::Vec3;

use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_error::InventoryError;
use crate::inventory::inventory_mut::InventoryMut;
use crate::place::item_place::ItemPlace;
use crate::scene::inventory_scene_mut::InventorySceneMut;
use crate::search::holder_search::HolderSearch;

impl InventoryMut<'_> {
  /// Greatest distance from an owner's eye to an item it takes, in metres. X-Ray uses it for the pickup ray and the
  /// call-of-duty pickup (`Actor.cpp`, `Actor_Feel.cpp`).
  pub const PICKUP_REACH: f32 = 2.0;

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
  ) -> Result<Option<ItemPlace>, InventoryError> {
    let read: Inventory<'_> = self.get();

    // An object that is no item is refused before its holder is checked.
    read.require_inventory(registry, owner)?;
    read.require_definition(registry, item)?;

    match registry.get_parent(item) {
      Some(holder) if holder == owner && read.get_place(item).is_some() => Err(InventoryError::AlreadyThere),
      Some(_) if !registry.is_carrying(owner, item) => Err(InventoryError::HeldElsewhere),
      _ => self.receive(registry, owner, item),
    }
  }

  /// Takes `item` by the command of `owner`: off the ground within [`Self::PICKUP_REACH`] of an owner with an eye, or
  /// out of the holder that has it, which the owner must be able to search.
  ///
  /// # Errors
  ///
  /// Refuses an object that is gone, an item out of reach, and what [`Self::take`] and [`Self::take_from`] refuse.
  pub(crate) fn take_within_reach(
    &mut self,
    scene: InventorySceneMut<'_>,
    owner: ObjectId,
    item: ObjectId,
  ) -> Result<Option<ItemPlace>, InventoryError> {
    // What the owner carries is within its reach, whatever place the item was last recorded at.
    if scene.registry.is_carrying(owner, item) {
      return self.take(scene.registry, owner, item);
    }

    if let Some(holder) = scene.registry.get_parent(item) {
      return self.take_from(scene, HolderSearch { owner, holder }, item);
    }

    let position: Vec3 = scene
      .registry
      .get_records()
      .get(item)
      .ok_or(InventoryError::NoObject)?
      .position;

    if scene
      .world
      .get_eye(owner)
      .is_some_and(|(eye, _)| position.distance(eye) > Self::PICKUP_REACH)
    {
      return Err(InventoryError::OutOfReach);
    }

    self.take(scene.registry, owner, item)
  }

  /// Moves `item` from wherever it is to `owner`, which nothing but [`Inventory::check_take`] keeps from it, and
  /// returns its place as [`Self::take`] does.
  ///
  /// # Errors
  ///
  /// Refuses what [`Inventory::check_take`] refuses, and an item that the registry cannot give to `owner`.
  pub(crate) fn receive(
    &mut self,
    registry: &mut ObjectRegistry,
    owner: ObjectId,
    item: ObjectId,
  ) -> Result<Option<ItemPlace>, InventoryError> {
    self.get().check_take(registry, owner, item)?;
    self.leave_place(registry, item);

    // Both are there, so only an item that holds its new owner is refused.
    if !registry.transfer(item, Some(owner), self.tick) {
      return Err(InventoryError::InsideItself);
    }

    Ok(registry.is_online(item).then(|| self.place(registry, owner, item)))
  }

  /// Creates a new item of `entity` in the hands of `owner` and returns it, as `alife():create` with a parent does.
  ///
  /// [`ItemDefinitions::fill_made`](crate::ItemDefinitions::fill_made) fills its rows. The item of an online owner is
  /// online and placed as by [`Self::take`], and that of an offline owner is placed when the owner comes online.
  ///
  /// # Errors
  ///
  /// Refuses an entity that makes no inventory item, an owner without an inventory, and a registry out of ids.
  pub fn give(
    &mut self,
    registry: &mut ObjectRegistry,
    owner: ObjectId,
    entity: &EntityName,
  ) -> Result<ObjectId, InventoryError> {
    self.get().require_inventory(registry, owner)?;

    if self.items.get(entity).is_none() {
      return Err(InventoryError::NoItem);
    }

    let place: ObjectPlace = registry.get_place(owner).ok_or(InventoryError::NoOwner)?;
    let item: ObjectId = registry.create_in_play(entity, place).ok_or(InventoryError::NoFreeId)?;

    self.items.fill_made(registry, item);
    registry.transfer(item, Some(owner), self.tick);

    if registry.is_online(item) {
      self.place(registry, owner, item);
    }

    Ok(item)
  }

  /// Creates `rounds` rounds of ammo `entity` in the hands of `owner` and returns the boxes, as X-Ray's
  /// `spawnAmmoForObject`. The boxes hold `box_size` rounds each, and the last one the rest.
  ///
  /// # Errors
  ///
  /// Refuses as [`Self::give`] does, and an item without a box size.
  pub fn give_rounds(
    &mut self,
    registry: &mut ObjectRegistry,
    owner: ObjectId,
    entity: &EntityName,
    rounds: u16,
  ) -> Result<Vec<ObjectId>, InventoryError> {
    let box_size: u16 = self
      .items
      .get(entity)
      .ok_or(InventoryError::NoItem)?
      .box_size
      .filter(|size| *size > 0)
      .ok_or(InventoryError::NoBoxSize)?;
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
}
