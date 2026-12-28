use std::sync::Arc;

use xrf_game_navigation::NavigationGrid;
use xrf_navigation_mesh::NavigationMesh;

/// AI map of a level as the game reads it: the navigation grid and mesh, or `None` for a level without a map, and the
/// level's identity.
///
/// The identity is the hash of the map's bytes, 0 without a map, by which a save names its level. The map is built from
/// the level's geometry, so a level rebuilt with other geometry has another identity.
#[derive(Debug)]
pub struct GameLevelMap {
  pub grid: Option<NavigationGrid>,
  pub mesh: Option<Arc<NavigationMesh>>,
  pub identity: u64,
}
