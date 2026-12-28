use xrf_game_objects::ObjectRegistry;
use xrf_navigation_mesh::NavigationMesh;

use crate::config::navigation_config::NavigationConfig;
use crate::state::navigation_stores::NavigationStores;

/// Inputs of gathering a crowd: the registry for places, the configs for radii, the stores for who walks, and the
/// level's mesh, `None` for a level without one.
#[derive(Clone, Copy)]
pub struct CrowdContext<'a> {
  pub objects: &'a ObjectRegistry,
  pub config: &'a NavigationConfig,
  pub stores: &'a NavigationStores,
  pub navigation_mesh: Option<&'a NavigationMesh>,
}
