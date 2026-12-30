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
  /// The guard is asked of the box or body that a bag is in, so closing it closes its bags too. It is not asked of what
  /// the owner carries itself.
  ///
  /// # Errors
  ///
  /// Refuses everything that `check_search` refuses, and a move the guard refuses.
  pub fn check_search_move(
    self,
    scene: InventoryScene<'_>,
    search: HolderSearch,
  ) -> Result<SearchedHolder, InventoryRefusal> {
    let InventoryScene { registry, world, hooks } = scene;
    let found: SearchedHolder = self.check_search(registry, world, search)?;

    let searched: ObjectId = registry.find_carrier(search.holder).unwrap_or(search.holder);

    if searched != search.owner && !(hooks.before_search.get())(registry, search.owner, searched) {
      return Err(InventoryRefusal::SearchRefused);
    }

    Ok(found)
  }

  /// Returns the searched holder if its owner may search it now by the game's rule. No hook runs, so it can tell which
  /// searches to offer.
  ///
  /// The owner must be alive and keep an inventory. The holder must be an open inventory box, or a dead creature with
  /// an inventory, within `SEARCH_REACH` of an owner with an eye. It may also be an item that holds others, which lies
  /// free, is in such a box or body, or is carried by the owner.
  ///
  /// # Errors
  ///
  /// Refuses an owner that is dead or keeps no inventory, any other holder, a closed box, and a holder out of reach.
  pub fn check_search(
    self,
    registry: &ObjectRegistry,
    world: &dyn InventoryWorld,
    search: HolderSearch,
  ) -> Result<SearchedHolder, InventoryRefusal> {
    let HolderSearch { owner, holder } = search;

    self.require_inventory(registry, owner)?;

    if !registry.is_alive(owner) {
      return Err(InventoryRefusal::OwnerDead);
    }

    let found: SearchedHolder = self.find_searched(registry, search)?;
    let is_far = || world.get_eye(owner).is_some() && Self::find_distance(registry, search) > Self::SEARCH_REACH;

    if !registry.is_carrying(owner, holder) && is_far() {
      return Err(InventoryRefusal::OutOfReach);
    }

    Ok(found)
  }

  /// Returns what the holder of `search` is, whether or not it is within reach.
  ///
  /// # Errors
  ///
  /// Refuses a closed box, a holder that is nothing to search, and an item inside of any that is refused.
  fn find_searched(self, registry: &ObjectRegistry, search: HolderSearch) -> Result<SearchedHolder, InventoryRefusal> {
    let HolderSearch { owner, holder } = search;

    match registry.get_boxes().get(holder) {
      Some(ObjectBox { is_closed: true, .. }) => return Err(InventoryRefusal::Closed),
      Some(row) => return Ok(SearchedHolder::Box { can_take: row.can_take }),
      None => {}
    }

    if holder != owner && self.find_inventory(registry, holder).is_some() && !registry.is_alive(holder) {
      return Ok(SearchedHolder::Body);
    }

    if !self.is_holder(registry, holder) {
      return Err(InventoryRefusal::NotSearchable);
    }

    let can_take: bool = match registry.get_parent(holder) {
      Some(outer) if outer != owner => self
        .find_searched(registry, HolderSearch { owner, holder: outer })?
        .can_take_in(),
      _ => true,
    };

    Ok(SearchedHolder::Item { can_take })
  }

  /// Returns the distance between the owner and the holder, or infinity if either is gone. What is held is where the
  /// one that carries it is, as its own place is not kept up.
  fn find_distance(registry: &ObjectRegistry, search: HolderSearch) -> f32 {
    let position = |id: ObjectId| -> Option<Vec3> { registry.get_records().get(id).map(|record| record.position) };

    let searched: ObjectId = registry.find_carrier(search.holder).unwrap_or(search.holder);

    match (position(search.owner), position(searched)) {
      (Some(owner), Some(holder)) => owner.distance(holder),
      _ => f32::INFINITY,
    }
  }
}
