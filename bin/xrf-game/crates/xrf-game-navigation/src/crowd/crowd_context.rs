use xrf_game_objects::ObjectRegistry;

use crate::config::navigation_config::NavigationConfig;
use crate::navigation::navigation_grid::NavigationGrid;
use crate::state::navigation_stores::NavigationStores;

/// What a crowd is gathered over: the object registry, read for where all stand, the navigation configs, whose
/// settings tell how wide each is, the stores, which tell who goes somewhere, and the level's navigation grid.
#[derive(Clone, Copy)]
pub struct CrowdContext<'a> {
  pub objects: &'a ObjectRegistry,
  pub config: &'a NavigationConfig,
  pub stores: &'a NavigationStores,
  pub navigation_grid: Option<&'a NavigationGrid>,
}
