use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_mut::InventoryMut;
use crate::inventory::inventory_owner::InventoryOwner;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::item::item_config::ItemConfig;
use crate::item::item_place::ItemPlace;
use crate::loot::loot_holder::LootHolder;
use crate::loot::loot_search::LootSearch;
use crate::scene::inventory_scene_mut::InventorySceneMut;

impl InventoryMut<'_> {
  /// `search`'s looter takes `item` from the holder it searches, as the actor menu moves an item out of a box or a
  /// body (`move_item_from_to` with `GE_OWNERSHIP_REJECT`, then `GE_OWNERSHIP_TAKE`): the item leaves the holder's
  /// place and hand, follows the looter online or offline, and an online one is placed by `Take`'s rules. Answers
  /// where it stands; `None` for an offline looter, whose items stand nowhere until it comes online.
  ///
  /// # Errors
  ///
  /// Refuses what `Inventory::check_loot` refuses, an item the holder does not hold, and what a take refuses.
  pub fn take_from(
    &mut self,
    scene: InventorySceneMut<'_>,
    search: LootSearch,
    item: ObjectId,
  ) -> Result<Option<ItemPlace>, InventoryRefusal> {
    let LootSearch { looter, holder } = search;

    Inventory::check_loot(scene.get(), search)?;

    if scene.registry.get_parent(item) != Some(holder) {
      return Err(InventoryRefusal::NotHeld);
    }

    let kind: InventoryOwner = self.get().check_take(scene.registry, looter, item)?;
    let left: Option<ItemPlace> = self.stores.places.remove(item).map(|entry| entry.place);

    self.leave_hand(holder, left);
    scene.registry.set_parent(item, Some(looter));

    if !self.follow(scene.registry, looter, item) {
      return Ok(None);
    }

    Ok(Some(self.place(scene.registry, (looter, kind), item)))
  }

  /// `search`'s looter puts `item` it holds into the holder it searches, as the actor menu moves one into a box or a
  /// body (`ToDeadBodyBag`): the item leaves the looter's place and hand and follows the holder online or offline;
  /// an online body keeps it in its ruck, a box in no place.
  ///
  /// # Errors
  ///
  /// Refuses what `Inventory::check_loot` refuses, an item the looter does not hold or of no item section, a quest
  /// item, and a box that takes nothing in.
  pub fn put_into(
    &mut self,
    scene: InventorySceneMut<'_>,
    search: LootSearch,
    item: ObjectId,
  ) -> Result<(), InventoryRefusal> {
    let LootSearch { looter, holder } = search;
    let found: LootHolder = Inventory::check_loot(scene.get(), search)?;

    if scene.registry.get_parent(item) != Some(looter) {
      return Err(InventoryRefusal::NotHeld);
    }

    let config: &ItemConfig = self
      .get()
      .find_config(scene.registry, item)
      .ok_or(InventoryRefusal::NoItem)?;

    if config.is_quest || !found.can_take_in() {
      return Err(InventoryRefusal::CannotPut);
    }

    let left: Option<ItemPlace> = self.stores.places.remove(item).map(|entry| entry.place);

    self.leave_hand(looter, left);
    scene.registry.set_parent(item, Some(holder));

    if self.follow(scene.registry, holder, item) && found == LootHolder::Body {
      self.set_place(item, ItemPlace::Ruck);
    }

    Ok(())
  }

  /// Brings `item`, which `holder` now holds, online or takes it offline with its holder, as A-Life switches what
  /// an object holds with it. Returns whether it is online, so it may stand in a place.
  fn follow(&self, registry: &mut ObjectRegistry, holder: ObjectId, item: ObjectId) -> bool {
    if registry.is_online(holder) {
      registry.bring_online(holder, self.tick);

      true
    } else {
      registry.take_offline(item);

      false
    }
  }
}
