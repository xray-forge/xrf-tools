use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::inventory::inventory_command::InventoryCommand;
use crate::inventory::inventory_mut::InventoryMut;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::place::item_place::ItemPlace;
use crate::quick::quick_slot_change::QuickSlotChange;
use crate::scene::inventory_scene_mut::InventorySceneMut;
use crate::search::holder_search::HolderSearch;
use crate::slot::slot_id::SlotId;
use crate::usage::item_use_request::ItemUseRequest;

impl InventoryMut<'_> {
  /// Applies `command` of `owner` to the rows and the registry of `scene`. For a `Use` or `UseQuick` that is possible
  /// now, it returns the use, which the game makes at its next tick.
  ///
  /// An owner with an eye takes items only within [`Self::PICKUP_REACH`], and searches only within
  /// [`Inventory::SEARCH_REACH`](crate::Inventory::SEARCH_REACH) and where the hooks allow. A dropped item leaves the
  /// hand ahead of the eye, or over the feet of an owner without one, and lies where it falls to.
  ///
  /// # Errors
  ///
  /// Refuses an id that names no object, an item out of reach, and everything the command's own rule refuses.
  pub fn apply(
    &mut self,
    owner: ObjectId,
    command: InventoryCommand,
    scene: InventorySceneMut<'_>,
  ) -> Result<Option<ItemUseRequest>, InventoryRefusal> {
    match command {
      InventoryCommand::Take { item } => {
        self.take_within_reach(scene, owner, Self::parse_id(item)?)?;
      }
      InventoryCommand::TakeAll { holder } => {
        let holder: ObjectId = Self::parse_id(holder)?;

        self.take_all_from(scene, HolderSearch { owner, holder })?;
      }
      InventoryCommand::Put { holder, item } => {
        let holder: ObjectId = Self::parse_id(holder)?;

        self.put_into(scene, HolderSearch { owner, holder }, Self::parse_id(item)?)?;
      }
      InventoryCommand::Move { item, slot } => {
        let place: ItemPlace = match slot {
          Some(name) => ItemPlace::Slot(self.find_slot(&name)?),
          None => ItemPlace::Pack,
        };

        self.move_to(scene.registry, owner, Self::parse_id(item)?, place)?;
      }
      InventoryCommand::Drop { item } => self.drop_ahead(scene, owner, Self::parse_id(item)?, false)?,
      InventoryCommand::DropActive => {
        let item: ObjectId = self
          .get()
          .get_active_item(scene.registry, owner)
          .ok_or(InventoryRefusal::HandEmpty)?;

        self.drop_ahead(scene, owner, item, true)?;
      }
      InventoryCommand::Activate { slots } => {
        let slots: Vec<SlotId> = slots
          .iter()
          .map(|name| self.find_slot(name))
          .collect::<Result<Vec<SlotId>, InventoryRefusal>>()?;

        self.activate(scene.registry, owner, &slots)?;
      }
      InventoryCommand::Use { item } => {
        return self.request_use(scene.registry, owner, Self::parse_id(item)?).map(Some);
      }
      InventoryCommand::SetQuick { slot, entity } => {
        self.set_quick(scene.registry, owner, QuickSlotChange { slot, entity })?;
      }
      InventoryCommand::UseQuick { slot } => {
        let item: ObjectId = self.get().find_quick_item(scene.registry, owner, slot)?;

        return self.request_use(scene.registry, owner, item).map(Some);
      }
    }

    Ok(None)
  }

  /// Returns the use of `item` by `owner`, which is only checked here. The game applies the item's effects, so
  /// [`Self::use_item`] makes the use at the next tick.
  fn request_use(
    &self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    item: ObjectId,
  ) -> Result<ItemUseRequest, InventoryRefusal> {
    self.get().check_use(registry, owner, item)?;

    Ok(ItemUseRequest { owner, item })
  }

  /// Returns the id that a command gives as `raw`, or refuses a number that is none. The object may be gone.
  fn parse_id(raw: u64) -> Result<ObjectId, InventoryRefusal> {
    ObjectId::of_raw(raw).ok_or(InventoryRefusal::NoItem)
  }

  /// Returns the slot `name`, or refuses a name that no definition declares.
  fn find_slot(&self, name: &str) -> Result<SlotId, InventoryRefusal> {
    self.config.slots.find(name).ok_or(InventoryRefusal::NoSlot)
  }
}
