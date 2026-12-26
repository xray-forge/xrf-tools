use xrf_game_objects::ObjectRegistry;

use crate::config::navigation_config::NavigationConfig;
use crate::crowd::crowd::Crowd;
use crate::navigation::navigation_grid::NavigationGrid;
use crate::state::navigation_stores::NavigationStores;

/// Inputs of a give-way step: the registry and configs for speeds, the stores whose give-way rows it writes, the crowd,
/// and the level's grid.
pub struct GiveWayContext<'a> {
  pub objects: &'a ObjectRegistry,
  pub config: &'a NavigationConfig,
  pub stores: &'a mut NavigationStores,
  pub crowd: &'a Crowd,
  pub navigation_grid: Option<&'a NavigationGrid>,
}
