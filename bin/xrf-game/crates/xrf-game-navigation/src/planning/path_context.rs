use xrf_game_objects::ObjectRegistry;
use xrf_game_world::{Online, Store};

use crate::crowd::crowd::Crowd;
use crate::navigation::navigation_grid::NavigationGrid;
use crate::path::path_follower::PathFollower;
use crate::planning::path_request::PathRequest;

/// Inputs of a planning step: the walking creatures in id order, the paths it writes, the registry, the crowd, and the
/// level's grid, `None` for a level without one.
pub struct PathContext<'a> {
  pub requests: &'a [PathRequest],
  pub paths: &'a mut Store<PathFollower, Online>,
  pub objects: &'a ObjectRegistry,
  pub crowd: &'a Crowd,
  pub navigation_grid: Option<&'a NavigationGrid>,
}
