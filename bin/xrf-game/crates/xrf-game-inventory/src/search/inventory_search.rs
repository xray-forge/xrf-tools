use xrf_game_objects::{ObjectBox, ObjectId, ObjectRegistry};
use xrf_math::glam::Vec3;

use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::scene::inventory_scene::InventoryScene;
use crate::scene::inventory_world::InventoryWorld;
use crate::search::holder_search::HolderSearch;
use crate::search::searched_holder::SearchedHolder;

impl Inventory<'_> {
  /// How far a searching owner with an eye may stand from what it searches, in metres: the actor menu shuts past it
  /// (`CUIActorMenu::CheckDistance`, by the two objects' positions).
  pub const SEARCH_REACH: f32 = 3.0;

  /// Returns what `search`'s holder is when an item may move in or out of it now: what `check_search` admits, which
  /// the scene's `inventory.search` guard lets, asked here alone as a guard is asked before its action.
  ///
  /// # Errors
  ///
  /// Refuses what `check_search` refuses, and a move the guard refuses.
  pub fn check_search_move(
    scene: InventoryScene<'_>,
    search: HolderSearch,
  ) -> Result<SearchedHolder, InventoryRefusal> {
    let InventoryScene { registry, world, hooks } = scene;
    let found: SearchedHolder = Self::check_search(registry, world, search)?;

    if !(hooks.before_search.get())(registry, search.owner, search.holder) {
      return Err(InventoryRefusal::SearchRefused);
    }

    Ok(found)
  }

  /// Returns what `search`'s holder is when its owner may search it now by the rule alone, as the actor's use opens a
  /// box or a body: the owner keeps an inventory and is alive; the holder is an inventory box not closed, or a dead
  /// stalker or trader, within `SEARCH_REACH` of a owner with an eye. A dead monster keeps no inventory, so it is never
  /// searched. No hook is asked, so what a search may offer is read without one.
  ///
  /// # Errors
  ///
  /// Refuses a owner keeping no inventory or dead, a holder that is neither, a closed box, and one out of reach.
  pub fn check_search(
    registry: &ObjectRegistry,
    world: &dyn InventoryWorld,
    search: HolderSearch,
  ) -> Result<SearchedHolder, InventoryRefusal> {
    let HolderSearch { owner, holder } = search;

    Self::find_owner(registry, owner).ok_or(InventoryRefusal::NoOwner)?;

    if !Self::is_alive(registry, owner) {
      return Err(InventoryRefusal::OwnerDead);
    }

    let found: SearchedHolder = match registry.get_boxes().get(holder) {
      Some(ObjectBox { is_closed: true, .. }) => return Err(InventoryRefusal::Closed),
      Some(row) => SearchedHolder::Box { can_take: row.can_take },
      None if holder != owner && Self::find_owner(registry, holder).is_some() && !Self::is_alive(registry, holder) => {
        SearchedHolder::Body
      }
      None => return Err(InventoryRefusal::NotSearchable),
    };

    if world.get_eye(owner).is_some() && Self::find_distance(registry, search) > Self::SEARCH_REACH {
      return Err(InventoryRefusal::OutOfReach);
    }

    Ok(found)
  }

  /// Returns how far apart `search`'s owner and holder stand; infinite for either gone.
  fn find_distance(registry: &ObjectRegistry, search: HolderSearch) -> f32 {
    let position = |id: ObjectId| -> Option<Vec3> { registry.get_records().get(id).map(|record| record.position) };

    match (position(search.owner), position(search.holder)) {
      (Some(owner), Some(holder)) => owner.distance(holder),
      _ => f32::INFINITY,
    }
  }
}
