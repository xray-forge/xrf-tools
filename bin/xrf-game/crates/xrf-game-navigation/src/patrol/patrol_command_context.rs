use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::config::navigation_config::NavigationConfig;
use crate::state::navigation_stores::NavigationStores;

/// Per-command patrol context: the navigation configs, whose patrols, graph and speeds a follow checks, the world's
/// navigation stores, whose routes and formation slots it writes and whose moves it requests and aborts, the object
/// registry with the player's id, read to check the object, and the tick the command is taken at, which the rows it
/// writes are stamped with.
pub struct PatrolCommandContext<'a> {
  pub config: &'a NavigationConfig,
  pub stores: &'a mut NavigationStores,
  pub objects: &'a ObjectRegistry,
  pub player: ObjectId,
  pub tick: u64,
}
