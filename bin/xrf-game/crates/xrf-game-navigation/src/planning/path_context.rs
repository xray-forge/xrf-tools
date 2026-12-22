use xrf_game_objects::ObjectRegistry;
use xrf_game_world::{Online, Store};

use crate::config::navigation_config::NavigationConfig;
use crate::navigation::navigation_grid::NavigationGrid;
use crate::path::path_follower::PathFollower;
use crate::planning::path_request::PathRequest;

/// Per-step planning context: every creature that goes somewhere, in id order, the navigation configs, whose settings
/// tell how wide each is, the paths, whose rows of these creatures it writes, the object registry, read for where all
/// stand, and the level's navigation grid, `None` for a level without one.
pub struct PathContext<'a> {
  pub requests: &'a [PathRequest],
  pub config: &'a NavigationConfig,
  pub paths: &'a mut Store<PathFollower, Online>,
  pub objects: &'a ObjectRegistry,
  pub navigation_grid: Option<&'a NavigationGrid>,
}
