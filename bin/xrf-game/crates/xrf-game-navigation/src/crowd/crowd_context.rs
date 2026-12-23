use xrf_game_objects::ObjectRegistry;

use crate::config::navigation_config::NavigationConfig;
use crate::state::navigation_stores::NavigationStores;

/// What a crowd is gathered over: the object registry, read for where all stand, the navigation configs, whose
/// settings tell how wide each is, and the stores, which tell who goes somewhere.
#[derive(Clone, Copy)]
pub struct CrowdContext<'a> {
  pub objects: &'a ObjectRegistry,
  pub config: &'a NavigationConfig,
  pub stores: &'a NavigationStores,
}
