use xrf_game_objects::ObjectRegistry;

use crate::config::navigation_config::NavigationConfig;
use crate::navigation::navigation_grid::NavigationGrid;
use crate::state::navigation_stores::NavigationStores;

/// Per-step locomotion context: the navigation configs, whose sections' settings turn creatures, the world's
/// navigation stores, whose move targets it reads and whose statuses it fails, the object registry, whose places it
/// moves, and the level's navigation grid, whose links it crosses and whose ground it stands them on; `None` for a
/// level without one, where heights follow the targets'.
pub struct LocomotionContext<'a> {
  pub config: &'a NavigationConfig,
  pub stores: &'a mut NavigationStores,
  pub objects: &'a mut ObjectRegistry,
  pub navigation_grid: Option<&'a NavigationGrid>,
}
