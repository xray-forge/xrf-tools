use xrf_game_world::{Online, Store};
use xrf_navigation_mesh::NavigationMesh;

use crate::crowd::crowd::Crowd;
use crate::path::path_follower::PathFollower;
use crate::planning::path_request::PathRequest;

/// Inputs of a planning step: the walking creatures in id order, the paths it writes, the crowd they are of, and the
/// level's mesh, `None` for a level without one.
pub struct PathContext<'a> {
  pub requests: &'a [PathRequest],
  pub paths: &'a mut Store<PathFollower, Online>,
  pub crowd: &'a Crowd,
  pub navigation_mesh: Option<&'a NavigationMesh>,
}
