use std::sync::Arc;

use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::RandomStreams;
use xrf_random::RandomAddress;

use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_mut::InventoryMut;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::item::item_place::ItemPlace;
use crate::loadout::loadout_choice::LoadoutChoice;
use crate::supply::supply_list::SupplyList;
use crate::supply::supply_roll::SupplyRoll;

impl Inventory<'_> {
  /// Returns the items that `owner` would get of `choice`.
  ///
  /// # Errors
  ///
  /// Refuses an owner without an inventory, a loadout nothing declares, and one with a section that makes no item.
  pub fn check_loadout(
    self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    choice: &LoadoutChoice,
  ) -> Result<Arc<SupplyList>, InventoryRefusal> {
    self.require_inventory(registry, owner)?;

    let loadout: Arc<SupplyList> = self
      .config
      .loadouts
      .resolve(choice)
      .ok_or(InventoryRefusal::NoLoadout)?;

    if loadout
      .items
      .iter()
      .any(|item| self.items.get_class(&item.section).is_none())
    {
      return Err(InventoryRefusal::NoLoadoutItem);
    }

    Ok(loadout)
  }
}

impl InventoryMut<'_> {
  /// Random domain of the chances of a loadout given in play.
  const LOADOUT_DOMAIN: u64 = RandomAddress::domain("inventory.loadout");

  /// Gives `owner` the items of `choice` during a tick, by chances drawn from `random`, and returns how many it made.
  /// With `is_replacing`, everything else the owner holds goes first, but for quest items.
  ///
  /// # Errors
  ///
  /// Refuses as [`Inventory::check_loadout`] does, before anything changes.
  pub fn give_loadout(
    &mut self,
    registry: &mut ObjectRegistry,
    owner: ObjectId,
    choice: &LoadoutChoice,
    is_replacing: bool,
    random: &mut RandomStreams,
  ) -> Result<usize, InventoryRefusal> {
    let loadout: Arc<SupplyList> = self.get().check_loadout(registry, owner, choice)?;

    if is_replacing {
      self.release_held(registry, owner);
    }

    let mut roll: SupplyRoll<'_> = SupplyRoll {
      // No line of a loadout asks for a level.
      level: "",
      random: &mut random.next(Self::LOADOUT_DOMAIN, owner, self.tick),
    };

    Ok(self.supply(registry, owner, &loadout, &mut roll))
  }

  /// Releases every item of `owner` but quest items.
  fn release_held(&mut self, registry: &mut ObjectRegistry, owner: ObjectId) {
    let read: Inventory<'_> = self.get();
    let released: Vec<ObjectId> = read
      .get_held_items(registry, owner)
      .filter(|item| !read.is_kept(registry, *item))
      .collect();

    for item in released {
      let place: Option<ItemPlace> = self.stores.places.remove(item).map(|entry| entry.place);

      self.leave_hand(owner, place);
      registry.release(item);
    }
  }
}
