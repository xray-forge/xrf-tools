use xrf_game_objects::ObjectRegistry;

use crate::state::navigation_stores::NavigationStores;

/// Per-step navigation context: the world's navigation stores, whose requests it reads and whose statuses and move
/// targets it writes, and the object registry, read for where objects stand.
pub struct NavigationContext<'a> {
  pub stores: &'a mut NavigationStores,
  pub objects: &'a ObjectRegistry,
}
