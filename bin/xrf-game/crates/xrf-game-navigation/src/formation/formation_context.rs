use xrf_game_objects::ObjectRegistry;

use crate::config::navigation_config::NavigationConfig;
use crate::state::navigation_stores::NavigationStores;

/// Formation context: the navigation configs, whose sections' settings decide who may follow and how fast one far
/// behind runs, the world's navigation stores, whose slots it writes, whose moves the followers request and whose
/// commanders' requests they read, and the object registry, read for where commanders and followers stand.
pub struct FormationContext<'a> {
  pub config: &'a NavigationConfig,
  pub stores: &'a mut NavigationStores,
  pub objects: &'a ObjectRegistry,
}
