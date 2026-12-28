use xrf_game_graph::{GamePatrols, WorldGraph};
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::config::navigation_config::NavigationConfig;
use crate::state::navigation_stores::NavigationStores;

/// Inputs of a patrol command: the configs, patrols, game graph and objects it checks, the stores it writes, and the
/// tick it is taken at.
pub struct PatrolCommandContext<'a> {
  pub config: &'a NavigationConfig,
  pub patrols: &'a GamePatrols,
  pub graph: &'a WorldGraph,
  pub stores: &'a mut NavigationStores,
  pub objects: &'a ObjectRegistry,
  pub player: ObjectId,
  pub tick: u64,
}
