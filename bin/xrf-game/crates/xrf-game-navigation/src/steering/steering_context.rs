use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::{Online, Store};
use xrf_math::glam::Vec3;

use crate::config::navigation_config::NavigationConfig;
use crate::crowd::crowd::Crowd;
use crate::goal::move_request::MoveRequest;
use crate::navigation::navigation_grid::NavigationGrid;
use crate::path::path_follower::PathFollower;

/// Inputs of one creature's steering: its request, focus and velocity, the configs, the paths whose row it writes, the
/// registry, the crowd, and the level's grid, `None` for a level without one.
pub struct SteeringContext<'a> {
  pub id: ObjectId,
  /// Move of the strongest source; `None` for a creature no source moves, whose path ends.
  pub request: Option<MoveRequest>,
  /// Engine-space point it turns to face; `None` to face its way.
  pub focus: Option<Vec3>,
  /// Engine-space velocity of its body at the last tick in m/s.
  pub velocity: Vec3,
  pub config: &'a NavigationConfig,
  pub paths: &'a mut Store<PathFollower, Online>,
  pub objects: &'a ObjectRegistry,
  pub crowd: &'a Crowd,
  pub navigation_grid: Option<&'a NavigationGrid>,
}
