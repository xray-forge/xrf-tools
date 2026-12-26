use xrf_game_objects::ObjectRegistry;

use crate::config::navigation_config::NavigationConfig;
use crate::state::navigation_stores::NavigationStores;

/// Inputs of gathering a crowd: the registry for places, the configs for radii, and the stores for who walks.
#[derive(Clone, Copy)]
pub struct CrowdContext<'a> {
  pub objects: &'a ObjectRegistry,
  pub config: &'a NavigationConfig,
  pub stores: &'a NavigationStores,
}
