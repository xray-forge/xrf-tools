use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::creature::creature_inventory_definition::CreatureInventoryDefinition;
use crate::inventory::inventory::Inventory;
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
  /// is `None` for an offline owner, which places the item when it comes online.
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
    let items: Vec<ObjectId> = self.get().iter_held(scene.registry, search.holder).collect();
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

  /// Puts `item`, which the searching owner carries, into the searched holder (`ToDeadBodyBag`).
  ///
  /// The item goes online or offline with the holder. A body keeps it in its pack, and in a box it has no place. In an
  /// item it goes where [`Inventory::find_place_inside`] says.
  ///
  /// # Errors
  ///
  /// Refuses everything that `Inventory::check_search_move` refuses, an object the owner does not carry or that is no
  /// item, one that is in the holder already, and a holder that accepts no items or has no room for it. A quest item,
  /// or what carries one, is refused unless the owner carries the holder.
  pub fn put_into(
    &mut self,
    scene: InventorySceneMut<'_>,
    search: HolderSearch,
    item: ObjectId,
  ) -> Result<(), InventoryRefusal> {
    let HolderSearch { owner, holder } = search;
    let found: SearchedHolder = self.get().check_search_move(scene.get(), search)?;

    if !scene.registry.is_carrying(owner, item) {
      return Err(InventoryRefusal::NotHeld);
    }

    let read: Inventory<'_> = self.get();

    read
      .find_definition(scene.registry, item)
      .ok_or(InventoryRefusal::NoItem)?;

    if scene.registry.get_parent(item) == Some(holder) {
      return Err(InventoryRefusal::AlreadyThere);
    }

    if !scene.registry.is_carrying(owner, holder) && read.is_kept(scene.registry, item) {
      return Err(InventoryRefusal::QuestItem);
    }

    if !found.can_take_in() {
      return Err(InventoryRefusal::CannotPut);
    }

    let place: Option<ItemPlace> = match found {
      SearchedHolder::Box { .. } => None,
      SearchedHolder::Body => Some(ItemPlace::Pack),
      SearchedHolder::Item { .. } => read.find_place_inside(scene.registry, holder, item)?,
    };

    self.leave_place(scene.registry, item);
    scene.registry.transfer(item, Some(holder), self.tick);

    if let Some(place) = place {
      self.set_place(item, place);
      self.settle_worn(scene.registry, holder, [Some(place), None]);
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
    let HolderSearch { owner, .. } = search;
    let inventory: &CreatureInventoryDefinition = self.require_inventory(registry, owner)?;

    self.get().check_take(registry, owner, item)?;

    self.leave_place(registry, item);
    registry.transfer(item, Some(owner), self.tick);

    Ok(
      registry
        .is_online(item)
        .then(|| self.place(registry, owner, inventory, item)),
    )
  }
}
