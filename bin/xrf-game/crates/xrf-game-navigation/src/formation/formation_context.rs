use xrf_game_objects::ObjectRegistry;

use crate::config::navigation_config::NavigationConfig;
use crate::state::navigation_stores::NavigationStores;

/// Inputs of formation steps: the navigation configs, the stores whose slots they write, and the object registry.
pub struct FormationContext<'a> {
  pub config: &'a NavigationConfig,
  pub stores: &'a mut NavigationStores,
  pub objects: &'a ObjectRegistry,
}
