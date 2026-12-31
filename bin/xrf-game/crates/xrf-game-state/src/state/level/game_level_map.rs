use std::sync::Arc;

use xrf_navigation_mesh::NavigationMesh;

/// Parts of a level's AI map that the game reads: the navigation mesh built from it, or `None` for a level without a
/// map, and the level's identity.
///
/// The identity is the hash of the map's bytes, 0 without a map, by which a save names its level. The map is built from
/// the level's geometry, so a level rebuilt with other geometry has another identity.
#[derive(Debug)]
pub struct GameLevelMap {
  pub mesh: Option<Arc<NavigationMesh>>,
  pub identity: u64,
}
