use xrf_game_objects::ObjectRegistry;
use xrf_game_world::{Online, Store};

use crate::crowd::crowd::Crowd;
use crate::navigation::navigation_grid::NavigationGrid;
use crate::path::path_follower::PathFollower;
use crate::planning::path_request::PathRequest;

/// Per-step planning context: every creature that goes somewhere, in id order, the paths, whose rows of these creatures
/// it writes, the object registry, read for where each stands, the crowd, read for who stands in whose way, and the
/// level's navigation grid, `None` for a level without one.
pub struct PathContext<'a> {
  pub requests: &'a [PathRequest],
  pub paths: &'a mut Store<PathFollower, Online>,
  pub objects: &'a ObjectRegistry,
  pub crowd: &'a Crowd,
  pub navigation_grid: Option<&'a NavigationGrid>,
}
