use xrf_game_objects::ObjectRegistry;

use crate::config::navigation_config::NavigationConfig;
use crate::crowd::crowd::Crowd;
use crate::navigation::navigation_grid::NavigationGrid;
use crate::state::navigation_stores::NavigationStores;

/// Per-step context of giving way: the object registry and the navigation configs, which tell how fast each may go, the
/// stores, whose give-way rows it writes and whose paths tell who is blocked, the crowd, and the level's navigation
/// grid.
pub struct GiveWayContext<'a> {
  pub objects: &'a ObjectRegistry,
  pub config: &'a NavigationConfig,
  pub stores: &'a mut NavigationStores,
  pub crowd: &'a Crowd,
  pub navigation_grid: Option<&'a NavigationGrid>,
}
