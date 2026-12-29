use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::creature::creature_inventory_definition::CreatureInventoryDefinition;
use crate::inventory::inventory_mut::InventoryMut;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::item::item_place::ItemPlace;
use crate::scene::inventory_scene_mut::InventorySceneMut;
use crate::search::holder_search::HolderSearch;
use crate::search::searched_holder::SearchedHolder;

impl InventoryMut<'_> {
  /// Takes `item` from the searched holder for the searching owner, and returns its place (`move_item_from_to`,
  /// `GE_OWNERSHIP_REJECT`, `GE_OWNERSHIP_TAKE`).
  ///
  /// The item goes online or offline with its new owner, and an online one is placed as by [`Self::take`]. The result
  /// is `None` for an offline owner, whose items have no place until it comes online.
  ///
  /// # Errors
  ///
  /// Refuses everything that `Inventory::check_search_move` refuses, an item the holder does not hold, and everything a
  /// take refuses.
  pub fn take_from(
    &mut self,
    scene: InventorySceneMut<'_>,
    search: HolderSearch,
    item: ObjectId,
  ) -> Result<Option<ItemPlace>, InventoryRefusal> {
    self.get().check_search_move(scene.get(), search)?;

    if scene.registry.get_parent(item) != Some(search.holder) {
      return Err(InventoryRefusal::NotHeld);
    }

    self.take_out(scene.registry, search, item)
  }

  /// Takes every item of the searched holder in the registry's order, each as [`Self::take_from`] does.
  ///
  /// The search is checked and its guard runs once for all items. An item the owner may not take stays, and the next is
  /// tried. An empty holder is no error.
  ///
  /// # Errors
  ///
  /// Refuses everything that `Inventory::check_search_move` refuses. If no item could be taken, returns the refusal of
  /// the first.
  pub fn take_all_from(&mut self, scene: InventorySceneMut<'_>, search: HolderSearch) -> Result<(), InventoryRefusal> {
    self.get().check_search_move(scene.get(), search)?;

    // The list is copied first, because each item taken leaves the holder's list.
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

  /// Puts `item` of the searching owner into the searched holder (`ToDeadBodyBag`).
  ///
  /// The item goes online or offline with the holder. An online body keeps it in its ruck, and in a box it has no
  /// place.
  ///
  /// # Errors
  ///
  /// Refuses everything that `Inventory::check_search_move` refuses, an item the owner does not hold or without an item
  /// section, a quest item, and a box that accepts no items.
  pub fn put_into(
    &mut self,
    scene: InventorySceneMut<'_>,
    search: HolderSearch,
    item: ObjectId,
  ) -> Result<(), InventoryRefusal> {
    let HolderSearch { owner, holder } = search;
    let found: SearchedHolder = self.get().check_search_move(scene.get(), search)?;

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

  /// Moves `item` from a holder whose search was already checked to its owner, and returns its place as
  /// [`Self::take_from`] does.
  fn take_out(
    &mut self,
    registry: &mut ObjectRegistry,
    search: HolderSearch,
    item: ObjectId,
  ) -> Result<Option<ItemPlace>, InventoryRefusal> {
    let HolderSearch { owner, holder } = search;
    let inventory: &CreatureInventoryDefinition = self.require_inventory(registry, owner)?;

    self.get().check_take(registry, owner, item)?;

    let left: Option<ItemPlace> = self.stores.places.remove(item).map(|entry| entry.place);

    self.leave_hand(holder, left);
    registry.transfer(item, Some(owner), self.tick);

    Ok(
      registry
        .is_online(item)
        .then(|| self.place(registry, owner, inventory, item)),
    )
  }
}
