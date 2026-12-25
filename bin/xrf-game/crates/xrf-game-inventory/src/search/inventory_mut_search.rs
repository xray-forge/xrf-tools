use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_mut::InventoryMut;
use crate::inventory::inventory_owner::InventoryOwner;
use crate::inventory::inventory_refusal::InventoryRefusal;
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
    Inventory::check_search_move(scene.get(), search)?;

    if scene.registry.get_parent(item) != Some(search.holder) {
      return Err(InventoryRefusal::NotHeld);
    }

    self.take_out(scene.registry, search, item)
  }

  /// `search`'s owner takes every item the holder it searches holds, in the registry's order, each as
  /// [`Self::take_from`] takes one: the search is checked and its guard asked once for them all, and an item the owner
  /// may not take stays while the next is tried. An empty holder leaves everything as it was.
  ///
  /// # Errors
  ///
  /// Refuses what `Inventory::check_search_move` refuses, and, where no item could be taken, what refused the first.
  pub fn take_all_from(&mut self, scene: InventorySceneMut<'_>, search: HolderSearch) -> Result<(), InventoryRefusal> {
    Inventory::check_search_move(scene.get(), search)?;

    // Listed before any moves, as each one taken leaves the holder's list.
    let items: Vec<ObjectId> = self.get().get_held_items(scene.registry, search.holder).collect();
    let mut is_any_taken: bool = false;
    let mut first_refusal: Option<InventoryRefusal> = None;

    for item in items {
      match self.take_out(scene.registry, search, item) {
        Ok(_) => is_any_taken = true,
        Err(refusal) => {
          first_refusal.get_or_insert(refusal);
        }
      }
    }

    match first_refusal {
      Some(refusal) if !is_any_taken => Err(refusal),
      _ => Ok(()),
    }
  }

  /// `search`'s owner puts `item` it holds into the holder it searches, as the actor menu moves one into a box or a
  /// body (`ToDeadBodyBag`): the item leaves the owner's place and hand and follows the holder online or offline;
  /// an online body keeps it in its ruck, a box in no place.
  ///
  /// # Errors
  ///
  /// Refuses what `Inventory::check_search_move` refuses, an item the owner does not hold or of no item section, a
  /// quest item, and a box that takes nothing in.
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

    self
      .get()
      .find_definition(scene.registry, item)
      .ok_or(InventoryRefusal::NoItem)?;

    if self.get().is_kept(scene.registry, item) {
      return Err(InventoryRefusal::QuestItem);
    }

    if !found.can_take_in() {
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

  /// Moves `item` out of the holder `search` was let into to its owner, where the owner may take it: what each taking
  /// search does once checked. Answers where it stands, as [`Self::take_from`] does.
  fn take_out(
    &mut self,
    registry: &mut ObjectRegistry,
    search: HolderSearch,
    item: ObjectId,
  ) -> Result<Option<ItemPlace>, InventoryRefusal> {
    let HolderSearch { owner, holder } = search;
    let kind: InventoryOwner = self.get().check_take(registry, owner, item)?;
    let left: Option<ItemPlace> = self.stores.places.remove(item).map(|entry| entry.place);

    self.leave_hand(holder, left);
    registry.transfer(item, Some(owner), self.tick);

    Ok(
      registry
        .is_online(item)
        .then(|| self.place(registry, owner, kind, item)),
    )
  }
}
