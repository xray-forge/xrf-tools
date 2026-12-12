use xrf_game_objects::ObjectId;

use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_mut::InventoryMut;
use crate::inventory::inventory_owner::InventoryOwner;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::item::item_config::ItemConfig;
use crate::item::item_place::ItemPlace;
use crate::scene::inventory_scene_mut::InventorySceneMut;
use crate::search::holder_search::HolderSearch;
use crate::search::searched_holder::SearchedHolder;

impl InventoryMut<'_> {
  /// `search`'s owner takes `item` from the holder it searches, as the actor menu moves an item out of a box or a
  /// body (`move_item_from_to` with `GE_OWNERSHIP_REJECT`, then `GE_OWNERSHIP_TAKE`): the item leaves the holder's
  /// place and hand, follows the owner online or offline, and an online one is placed by `Take`'s rules. Answers
  /// where it stands; `None` for an offline owner, whose items stand nowhere until it comes online.
  ///
  /// # Errors
  ///
  /// Refuses what `Inventory::check_search_move` refuses, an item the holder does not hold, and what a take refuses.
  pub fn take_from(
    &mut self,
    scene: InventorySceneMut<'_>,
    search: HolderSearch,
    item: ObjectId,
  ) -> Result<Option<ItemPlace>, InventoryRefusal> {
    let HolderSearch { owner, holder } = search;

    Inventory::check_search_move(scene.get(), search)?;

    if scene.registry.get_parent(item) != Some(holder) {
      return Err(InventoryRefusal::NotHeld);
    }

    let kind: InventoryOwner = self.get().check_take(scene.registry, owner, item)?;
    let left: Option<ItemPlace> = self.stores.places.remove(item).map(|entry| entry.place);

    self.leave_hand(holder, left);
    scene.registry.transfer(item, Some(owner), self.tick);

    Ok(
      scene
        .registry
        .is_online(item)
        .then(|| self.place(scene.registry, (owner, kind), item)),
    )
  }

  /// `search`'s owner puts `item` it holds into the holder it searches, as the actor menu moves one into a box or a
  /// body (`ToDeadBodyBag`): the item leaves the owner's place and hand and follows the holder online or offline;
  /// an online body keeps it in its ruck, a box in no place.
  ///
  /// # Errors
  ///
  /// Refuses what `Inventory::check_search_move` refuses, an item the owner does not hold or of no item section, a quest
  /// item, and a box that takes nothing in.
  pub fn put_into(
    &mut self,
    scene: InventorySceneMut<'_>,
    search: HolderSearch,
    item: ObjectId,
  ) -> Result<(), InventoryRefusal> {
    let HolderSearch { owner, holder } = search;
    let found: SearchedHolder = Inventory::check_search_move(scene.get(), search)?;

    if scene.registry.get_parent(item) != Some(owner) {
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

    self.leave_hand(owner, left);
    scene.registry.transfer(item, Some(holder), self.tick);

    if scene.registry.is_online(item) && found == SearchedHolder::Body {
      self.set_place(item, ItemPlace::Ruck);
    }

    Ok(())
  }
}
