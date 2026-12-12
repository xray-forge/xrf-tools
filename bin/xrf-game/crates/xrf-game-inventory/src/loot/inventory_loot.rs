use xrf_game_objects::{ObjectBox, ObjectId, ObjectRegistry};
use xrf_math::glam::Vec3;

use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::loot::loot_holder::LootHolder;
use crate::loot::loot_search::LootSearch;
use crate::scene::inventory_scene::InventoryScene;
use crate::scene::inventory_world::InventoryWorld;

impl Inventory<'_> {
  /// How far a searching owner with an eye may stand from what it searches, in metres: the actor menu shuts past it
  /// (`CUIActorMenu::CheckDistance`, by the two objects' positions).
  pub const LOOT_REACH: f32 = 3.0;

  /// Returns what `search`'s holder is when an item may move in or out of it now: what `check_search` admits, which
  /// the scene's `inventory.loot` guard lets, asked here alone as a guard is asked before its action.
  ///
  /// # Errors
  ///
  /// Refuses what `check_search` refuses, and a move the guard refuses.
  pub fn check_loot(scene: InventoryScene<'_>, search: LootSearch) -> Result<LootHolder, InventoryRefusal> {
    let InventoryScene { registry, world, hooks } = scene;
    let found: LootHolder = Self::check_search(registry, world, search)?;

    if !(hooks.before_loot.get())(registry, search.looter, search.holder) {
      return Err(InventoryRefusal::LootRefused);
    }

    Ok(found)
  }

  /// Returns what `search`'s holder is when its looter may search it now by the rule alone, as the actor's use opens a
  /// box or a body: the looter keeps an inventory and is alive; the holder is an inventory box not closed, or a dead
  /// stalker or trader, within `LOOT_REACH` of a looter with an eye. A dead monster keeps no inventory, so it is never
  /// searched. No hook is asked, so what a search may offer is read without one.
  ///
  /// # Errors
  ///
  /// Refuses a looter keeping no inventory or dead, a holder that is neither, a closed box, and one out of reach.
  pub fn check_search(
    registry: &ObjectRegistry,
    world: &dyn InventoryWorld,
    search: LootSearch,
  ) -> Result<LootHolder, InventoryRefusal> {
    let LootSearch { looter, holder } = search;

    Self::find_owner(registry, looter).ok_or(InventoryRefusal::NoOwner)?;

    if !Self::is_alive(registry, looter) {
      return Err(InventoryRefusal::LooterDead);
    }

    let found: LootHolder = match registry.get_boxes().get(holder) {
      Some(ObjectBox { is_closed: true, .. }) => return Err(InventoryRefusal::Closed),
      Some(row) => LootHolder::Box { can_take: row.can_take },
      None if holder != looter && Self::find_owner(registry, holder).is_some() && !Self::is_alive(registry, holder) => {
        LootHolder::Body
      }
      None => return Err(InventoryRefusal::NotLootable),
    };

    if world.get_eye(looter).is_some() && Self::find_distance(registry, search) > Self::LOOT_REACH {
      return Err(InventoryRefusal::OutOfReach);
    }

    Ok(found)
  }

  /// Returns how far apart `search`'s looter and holder stand; infinite for either gone.
  fn find_distance(registry: &ObjectRegistry, search: LootSearch) -> f32 {
    let position = |id: ObjectId| -> Option<Vec3> { registry.get_records().get(id).map(|record| record.position) };

    match (position(search.looter), position(search.holder)) {
      (Some(looter), Some(holder)) => looter.distance(holder),
      _ => f32::INFINITY,
    }
  }
}
