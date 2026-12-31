use xrf_game_graph::GamePatrols;
use xrf_game_navigation::{NavigationConfig, NavigationStores};
use xrf_navigation_mesh::NavigationMesh;

/// Parts of the game lent to scripts for where creatures walk.
pub struct ScriptNavigationContext<'w> {
  pub config: &'w NavigationConfig,
  /// Patrols of the played level.
  pub patrols: &'w GamePatrols,
  /// Ground of the played level that creatures walk on, if it has one.
  pub mesh: Option<&'w NavigationMesh>,
  pub stores: &'w mut NavigationStores,
}
