use xrf_game_graph::GamePatrols;
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::config::navigation_config::NavigationConfig;
use crate::state::navigation_stores::NavigationStores;

/// Inputs of a start or an end of a patrol walk: the configs, the played level's patrols and the objects it checks, the
/// stores it writes, and the tick it is made at.
pub struct PatrolChangeContext<'a> {
  pub config: &'a NavigationConfig,
  pub patrols: &'a GamePatrols,
  pub stores: &'a mut NavigationStores,
  pub objects: &'a ObjectRegistry,
  pub player: ObjectId,
  pub tick: u64,
}
