use xrf_game_objects::{ObjectBox, ObjectId, ObjectRegistry};
use xrf_math::glam::Vec3;

use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::scene::inventory_scene::InventoryScene;
use crate::scene::inventory_world::InventoryWorld;
use crate::search::holder_search::HolderSearch;
use crate::search::searched_holder::SearchedHolder;

impl Inventory<'_> {
  /// Greatest distance between a searching owner with an eye and the holder it searches, in metres. X-Ray's actor menu
  /// closes beyond it (`CUIActorMenu::CheckDistance`, between the positions of the two objects).
  pub const SEARCH_REACH: f32 = 3.0;

  /// Returns the searched holder if items may move in or out of it now. It runs the scene's `inventory.search` guard,
  /// so call it only right before a move.
  ///
  /// # Errors
  ///
  /// Refuses everything that `check_search` refuses, and a move the guard refuses.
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

  /// Returns the searched holder if its owner may search it now by the game's rule. No hook runs, so it can tell which
  /// searches to offer.
  ///
  /// The owner must be alive and keep an inventory. The holder must be an open inventory box, or a dead stalker or
  /// trader, within `SEARCH_REACH` of an owner with an eye. A dead monster keeps no inventory and is never searched.
  ///
  /// # Errors
  ///
  /// Refuses an owner that is dead or keeps no inventory, any other holder, a closed box, and a holder out of reach.
  pub fn check_search(
    registry: &ObjectRegistry,
    world: &dyn InventoryWorld,
    search: HolderSearch,
  ) -> Result<SearchedHolder, InventoryRefusal> {
    let HolderSearch { owner, holder } = search;

    Self::find_owner(registry, owner).ok_or(InventoryRefusal::NoOwner)?;

    if !registry.is_alive(owner) {
      return Err(InventoryRefusal::OwnerDead);
    }

    let found: SearchedHolder = match registry.get_boxes().get(holder) {
      Some(ObjectBox { is_closed: true, .. }) => return Err(InventoryRefusal::Closed),
      Some(row) => SearchedHolder::Box { can_take: row.can_take },
      None if holder != owner && Self::find_owner(registry, holder).is_some() && !registry.is_alive(holder) => {
        SearchedHolder::Body
      }
      None => return Err(InventoryRefusal::NotSearchable),
    };

    if world.get_eye(owner).is_some() && Self::find_distance(registry, search) > Self::SEARCH_REACH {
      return Err(InventoryRefusal::OutOfReach);
    }

    Ok(found)
  }

  /// Returns the distance between the owner and the holder, or infinity if either is gone.
  fn find_distance(registry: &ObjectRegistry, search: HolderSearch) -> f32 {
    let position = |id: ObjectId| -> Option<Vec3> { registry.get_records().get(id).map(|record| record.position) };

    match (position(search.owner), position(search.holder)) {
      (Some(owner), Some(holder)) => owner.distance(holder),
      _ => f32::INFINITY,
    }
  }
}
